//! Performance diagnostics (Help › Performance diagnostics, see
//! docs/prestazioni): what each frame cost while the user works, kept in
//! memory, summed up in a small panel, and saved as a report to send.
//!
//! Off by default. Off, it costs one atomic load per timed section
//! ([`crate::app::Perf`]) and per frame: nothing is kept.
//!
//! What is measured here and what is not:
//! - measured: the time between frames, the CPU time of each frame (eframe's
//!   own figure: the UI, tessellation and rendering commands, without the
//!   wait for the screen), the timed sections, rebuilds, input events;
//! - estimated: the wait for the screen (VSync, frames queued) as the time
//!   between frames less the CPU time, while frames follow one another;
//! - not available: GPU time (the renderer does not report it to Volumen),
//!   and the latency from the hand on the mouse to light on the monitor,
//!   which only an outside measurement can give.

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Instant;

static ON: AtomicBool = AtomicBool::new(false);
static STATE: Mutex<Option<State>> = Mutex::new(None);

/// Tests that turn diagnostics on or off take this first: one at a time.
#[cfg(test)]
pub static ONE: Mutex<()> = Mutex::new(());

/// Frames kept for the panel: about a minute at 60 fps.
const KEEP: usize = 3600;
/// A recording's length, in seconds.
pub const RECORD_SECONDS: f64 = 30.0;
/// Frames are not part of one interaction when, besides the earlier
/// frame's own work, more than this passed between them: the app was idle
/// in between, as it should be when nothing changes. A slow frame is not
/// a pause: its own time does not count towards this.
const IDLE_GAP_MS: f64 = 250.0;

/// Are diagnostics on?
#[inline]
pub fn enabled() -> bool {
    ON.load(Ordering::Relaxed)
}

/// Turn diagnostics on (from nothing kept) or off (everything dropped).
pub fn set_enabled(on: bool) {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    *s = on.then(State::new);
    ON.store(on, Ordering::Relaxed);
}

/// One frame as diagnostics saw it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Frame {
    /// When it began, in seconds since diagnostics were turned on.
    pub t: f64,
    /// Since the frame before began, in ms (waits included); `None` for
    /// the first.
    pub interval_ms: Option<f64>,
    /// `App::ui`, measured here, in ms.
    pub ui_ms: f64,
    /// The whole frame's CPU time as eframe measures it (UI, tessellation,
    /// rendering commands; not the wait for the screen), in ms. Known one
    /// frame later.
    pub cpu_ms: Option<f64>,
    /// Input events this frame.
    pub events: u32,
    pub pointer_moved: bool,
    pub buttons_down: bool,
    /// Something follows the pointer or waits for it: a move, a drag, a
    /// tool's point.
    pub working: bool,
    /// The model changed during the frame.
    pub model_changed: bool,
    /// The timed sections of the frame: (name, ms, times).
    pub sections: Vec<(&'static str, f64, u32)>,
    /// Something followed the pointer when the frame began (as the frame
    /// before left things).
    pub followed_before: bool,
    /// What the app was doing when the frame ended.
    pub doing: Doing,
    /// What asked for the frame since the one before, besides input:
    /// egui's repaint causes, by file and line (format 4).
    pub causes: Vec<(&'static str, u32)>,
    /// An immediate repaint was asked for since the frame before (else
    /// only later ones: a timer), as egui tells it (format 4).
    pub immediate: bool,
    /// Measured by the pages (format 4): from an input in a page to that
    /// page's next frame, in ms.
    pub page_local: Vec<f64>,
    /// Measured by the pages (format 4): from a message to the app to the
    /// page's frame after the app's answer, by message type, in ms.
    pub page_round: Vec<(&'static str, f64)>,
    /// The menus' sizes asked for and the popup's placements (format 5).
    pub menu: Vec<MenuEvent>,
    /// The primary button's presses and releases this frame, in order,
    /// where egui read each (format 6, DF-1).
    pub buttons: Vec<Button>,
    /// egui counted a click of the primary button this frame (format 6).
    pub clicked: bool,
    /// The pointer where the frame read it, its last position (format 6).
    pub pointer: Option<[f32; 2]>,
    /// The last snap marker the frame drew in a view: where, and its kind
    /// (format 6).
    pub snap_shown: Option<([f32; 2], &'static str)>,
}

/// A press or release of the primary button (format 6, DF-1), in points.
#[derive(Clone, Debug, PartialEq)]
pub struct Button {
    pub pressed: bool,
    pub at: [f32; 2],
}

/// A size a page asked for its popup, or the popup's placement
/// (format 5).
#[derive(Clone, Debug, PartialEq)]
pub enum MenuEvent {
    Asked(Box<MenuAsk>),
    Placed(MenuPlaced),
}

/// A size a popup's page asked for, with what it measured (format 5).
/// Sizes in the page's CSS pixels, which are the app's points.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MenuAsk {
    /// The menu and its open submenus ("menu:View > Render").
    pub id: String,
    /// Why the page measured: "contenuto" (drawn anew), "sottomenu",
    /// "resize" (the app resized its window), "tavolozza", "finestra",
    /// "altro".
    pub why: String,
    /// The page's own clock, ms.
    pub at: f64,
    /// The size it asked for before: width, height, lead (`None` the first
    /// time).
    pub prev: [Option<f64>; 3],
    /// What it asks for now: width, height, lead.
    pub asked: [f64; 3],
    /// Before rounding up (the cascade's extent), when known.
    pub raw: Option<[f64; 2]>,
    /// Each box's natural size as measured (the menu, then each submenu).
    pub nat: Vec<[f64; 2]>,
    /// Each box as laid out: x, y, width, height.
    pub boxes: Vec<[f64; 4]>,
    /// Each box scrolls (its content taller than the box).
    pub scroll: Vec<bool>,
    /// The page's window as it measured: inner width and height, and its
    /// document's client width and height.
    pub win: [f64; 4],
    /// The page's device pixel ratio (the scale).
    pub dpr: f64,
    /// The popup's size and lead in the app when the request came.
    pub had: [f32; 3],
}

/// The popup placed by the app (format 5): in points and in the physical
/// pixels the web view is given (rounded), at the window's scale.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MenuPlaced {
    /// x, y, width, height in points.
    pub points: [f32; 4],
    /// The same in physical pixels, as given to the web view.
    pub phys: [i64; 4],
    pub scale: f32,
}

/// What the app is doing, as a frame leaves it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Doing {
    /// The command or tool, by its name only.
    pub command: String,
    /// A command or tool is at work: waiting for a point or following.
    pub active: bool,
    /// Something follows the pointer: Move and the other edits once their
    /// base point is given, a grip or handle dragged, a line or wall being
    /// drawn after its first point, a window selection being dragged. Not
    /// a move armed from a button, which waits for a view.
    pub following: bool,
    /// Object snaps (OSNAP) on.
    pub osnap: bool,
    pub selected: usize,
    /// A fingerprint of how far the command has got (its stage, the
    /// points it holds, the steps done, the selection): it changes when a
    /// click is taken (format 6, DF-1). Only compared, never shown.
    pub progress: u64,
}

/// The part of a command a frame belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Phase {
    /// No command: selecting, hovering, navigating.
    Idle,
    /// A command waits for its points (Move before its base point).
    Waiting,
    /// The frame something starts to follow the pointer (the base point's
    /// click).
    Starting,
    /// Something follows the pointer, the frame before too.
    Dragging,
    /// The frame the following ends: the click that places, or Esc.
    Ending,
}

impl Phase {
    pub const ALL: [Phase; 5] = [
        Phase::Idle,
        Phase::Waiting,
        Phase::Starting,
        Phase::Dragging,
        Phase::Ending,
    ];

    /// The report's word for it (Italian, as the report).
    pub fn label(self) -> &'static str {
        match self {
            Phase::Idle => "fuori comando",
            Phase::Waiting => "comando in attesa",
            Phase::Starting => "avvio del trascinamento",
            Phase::Dragging => "trascinamento",
            Phase::Ending => "conclusione",
        }
    }

    /// The panel's word for it.
    pub fn english(self) -> &'static str {
        match self {
            Phase::Idle => "no command",
            Phase::Waiting => "command waiting",
            Phase::Starting => "drag starting",
            Phase::Dragging => "dragging",
            Phase::Ending => "ending",
        }
    }
}

impl Frame {
    /// Part of an interaction: input came, a button is held, or a tool is
    /// at work.
    pub fn interactive(&self) -> bool {
        self.events > 0 || self.buttons_down || self.working
    }

    /// Work with nothing moving: no input, no button held, yet the model
    /// was changed again (a move re-applied with the mouse still).
    pub fn idle_update(&self) -> bool {
        self.events == 0 && !self.buttons_down && self.model_changed
    }

    fn section(&self, name: &str) -> Option<(f64, u32)> {
        self.sections
            .iter()
            .find(|(n, _, _)| *n == name)
            .map(|(_, ms, n)| (*ms, *n))
    }

    /// The value of a measure: a section, or the difference of two.
    fn measure(&self, m: Measure) -> Option<(f64, u32)> {
        match m {
            Measure::One(n) => self.section(n),
            Measure::Diff(a, b) => {
                let (x, k) = self.section(a)?;
                let (y, _) = self.section(b)?;
                Some(((x - y).max(0.0), k))
            }
        }
    }

    /// The part of a command this frame belongs to.
    pub fn phase(&self) -> Phase {
        match (self.followed_before, self.doing.following) {
            (true, true) => Phase::Dragging,
            (true, false) => Phase::Ending,
            (false, true) => Phase::Starting,
            (false, false) if self.doing.active => Phase::Waiting,
            (false, false) => Phase::Idle,
        }
    }
}

struct State {
    start: Instant,
    frames: VecDeque<Frame>,
    /// The frame being made, by the thread making it (the UI thread):
    /// sections timed on other threads are not part of it.
    current: Option<(Instant, std::thread::ThreadId, Frame)>,
    last_begin: Option<Instant>,
    recording: Option<(f64, Vec<Frame>)>,
    /// The pages' engine (format 5).
    engine: Option<String>,
    /// The thread that turned diagnostics on, the only one that makes
    /// their frames (the app's UI thread; in tests, the test's own).
    owner: std::thread::ThreadId,
}

impl State {
    fn new() -> Self {
        Self {
            start: Instant::now(),
            frames: VecDeque::new(),
            current: None,
            last_begin: None,
            recording: None,
            engine: None,
            owner: std::thread::current().id(),
        }
    }
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    if !enabled() {
        return None;
    }
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    s.as_mut().map(f)
}

/// A timed section ended (from [`crate::app::Perf`]).
pub fn section(name: &'static str, ms: f64) {
    with(|s| {
        if let Some((_, by, f)) = &mut s.current {
            if *by != std::thread::current().id() {
                return;
            }
            match f.sections.iter_mut().find(|(n, _, _)| *n == name) {
                Some((_, t, k)) => {
                    *t += ms;
                    *k += 1;
                }
                None => f.sections.push((name, ms, 1)),
            }
        }
    });
}

/// Something happened that has no duration of its own (a drawing sent to
/// a worker): counted as a section of 0 ms.
pub fn count(name: &'static str) {
    section(name, 0.0);
}

/// Whether a section is a count (no time of its own to show).
pub fn is_count(name: &str) -> bool {
    name.starts_with("worker:") || name.starts_with("web#")
}

/// What asked for the frame being made (egui's repaint causes, read as
/// it begins: file and line of each call), and whether one of them asked
/// for it at once rather than later (format 4).
pub fn frame_causes(causes: Vec<(&'static str, u32)>, immediate: bool) {
    with(|s| {
        if let Some((_, by, f)) = &mut s.current {
            if *by == std::thread::current().id() {
                f.causes = causes;
                f.immediate = immediate;
            }
        }
    });
}

/// A size asked for, or a placement, of the popup (format 5), to the frame
/// being made.
pub fn menu_event(e: MenuEvent) {
    with(|s| {
        if let Some((_, by, f)) = &mut s.current {
            if *by == std::thread::current().id() {
                f.menu.push(e);
            }
        }
    });
}

/// The engine the pages are drawn with (format 5): WebView2's "Edg/…"
/// and Chromium's version, or WebKit's, from a page's user agent. Only
/// those words are kept.
pub fn page_engine(user_agent: &str) {
    let words: Vec<&str> = user_agent
        .split_whitespace()
        .filter(|w| {
            ["Edg/", "Chrome/", "AppleWebKit/", "Version/", "WebView"]
                .iter()
                .any(|p| w.starts_with(p))
        })
        .collect();
    let engine = if words.is_empty() {
        "sconosciuto".to_string()
    } else {
        words.join(" ")
    };
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = s.as_mut() {
        s.engine = Some(engine);
    }
}

/// The engine the pages said they are drawn with, if one did.
pub fn engine() -> Option<String> {
    let s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    s.as_ref().and_then(|s| s.engine.clone())
}

/// Times a page measured itself (see [`Frame::page_local`] and
/// [`Frame::page_round`]), given to the frame that received them.
pub fn page_samples(local: &[f64], round: &[(&'static str, f64)]) {
    with(|s| {
        if let Some((_, by, f)) = &mut s.current {
            if *by == std::thread::current().id() {
                f.page_local.extend_from_slice(local);
                f.page_round.extend_from_slice(round);
            }
        }
    });
}

/// The CPU time this thread has used so far, in ns, where the system
/// tells it: on Linux exactly, on Windows from the thread's cycle count
/// against the processor's clock (an estimate, checked in each report by
/// [`cpu_clock_check`]); elsewhere not at all.
pub fn thread_cpu_ns() -> Option<u64> {
    cpu::thread_ns()
}

#[cfg(target_os = "linux")]
mod cpu {
    #[repr(C)]
    struct Timespec {
        sec: i64,
        nsec: i64,
    }
    extern "C" {
        fn clock_gettime(clock: i32, t: *mut Timespec) -> i32;
    }
    /// CLOCK_THREAD_CPUTIME_ID
    const THREAD: i32 = 3;

    pub fn thread_ns() -> Option<u64> {
        let mut t = Timespec { sec: 0, nsec: 0 };
        // SAFETY: a plain call into the C library with a valid pointer
        let r = unsafe { clock_gettime(THREAD, &mut t) };
        (r == 0).then(|| t.sec as u64 * 1_000_000_000 + t.nsec as u64)
    }
}

#[cfg(all(windows, target_arch = "x86_64"))]
mod cpu {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentThread() -> *mut c_void;
        fn QueryThreadCycleTime(thread: *mut c_void, cycles: *mut u64) -> i32;
    }

    /// The processor clock's ticks per ns, measured once against the
    /// system's clock (the cycle count runs at that clock's rate).
    fn ticks_per_ns() -> f64 {
        static F: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
        *F.get_or_init(|| {
            // SAFETY: reading the processor's time stamp counter
            let tick = || unsafe { core::arch::x86_64::_rdtsc() };
            let (t0, c0) = (std::time::Instant::now(), tick());
            std::thread::sleep(std::time::Duration::from_millis(30));
            let (ns, c) = (t0.elapsed().as_nanos() as f64, tick() - c0);
            (c as f64 / ns).max(1e-3)
        })
    }

    pub fn thread_ns() -> Option<u64> {
        let mut c = 0u64;
        // SAFETY: the current thread's pseudo handle and a valid pointer
        let ok = unsafe { QueryThreadCycleTime(GetCurrentThread(), &mut c) };
        (ok != 0).then(|| (c as f64 / ticks_per_ns()) as u64)
    }
}

#[cfg(not(any(target_os = "linux", all(windows, target_arch = "x86_64"))))]
mod cpu {
    pub fn thread_ns() -> Option<u64> {
        None
    }
}

/// A call timed twice (format 4): as section `wall`, the time it took,
/// and as section `cpu`, the CPU time this thread spent in it. What is
/// left (wall less CPU) is waiting: for WebView2's answer, the system, a
/// lock. Nothing is timed while diagnostics are off.
pub struct Timed {
    wall: &'static str,
    cpu: &'static str,
    t0: Instant,
    c0: Option<u64>,
    /// Not inside another timed call: its time also goes to
    /// "web: covered", the web panes' time told apart into parts.
    outer: bool,
}

thread_local! {
    /// Timed calls under way on this thread.
    static DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Time a call (see [`Timed`]): keep the value until it is done.
#[inline]
pub fn timed(wall: &'static str, cpu: &'static str) -> Option<Timed> {
    enabled().then(|| {
        let outer = DEPTH.with(|d| {
            d.set(d.get() + 1);
            d.get() == 1
        });
        Timed {
            wall,
            cpu,
            t0: Instant::now(),
            c0: thread_cpu_ns(),
            outer,
        }
    })
}

impl Drop for Timed {
    fn drop(&mut self) {
        let ms = self.t0.elapsed().as_secs_f64() * 1000.0;
        let cpu = self
            .c0
            .zip(thread_cpu_ns())
            .map(|(a, b)| b.saturating_sub(a) as f64 / 1e6);
        DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
        section(self.wall, ms);
        if let Some(c) = cpu {
            section(self.cpu, c);
        }
        if self.outer {
            section("web: covered", ms);
        }
    }
}

/// The parts of the web panes' work, each timed twice (wall, CPU), with
/// what each one is (format 4).
pub const WEB_PARTS: &[(&str, &str, &str)] = &[
    (
        "web: pump",
        "web: pump cpu",
        "Eventi delle pagine elaborati da Volumen (solo Linux: il ciclo GTK; su Windows nulla)",
    ),
    (
        "web: messages",
        "web: messages cpu",
        "Ricezione e gestione dei messaggi delle pagine",
    ),
    (
        "web: menu build",
        "web: menu build cpu",
        "Costruzione del contenuto di menu e finestre",
    ),
    (
        "web: serialize",
        "web: serialize cpu",
        "Serializzazione in testo e confronto con l'ultimo inviato",
    ),
    (
        "web: send",
        "web: send cpu",
        "Invio dei contenuti alle pagine (WebView2: script)",
    ),
    (
        "web: move",
        "web: move cpu",
        "Riposizionamento di un pannello (WebView2: solo la posizione cambia)",
    ),
    (
        "web: resize",
        "web: resize cpu",
        "Ridimensionamento di un pannello (WebView2: la misura cambia)",
    ),
    (
        "web: show",
        "web: show cpu",
        "Chiusura di un popup (svuotarne la pagina; il suo spostamento è a parte)",
    ),
    (
        "web: focus",
        "web: focus cpu",
        "Gestione del focus (WebView2)",
    ),
];

/// The count of a message received from a page, by its type (format 4).
pub fn received(kind: &str) -> &'static str {
    match kind {
        "act" => "web# recv act",
        "close" => "web# recv close",
        "closeask" => "web# recv closeask",
        "down" => "web# recv down",
        "focus" => "web# recv focus",
        "key" => "web# recv key",
        "open" => "web# recv open",
        "pick" => "web# recv pick",
        "popup" => "web# recv popup",
        "ready" => "web# recv ready",
        "reorder" => "web# recv reorder",
        "set" => "web# recv set",
        "size" => "web# recv size",
        "tip" => "web# recv tip",
        "diag" => "web# recv diag",
        _ => "web# recv other",
    }
}

/// The kind of a message type, as a static word (for page samples).
pub fn message_kind(kind: &str) -> &'static str {
    received(kind).trim_start_matches("web# recv ")
}

/// The kind of a popup, by its key (format 4): menus of the top bar,
/// right-click menus, the folded browser's rail, the command palette,
/// windows (New project, Save the changes), a tool's quick help, others
/// (the status bar's and the options strip's menus).
pub fn popup_kind(key: &str) -> &'static str {
    match key {
        k if k.starts_with("menu:") => "web# popup menu",
        k if k == "context" || k.starts_with("ctx:") => "web# popup context",
        k if k.starts_with("rail:") => "web# popup rail",
        "palette" => "web# popup palette",
        "newproject" | "closeask" => "web# popup dialog",
        "toolhelp" => "web# popup toolhelp",
        _ => "web# popup other",
    }
}

/// A cause of a frame (file and line of the call that asked for it), by
/// who asked: a page's message, the diagnostics panel, egui itself
/// (animations, tooltips, its second pass), or Volumen's own code.
pub fn cause_kind(file: &str) -> &'static str {
    let f = file.replace('\\', "/");
    if f.ends_with("/webui.rs") || f == "webui.rs" {
        "pagina web"
    } else if f.ends_with("/diagui.rs") || f == "diagui.rs" {
        "diagnostica"
    } else if f.contains("egui") || f.contains("eframe") || f.contains("epaint") {
        "egui"
    } else {
        "Volumen"
    }
}

/// A cause's file name and line, with no folders.
pub fn cause_name(file: &str, line: u32) -> String {
    let name = file.rsplit(['/', '\\']).next().unwrap_or(file);
    format!("{name}:{line}")
}

/// Why a frame was drawn, most direct first: input; else, asked for at
/// once, by a page's message, Volumen's own code, egui, the diagnostics
/// panel, or by none of them (egui's second pass after a request, which
/// it always makes); else asked for later (a timer: autosave, the
/// diagnostics panel, a hint's delay, on Linux the pages' GTK loop).
/// egui does not say which request was the immediate one: the order above
/// picks it, leaving out the calls in `later` (those seen asking only for
/// a later frame: autosave, the panel, which ask again every frame).
pub fn frame_cause(f: &Frame, later: &[(&'static str, u32)]) -> &'static str {
    let has = |k: &str| {
        f.causes
            .iter()
            .any(|c| cause_kind(c.0) == k && !later.contains(c))
    };
    if f.events > 0 {
        "input"
    } else if !f.immediate {
        "ritardata"
    } else if has("pagina web") {
        "pagina web"
    } else if has("Volumen") {
        "Volumen"
    } else if has("egui") {
        "egui"
    } else if has("diagnostica") {
        "diagnostica"
    } else {
        "seconda passata"
    }
}

/// How well [`thread_cpu_ns`] tells CPU time from waiting on this
/// machine: (ms of a 5 ms busy loop as CPU time, ms of a 5 ms sleep as
/// CPU time), `None` where it is not known.
pub fn cpu_clock_check() -> Option<(f64, f64)> {
    let busy = {
        let c0 = thread_cpu_ns()?;
        let t0 = Instant::now();
        let mut x = 0u64;
        while t0.elapsed().as_secs_f64() < 0.005 {
            x = std::hint::black_box(x.wrapping_mul(6364136223846793005).wrapping_add(1));
        }
        (thread_cpu_ns()? - c0) as f64 / 1e6
    };
    let idle = {
        let c0 = thread_cpu_ns()?;
        std::thread::sleep(std::time::Duration::from_millis(5));
        (thread_cpu_ns()? - c0) as f64 / 1e6
    };
    Some((busy, idle))
}

/// A frame begins: what input it has, and eframe's CPU time of the frame
/// before (which belongs to that frame).
pub fn frame_begin(events: u32, pointer_moved: bool, buttons_down: bool, prev_cpu_s: Option<f32>) {
    with(|s| {
        if s.owner != std::thread::current().id() {
            return;
        }
        let now = Instant::now();
        if let Some(f) = s.frames.back_mut() {
            if f.cpu_ms.is_none() {
                f.cpu_ms = prev_cpu_s.map(|c| f64::from(c) * 1000.0);
            }
        }
        if let Some(r) = s.recording.as_mut().and_then(|(_, r)| r.last_mut()) {
            if r.cpu_ms.is_none() {
                r.cpu_ms = prev_cpu_s.map(|c| f64::from(c) * 1000.0);
            }
        }
        let f = Frame {
            t: (now - s.start).as_secs_f64(),
            interval_ms: s.last_begin.map(|b| (now - b).as_secs_f64() * 1000.0),
            events,
            pointer_moved,
            buttons_down,
            followed_before: s.frames.back().is_some_and(|f| f.doing.following),
            ..Default::default()
        };
        s.last_begin = Some(now);
        s.current = Some((now, std::thread::current().id(), f));
    });
}

/// What the frame read of the pointer (format 6, DF-1): the primary
/// button's presses and releases, whether egui counted a click, where the
/// pointer is.
pub fn frame_input(buttons: Vec<Button>, clicked: bool, pointer: Option<[f32; 2]>) {
    with(|s| {
        if let Some((_, who, f)) = s.current.as_mut() {
            if *who == std::thread::current().id() {
                f.buttons = buttons;
                f.clicked = clicked;
                f.pointer = pointer;
            }
        }
    });
}

/// A snap marker drawn at `at` (points) in a view (format 6, DF-1): the
/// last of the frame is kept.
pub fn snap_shown(at: [f32; 2], kind: &'static str) {
    with(|s| {
        if let Some((_, who, f)) = s.current.as_mut() {
            if *who == std::thread::current().id() {
                f.snap_shown = Some((at, kind));
            }
        }
    });
}

/// The frame's UI is done, leaving the app `doing` this.
pub fn frame_end(working: bool, model_changed: bool, doing: Doing) {
    with(|s| {
        if s.owner != std::thread::current().id() {
            return;
        }
        let Some((began, _, mut f)) = s.current.take() else {
            return;
        };
        f.ui_ms = began.elapsed().as_secs_f64() * 1000.0;
        f.working = working;
        f.model_changed = model_changed;
        f.doing = doing;
        if let Some((from, r)) = &mut s.recording {
            if f.t - *from <= RECORD_SECONDS {
                r.push(f.clone());
            }
        }
        s.frames.push_back(f);
        while s.frames.len() > KEEP {
            s.frames.pop_front();
        }
    });
}

/// Start a recording of [`RECORD_SECONDS`].
pub fn start_recording() {
    with(|s| {
        let now = s.start.elapsed().as_secs_f64();
        s.recording = Some((now, vec![]));
    });
}

/// Seconds left of the recording, if one is going on.
pub fn recording_left() -> Option<f64> {
    with(|s| {
        let (from, _) = s.recording.as_ref()?;
        Some((RECORD_SECONDS - (s.start.elapsed().as_secs_f64() - from)).max(0.0))
    })
    .flatten()
}

/// The recording, once its time is up (or now, with `now`), taken out.
pub fn take_recording(now: bool) -> Option<Vec<Frame>> {
    with(|s| {
        let (from, _) = s.recording.as_ref()?;
        if !now && s.start.elapsed().as_secs_f64() - from < RECORD_SECONDS {
            return None;
        }
        s.recording.take().map(|(_, r)| r)
    })
    .flatten()
}

/// The frames of the last `seconds`.
pub fn recent(seconds: f64) -> Vec<Frame> {
    with(|s| {
        let now = s.start.elapsed().as_secs_f64();
        s.frames
            .iter()
            .filter(|f| now - f.t <= seconds)
            .cloned()
            .collect()
    })
    .unwrap_or_default()
}

/// Median, 95th and 99th percentile and maximum of `v`; `None` when empty.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spread {
    pub n: usize,
    pub p50: f64,
    pub p95: f64,
    pub p99: f64,
    pub max: f64,
}

pub fn spread(v: &[f64]) -> Option<Spread> {
    if v.is_empty() {
        return None;
    }
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    let q = |p: f64| s[((s.len() - 1) as f64 * p).round() as usize];
    Some(Spread {
        n: s.len(),
        p50: q(0.5),
        p95: q(0.95),
        p99: q(0.99),
        max: s[s.len() - 1],
    })
}

/// A measure the panel and the report show: one timed section, or the
/// difference of two (a stretch of the frame between two timers that both
/// run to the frame's end).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Measure {
    One(&'static str),
    Diff(&'static str, &'static str),
}

/// The measures the panel and the report show, with what each one is.
/// Times include the sections inside them.
pub const SECTIONS: &[(&str, Measure, &str)] = &[
    (
        "edit: model update",
        Measure::One("edit: model update"),
        "Modello: modifica provvisoria applicata",
    ),
    (
        "snap exclusion",
        Measure::One("snap exclusion"),
        "Snap: esclusione degli elementi in movimento",
    ),
    (
        "plan snaps: guided",
        Measure::One("plan snaps: guided"),
        "Snap: ricerca vicino al cursore",
    ),
    (
        "plan snaps: build",
        Measure::One("plan snaps: build"),
        "Snap: indice ricostruito",
    ),
    (
        "drawing_live: build here",
        Measure::One("drawing_live: build here"),
        "Geometria 2D: pianta ricostruita sul posto",
    ),
    (
        "worker: drawing started",
        Measure::One("worker: drawing started"),
        "Geometria: disegni mandati in sottofondo (numero)",
    ),
    (
        "worker: scene started",
        Measure::One("worker: scene started"),
        "Scena 3D: costruzioni in sottofondo (numero)",
    ),
    (
        "3d rebuild",
        Measure::One("3d rebuild"),
        "Scena 3D: vertici ricostruiti e caricati",
    ),
    (
        "3d render",
        Measure::One("3d render"),
        "Scena 3D: comandi di disegno (CPU)",
    ),
    (
        "planview::show",
        Measure::One("planview::show"),
        "Vista 2D: disegno, snap e comando",
    ),
    (
        "show_plan",
        Measure::One("show_plan"),
        "Vista 2D completa (con la pianta ricostruita)",
    ),
    (
        "right column",
        Measure::Diff("frame: properties on", "frame: areas on"),
        "Colonna di destra: intestazione, azioni e scheda delle proprietà",
    ),
    (
        "properties",
        Measure::One("properties"),
        "Proprietà: solo il contenuto della scheda",
    ),
    (
        "web_panels",
        Measure::One("web_panels"),
        "Menu e barre (pannelli web)",
    ),
    (
        "left_state",
        Measure::One("left_state"),
        "Colonna di sinistra: stato inviato ai pannelli",
    ),
    (
        "frame",
        Measure::One("frame"),
        "Fotogramma: interfaccia di Volumen (senza triangolazione e disegno)",
    ),
];

/// One measure over a stretch of frames: (name, meaning, frames with it,
/// ms per frame spread, times in all).
pub type SectionStat = (&'static str, &'static str, usize, Option<Spread>, u32);

/// One part of a command over a stretch of frames.
#[derive(Clone, Debug)]
pub struct PhaseStat {
    pub phase: Phase,
    pub frames: usize,
    /// Of those, with the pointer moving.
    pub moving: usize,
    /// Time spent in it: the spans of its runs of frames, in s.
    pub seconds: f64,
    /// Frames a second within its runs: frames less one per run, over the
    /// runs' spans (measured; for dragging, the drag's real frequency).
    pub fps: Option<f64>,
    /// Time between two frames both in it (measured).
    pub interval: Option<Spread>,
    /// eframe's CPU time per frame (measured): the internal latency.
    pub cpu: Option<Spread>,
    /// With the pointer moving only (for dragging: the frames that follow
    /// the hand).
    pub cpu_moving: Option<Spread>,
}

/// What a stretch of frames says.
#[derive(Clone, Debug, Default)]
pub struct Summary {
    pub frames: usize,
    pub interactive: usize,
    pub seconds: f64,
    /// The method of the reports before 1/12/2026: 1000 over the median
    /// time between interactive frames, every part of a command mixed.
    /// Kept to compare with those reports; see [`Self::phases`].
    pub fps: Option<f64>,
    /// Time between frames in an interaction (measured).
    pub interval: Option<Spread>,
    /// eframe's CPU time per frame in an interaction (measured): from the
    /// frame's start, when its input is read, to its rendering handed to
    /// the graphics card. This is the internal latency the app can measure.
    pub cpu: Option<Spread>,
    /// The wait for the screen per frame (estimated: interval less CPU).
    pub wait: Option<Spread>,
    /// Model changes with nothing moving.
    pub idle_updates: usize,
    /// Per measure, over every interactive frame.
    pub sections: Vec<SectionStat>,
    /// Per part of a command, those with frames, in [`Phase::ALL`]'s order.
    pub phases: Vec<PhaseStat>,
    /// Per measure, over the dragging frames with the pointer moving.
    pub drag_sections: Vec<SectionStat>,
    /// While dragging: frames with OSNAP on and off, the fewest and most
    /// elements selected, and the commands.
    pub drag_osnap: (usize, usize),
    pub drag_selected: Option<(usize, usize)>,
    pub drag_commands: Vec<String>,
}

fn section_stats<'a>(frames: impl Iterator<Item = &'a Frame> + Clone) -> Vec<SectionStat> {
    SECTIONS
        .iter()
        .map(|(name, m, what)| {
            let per: Vec<(f64, u32)> = frames.clone().filter_map(|f| f.measure(*m)).collect();
            let times = per.iter().map(|p| p.1).sum();
            let ms: Vec<f64> = per.iter().map(|p| p.0).collect();
            (*name, *what, per.len(), spread(&ms), times)
        })
        .collect()
}

fn phase_stats(frames: &[Frame]) -> Vec<PhaseStat> {
    Phase::ALL
        .iter()
        .filter_map(|&phase| {
            let of: Vec<&Frame> = frames.iter().filter(|f| f.phase() == phase).collect();
            if of.is_empty() {
                return None;
            }
            // runs of consecutive frames in this phase
            let (mut seconds, mut gaps, mut intervals) = (0.0, 0usize, vec![]);
            let mut run: Option<(f64, f64, usize)> = None;
            for w in frames.iter().map(|f| (f.phase() == phase, f)) {
                match (w.0, run) {
                    (true, None) => run = Some((w.1.t, w.1.t, 1)),
                    (true, Some((a, _, n))) => {
                        if let Some(i) = w.1.interval_ms {
                            intervals.push(i);
                        }
                        run = Some((a, w.1.t, n + 1));
                    }
                    (false, Some((a, b, n))) => {
                        seconds += b - a;
                        gaps += n - 1;
                        run = None;
                    }
                    (false, None) => {}
                }
            }
            if let Some((a, b, n)) = run {
                seconds += b - a;
                gaps += n - 1;
            }
            let cpu: Vec<f64> = of.iter().filter_map(|f| f.cpu_ms).collect();
            let cpu_moving: Vec<f64> = of
                .iter()
                .filter(|f| f.pointer_moved)
                .filter_map(|f| f.cpu_ms)
                .collect();
            Some(PhaseStat {
                phase,
                frames: of.len(),
                moving: of.iter().filter(|f| f.pointer_moved).count(),
                seconds,
                fps: (seconds > 0.0 && gaps > 0).then(|| gaps as f64 / seconds),
                interval: spread(&intervals),
                cpu: spread(&cpu),
                cpu_moving: spread(&cpu_moving),
            })
        })
        .collect()
}

pub fn summarize(frames: &[Frame]) -> Summary {
    let inter: Vec<&Frame> = frames.iter().filter(|f| f.interactive()).collect();
    // intervals within an interaction: this frame and the one before both
    // at work, close together (an idle gap is not slowness)
    let mut intervals = vec![];
    let mut waits = vec![];
    for w in frames.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        if let Some(i) = b.interval_ms {
            // the time between the frames not spent working on the first
            let pause = i - a.cpu_ms.unwrap_or(a.ui_ms);
            if a.interactive() && b.interactive() && pause < IDLE_GAP_MS {
                intervals.push(i);
                if let Some(c) = a.cpu_ms {
                    waits.push((i - c).max(0.0));
                }
            }
        }
    }
    let cpu: Vec<f64> = inter.iter().filter_map(|f| f.cpu_ms).collect();
    let interval = spread(&intervals);
    let drag = frames
        .iter()
        .filter(|f| f.phase() == Phase::Dragging && f.pointer_moved);
    let dragging: Vec<&Frame> = frames
        .iter()
        .filter(|f| f.phase() == Phase::Dragging)
        .collect();
    let mut drag_commands: Vec<String> = vec![];
    for f in &dragging {
        if !drag_commands.contains(&f.doing.command) {
            drag_commands.push(f.doing.command.clone());
        }
    }
    let selected = dragging.iter().map(|f| f.doing.selected);
    Summary {
        frames: frames.len(),
        interactive: inter.len(),
        seconds: match (frames.first(), frames.last()) {
            (Some(a), Some(b)) => b.t - a.t,
            _ => 0.0,
        },
        fps: interval.map(|s| 1000.0 / s.p50.max(0.001)),
        interval,
        cpu: spread(&cpu),
        wait: spread(&waits),
        idle_updates: frames.iter().filter(|f| f.idle_update()).count(),
        sections: section_stats(inter.iter().copied()),
        phases: phase_stats(frames),
        drag_sections: section_stats(drag),
        drag_osnap: (
            dragging.iter().filter(|f| f.doing.osnap).count(),
            dragging.iter().filter(|f| !f.doing.osnap).count(),
        ),
        drag_selected: selected.clone().min().zip(selected.max()),
        drag_commands,
    }
}

/// Facts about the machine, gathered once off the UI thread: the
/// processor's name and, on Windows, the display's mode.
#[derive(Clone, Debug, Default)]
pub struct Machine {
    pub cpu: String,
    pub display: String,
}

static MACHINE: Mutex<Option<Machine>> = Mutex::new(None);

/// Start finding the machine's facts (on a thread; a few hundred ms on
/// Windows), if not done yet.
pub fn find_machine() {
    {
        let m = MACHINE.lock().unwrap_or_else(|e| e.into_inner());
        if m.is_some() {
            return;
        }
    }
    std::thread::spawn(|| {
        let found = Machine {
            cpu: cpu_name().unwrap_or_else(|| "non rilevato".into()),
            display: display_mode().unwrap_or_else(|| "non rilevabile".into()),
        };
        *MACHINE.lock().unwrap_or_else(|e| e.into_inner()) = Some(found);
    });
}

pub fn machine() -> Machine {
    MACHINE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .unwrap_or(Machine {
            cpu: "in rilevamento".into(),
            display: "in rilevamento".into(),
        })
}

#[cfg(windows)]
fn powershell(cmd: &str) -> Option<String> {
    use std::os::windows::process::CommandExt;
    // no console window flashing up
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", cmd])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!s.is_empty()).then_some(s)
}

fn cpu_name() -> Option<String> {
    #[cfg(windows)]
    {
        powershell("(Get-CimInstance Win32_Processor | Select-Object -First 1).Name")
    }
    #[cfg(not(windows))]
    {
        std::fs::read_to_string("/proc/cpuinfo").ok().and_then(|t| {
            t.lines()
                .find_map(|l| l.strip_prefix("model name"))
                .and_then(|l| l.split(':').nth(1))
                .map(|s| s.trim().to_string())
        })
    }
}

fn display_mode() -> Option<String> {
    #[cfg(windows)]
    {
        powershell(
            "Get-CimInstance Win32_VideoController | ForEach-Object { '{0} x {1}, {2} Hz' -f $_.CurrentHorizontalResolution, $_.CurrentVerticalResolution, $_.CurrentRefreshRate }",
        )
        .map(|s| s.lines().map(str::trim).collect::<Vec<_>>().join("; "))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

fn fmt_spread(s: Option<Spread>) -> String {
    match s {
        Some(s) => format!(
            "mediana {:.1} ms, p95 {:.1}, p99 {:.1}, massimo {:.1} ({} valori)",
            s.p50, s.p95, s.p99, s.max, s.n
        ),
        None => "nessun dato".into(),
    }
}

/// What the report says about the app and its project: no names, no
/// paths, no content.
#[derive(Clone, Debug, Default)]
pub struct Context {
    pub gpu: String,
    pub os: String,
    pub window: String,
    pub settings: Vec<(String, String)>,
    /// Elements by kind.
    pub elements: Vec<(String, usize)>,
    pub selected: usize,
    pub command: String,
}

/// The report: the context, the summary and every frame, as text to save
/// and send.
pub fn report(ctx: &Context, frames: &[Frame]) -> String {
    let m = machine();
    let s = summarize(frames);
    let mut o = String::new();
    let mut line = |t: String| {
        o.push_str(&t);
        o.push('\n');
    };
    line("Volumen - rapporto di diagnostica delle prestazioni".into());
    line(format!("Formato del rapporto: {REPORT_FORMAT}"));
    line(format!(
        "Versione {} · commit {} · compilata il {}",
        env!("CARGO_PKG_VERSION"),
        env!("CREABIM_COMMIT"),
        {
            let (y, m, d) = civil(env!("CREABIM_BUILD_DAY").parse().unwrap_or(0));
            format!("{d:02}/{m:02}/{y}")
        }
    ));
    line(String::new());
    line("[Sistema]".into());
    line(format!("Sistema operativo: {}", ctx.os));
    line(format!(
        "Processore: {} ({} thread)",
        m.cpu,
        std::thread::available_parallelism().map_or(0, |n| n.get())
    ));
    line(format!("Scheda grafica, backend e driver: {}", ctx.gpu));
    line(format!("Schermo (da Windows): {}", m.display));
    line(format!("Finestra di Volumen: {}", ctx.window));
    line(format!("Presentazione: {}", presentation()));
    line(String::new());
    line("[Impostazioni]".into());
    for (k, v) in &ctx.settings {
        line(format!("{k}: {v}"));
    }
    line(String::new());
    line(
        "[Progetto, alla fine della registrazione] (solo i conteggi, nessun nome né contenuto)"
            .into(),
    );
    for (k, n) in &ctx.elements {
        line(format!("{k}: {n}"));
    }
    line(format!("Elementi selezionati: {}", ctx.selected));
    line(format!("Comando attivo: {}", ctx.command));
    line(String::new());
    line("[Registrazione]".into());
    line(format!(
        "Durata {:.1} s, {} fotogrammi, di cui {} durante un'interazione",
        s.seconds, s.frames, s.interactive
    ));
    line(String::new());
    line("[Fasi] (ogni fotogramma ha la sua fase; FPS reali = fotogrammi / durata dei tratti continui della fase)".into());
    for p in &s.phases {
        line(format!(
            "{}: {} fotogrammi ({} col mouse in movimento), {:.1} s, FPS reali {}; latenza interna {}; col mouse in movimento {}; tempo tra fotogrammi {}",
            p.phase.label(),
            p.frames,
            p.moving,
            p.seconds,
            p.fps.map_or("-".into(), |f| format!("{f:.1}")),
            fmt_spread(p.cpu),
            fmt_spread(p.cpu_moving),
            fmt_spread(p.interval),
        ));
    }
    if s.phases.iter().any(|p| p.phase == Phase::Dragging) {
        line(format!(
            "Durante il trascinamento: comando {}; OSNAP acceso in {} fotogrammi, spento in {}; elementi selezionati {}",
            s.drag_commands.join(", "),
            s.drag_osnap.0,
            s.drag_osnap.1,
            match s.drag_selected {
                Some((a, b)) if a == b => a.to_string(),
                Some((a, b)) => format!("da {a} a {b}"),
                None => "-".into(),
            }
        ));
    } else {
        line("Nessun trascinamento registrato.".into());
    }
    line(String::new());
    line("[Tutta l'interazione, fasi mescolate] (come nei rapporti di formato 1)".into());
    line(format!(
        "FPS col metodo del formato 1 (1000 / mediana del tempo tra fotogrammi, fasi mescolate): {}",
        s.fps.map_or(
            "nessun dato (servono fotogrammi d'interazione consecutivi, senza pause oltre 250 ms)".into(),
            |f| format!("{f:.1}")
        )
    ));
    line(format!(
        "Tempo tra fotogrammi, durante l'interazione (misurato): {}",
        fmt_spread(s.interval)
    ));
    line(format!(
        "Latenza interna, dall'inizio del fotogramma (lettura dell'input) alla consegna alla scheda grafica (misurata da eframe): {}",
        fmt_spread(s.cpu)
    ));
    line(format!(
        "Attesa dello schermo (VSync, coda) per fotogramma (stima: tempo tra fotogrammi meno CPU): {}",
        fmt_spread(s.wait)
    ));
    line("Tempo GPU: non disponibile (il motore grafico non lo fornisce a Volumen)".into());
    line("Latenza fisica, dal mouse alla luce sul monitor: non misurabile dal programma (serve una misura esterna)".into());
    line(format!(
        "Aggiornamenti del modello con il mouse fermo: {}",
        s.idle_updates
    ));
    let mut sections = |title: &str, stats: &[SectionStat]| {
        line(String::new());
        line(title.into());
        for (name, what, frames, sp, times) in stats {
            line(if is_count(name) {
                format!("{what} [{name}]: in {frames} fotogrammi, {times} volte")
            } else {
                format!(
                    "{what} [{name}]: in {frames} fotogrammi, {times} volte; per fotogramma {}",
                    fmt_spread(*sp)
                )
            });
        }
    };
    sections(
        "[Sezioni, trascinamento col mouse in movimento] (i tempi comprendono le sezioni interne)",
        &s.drag_sections,
    );
    sections(
        "[Sezioni, tutta l'interazione, fasi mescolate] (come nei rapporti di formato 1)",
        &s.sections,
    );
    for l in web_report(frames) {
        line(l);
    }
    for l in menu_report(frames) {
        line(l);
    }
    for l in click_report(frames) {
        line(l);
    }
    line(String::new());
    line("[Fotogrammi] t_s;intervallo_ms;interfaccia_ms;cpu_ms;eventi;puntatore;tasti;lavoro;modello_cambiato;sezioni;fase;osnap;selezionati;comando;causa;latenze_pagina_ms".into());
    for f in frames {
        let secs: Vec<String> = f
            .sections
            .iter()
            .map(|(n, ms, k)| format!("{n}={ms:.2}x{k}"))
            .collect();
        line(format!(
            "{:.4};{};{:.2};{};{};{};{};{};{};{};{};{};{};{};{};{}",
            f.t,
            f.interval_ms.map_or("".into(), |v| format!("{v:.2}")),
            f.ui_ms,
            f.cpu_ms.map_or("".into(), |v| format!("{v:.2}")),
            f.events,
            u8::from(f.pointer_moved),
            u8::from(f.buttons_down),
            u8::from(f.working),
            u8::from(f.model_changed),
            secs.join("|"),
            f.phase().label(),
            u8::from(f.doing.osnap),
            f.doing.selected,
            f.doing.command,
            frame_causes_text(f),
            page_text(f),
        ));
    }
    o
}

/// A frame's causes for its row: what drew it first, then each request
/// as who:file:line ("input+pagina web:webui.rs:207").
fn frame_causes_text(f: &Frame) -> String {
    let mut v: Vec<String> = vec![];
    if f.events > 0 {
        v.push("input".into());
    }
    for (file, line) in &f.causes {
        let c = format!("{}:{}", cause_kind(file), cause_name(file, *line));
        if !v.contains(&c) {
            v.push(c);
        }
    }
    if !f.immediate && f.events == 0 {
        v.insert(0, "ritardata".into());
    }
    if v.is_empty() {
        "seconda passata".into()
    } else {
        v.join("+")
    }
}

/// A frame's page measurements for its row ("locale 12.3 size 40.1").
fn page_text(f: &Frame) -> String {
    let mut v: Vec<String> = f
        .page_local
        .iter()
        .map(|ms| format!("locale {ms:.1}"))
        .collect();
    v.extend(f.page_round.iter().map(|(k, ms)| format!("{k} {ms:.1}")));
    v.join(" ")
}

/// The web panes over a stretch of frames (format 4).
/// One part of the web panes' work over a stretch of frames: (its
/// section, its meaning, frames with it, ms per frame, total ms, total
/// CPU ms if known).
pub type WebPart = (
    &'static str,
    &'static str,
    usize,
    Option<Spread>,
    f64,
    Option<f64>,
);

#[derive(Debug, Default)]
pub struct WebSummary {
    /// Each part of [`WEB_PARTS`].
    pub parts: Vec<WebPart>,
    /// Each count ("web# …") over all the frames.
    pub counts: Vec<(&'static str, u32)>,
    /// Frames by what drew them ([`frame_cause`]), with "Menu e barre" per
    /// frame among them.
    pub causes: Vec<(&'static str, usize, Option<Spread>)>,
    /// Every request, by who asked, file and line ("(ritardata) " first
    /// in frames asked for only later), most frequent first.
    pub requests: Vec<(String, usize)>,
    /// Frames with each kind of popup open, with "Menu e barre" per frame.
    pub popups: Vec<(&'static str, usize, Option<Spread>)>,
    pub page_local: Option<Spread>,
    /// The pages' round trips by message type.
    pub page_round: Vec<(&'static str, Option<Spread>)>,
    /// "Menu e barre" less its parts, the top bar's state and the left
    /// column's, per frame: what is left unexplained.
    pub rest: Option<Spread>,
}

impl WebSummary {
    pub fn count(&self, name: &str) -> u32 {
        self.counts
            .iter()
            .find(|(n, _)| *n == name)
            .map_or(0, |(_, k)| *k)
    }
}

/// The calls that asked only for later frames somewhere in `frames`: in
/// frames with no input and no immediate request (see [`frame_cause`]).
pub fn later_calls(frames: &[Frame]) -> Vec<(&'static str, u32)> {
    let mut v: Vec<(&'static str, u32)> = frames
        .iter()
        .filter(|f| !f.immediate && f.events == 0)
        .flat_map(|f| f.causes.iter().copied())
        .collect();
    v.sort();
    v.dedup();
    v
}

pub fn web_summary(frames: &[Frame]) -> WebSummary {
    let mut w = WebSummary::default();
    let later = later_calls(frames);
    for (wall, cpu, what) in WEB_PARTS {
        let per: Vec<f64> = frames
            .iter()
            .filter_map(|f| f.section(wall).map(|(ms, _)| ms))
            .collect();
        let cpus: Vec<f64> = frames
            .iter()
            .filter_map(|f| f.section(cpu).map(|(ms, _)| ms))
            .collect();
        w.parts.push((
            wall,
            what,
            per.len(),
            spread(&per),
            per.iter().sum::<f64>() + 0.0,
            (!cpus.is_empty()).then(|| cpus.iter().sum::<f64>() + 0.0),
        ));
    }
    let rest: Vec<f64> = frames
        .iter()
        .filter_map(|f| {
            let all = f.section("web_panels")?.0;
            let part = |n: &str| f.section(n).map_or(0.0, |s| s.0);
            Some((all - part("web: covered") - part("top_state") - part("left_state")).max(0.0))
        })
        .collect();
    w.rest = spread(&rest);
    let mut counts: Vec<(&'static str, u32)> = vec![];
    for f in frames {
        for (n, _, k) in &f.sections {
            if n.starts_with("web#") {
                match counts.iter_mut().find(|(c, _)| c == n) {
                    Some((_, t)) => *t += k,
                    None => counts.push((n, *k)),
                }
            }
        }
    }
    counts.sort();
    w.counts = counts;
    let panels = |f: &Frame| f.section("web_panels").map(|(ms, _)| ms);
    for cause in [
        "input",
        "pagina web",
        "Volumen",
        "egui",
        "diagnostica",
        "seconda passata",
        "ritardata",
    ] {
        let these: Vec<&Frame> = frames
            .iter()
            .filter(|f| frame_cause(f, &later) == cause)
            .collect();
        if !these.is_empty() {
            let v: Vec<f64> = these.iter().filter_map(|f| panels(f)).collect();
            w.causes.push((cause, these.len(), spread(&v)));
        }
    }
    let mut req: Vec<(String, usize)> = vec![];
    for f in frames {
        for (file, line) in &f.causes {
            {
                let n = format!(
                    "{}{}:{}",
                    if f.immediate { "" } else { "(ritardata) " },
                    cause_kind(file),
                    cause_name(file, *line)
                );
                match req.iter_mut().find(|(r, _)| *r == n) {
                    Some((_, k)) => *k += 1,
                    None => req.push((n, 1)),
                }
            }
        }
    }
    req.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    w.requests = req;
    let kinds = [
        "web# popup menu",
        "web# popup context",
        "web# popup rail",
        "web# popup palette",
        "web# popup dialog",
        "web# popup toolhelp",
        "web# popup other",
        "web# tip",
    ];
    for k in kinds {
        let these: Vec<&Frame> = frames.iter().filter(|f| f.section(k).is_some()).collect();
        if !these.is_empty() {
            let v: Vec<f64> = these.iter().filter_map(|f| panels(f)).collect();
            w.popups.push((k, these.len(), spread(&v)));
        }
    }
    let local: Vec<f64> = frames
        .iter()
        .flat_map(|f| f.page_local.iter().copied())
        .collect();
    w.page_local = spread(&local);
    let mut kinds: Vec<&'static str> = frames
        .iter()
        .flat_map(|f| f.page_round.iter().map(|(k, _)| *k))
        .collect();
    kinds.sort();
    kinds.dedup();
    for k in kinds {
        let v: Vec<f64> = frames
            .iter()
            .flat_map(|f| {
                f.page_round
                    .iter()
                    .filter(|(x, _)| *x == k)
                    .map(|(_, ms)| *ms)
            })
            .collect();
        w.page_round.push((k, spread(&v)));
    }
    w
}

/// How one measure went over a run of requests: steady, growing,
/// shrinking, back and forth between a few values, or otherwise
/// (format 5).
pub fn trend(v: &[f64]) -> String {
    if v.len() < 2 {
        return "una sola richiesta".into();
    }
    let d: Vec<f64> = v.windows(2).map(|w| w[1] - w[0]).collect();
    let mut distinct: Vec<f64> = v.to_vec();
    distinct.sort_by(f64::total_cmp);
    distinct.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    let span = |x: &[f64]| {
        let mut a: Vec<f64> = x.iter().map(|y| y.abs()).filter(|y| *y > 1e-9).collect();
        a.sort_by(f64::total_cmp);
        match (a.first(), a.last()) {
            (Some(lo), Some(hi)) if (hi - lo).abs() < 1e-9 => format!("di {lo}"),
            (Some(lo), Some(hi)) => format!("di {lo}-{hi}"),
            _ => String::new(),
        }
    };
    if d.iter().all(|x| x.abs() < 1e-9) {
        format!("ferma a {}", v[0])
    } else if d.iter().all(|x| *x >= -1e-9) {
        format!(
            "cresce da {} a {} ({} passi {})",
            v[0],
            v[v.len() - 1],
            d.iter().filter(|x| x.abs() > 1e-9).count(),
            span(&d)
        )
    } else if d.iter().all(|x| *x <= 1e-9) {
        format!(
            "cala da {} a {} ({} passi {})",
            v[0],
            v[v.len() - 1],
            d.iter().filter(|x| x.abs() > 1e-9).count(),
            span(&d)
        )
    } else if distinct.len() <= 3
        && d.windows(2)
            .all(|w| w[0].abs() < 1e-9 || w[1].abs() < 1e-9 || w[0].signum() != w[1].signum())
    {
        let vals: Vec<String> = distinct.iter().map(|x| x.to_string()).collect();
        format!("oscilla tra {}", vals.join(" e "))
    } else {
        format!(
            "irregolare: {} valori diversi tra {} e {}",
            distinct.len(),
            distinct[0],
            distinct[distinct.len() - 1]
        )
    }
}

/// The report's lines on the menus' sizes (format 5): the engine, each run
/// of requests summed up, then every request and placement.
/// The clicks, one by one (format 6, DF-1): where each press and release
/// fell, whether egui counted a click, the snap marker shown the frame
/// before and in that frame, and whether the command took it (its
/// progress changed in that frame or the next). Then how many clicks did
/// nothing, and how many of those were followed by a second click close
/// by that did.
pub fn click_report(frames: &[Frame]) -> Vec<String> {
    let mut out = vec![
        String::new(),
        "[Clic] (formato 6, DF-1: ogni pressione e rilascio del tasto sinistro; posizioni in punti di Volumen; \"preso\" = lo stato del comando è cambiato in quel fotogramma o nel successivo)".into(),
    ];
    let pt = |p: [f32; 2]| format!("({:.1}, {:.1})", p[0], p[1]);
    let dist = |a: [f32; 2], b: [f32; 2]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
    let snap = |s: Option<([f32; 2], &'static str)>, from: [f32; 2]| match s {
        Some((at, kind)) => format!(
            "{} a {} (a {:.1} dal tasto)",
            if kind.is_empty() { "punto" } else { kind },
            pt(at),
            dist(at, from)
        ),
        None => "nessuno".into(),
    };
    // (time, where, taken) of each click, at its release, for the second
    // clicks: a click is taken if its press or its release moved the
    // command on (commands take their point as the button goes down)
    let mut releases: Vec<(f64, [f32; 2], bool, bool)> = vec![];
    let (mut presses, mut ups, mut counted) = (0, 0, 0);
    let mut press_taken = false;
    for (i, f) in frames.iter().enumerate() {
        if f.buttons.is_empty() {
            continue;
        }
        let before = i.checked_sub(1).map(|j| &frames[j]);
        let after = frames.get(i + 1);
        let taken = before.is_some_and(|b| b.doing.progress != f.doing.progress)
            || after.is_some_and(|a| a.doing.progress != f.doing.progress);
        for b in &f.buttons {
            if b.pressed {
                presses += 1;
                press_taken = taken;
            } else {
                ups += 1;
                if f.clicked {
                    counted += 1;
                }
                releases.push((f.t, b.at, f.clicked, taken || press_taken));
                press_taken = false;
            }
            out.push(format!(
                "t {:.3} s · fotogramma {i} ({} ms dal precedente) · {} a {} · fase {} · comando {} · snap mostrato nel fotogramma prima: {} · snap mostrato in questo fotogramma: {} · cursore letto dal fotogramma: {}{} · stato del comando cambiato: {}",
                f.t,
                f.interval_ms.map_or("-".into(), |v| format!("{v:.0}")),
                if b.pressed { "pressione" } else { "rilascio" },
                pt(b.at),
                f.phase().label(),
                f.doing.command,
                snap(before.and_then(|p| p.snap_shown), b.at),
                snap(f.snap_shown, b.at),
                f.pointer.map_or("-".into(), pt),
                if b.pressed {
                    String::new()
                } else {
                    format!(" · clic per egui: {}", if f.clicked { "sì" } else { "no" })
                },
                if taken { "sì" } else { "no" },
            ));
        }
    }
    if presses + ups == 0 {
        out.push("Nessun clic registrato.".into());
        return out;
    }
    let idle = releases.iter().filter(|r| !r.3).count();
    let second = releases
        .windows(2)
        .filter(|w| !w[0].3 && w[1].3 && w[1].0 - w[0].0 < 2.0 && dist(w[0].1, w[1].1) < 12.0)
        .count();
    out.push(format!(
        "Riepilogo: {presses} pressioni, {ups} rilasci, {counted} contati come clic da egui; clic (pressione e rilascio) senza cambiamento del comando: {idle}; di questi, seguiti entro 2 s da un altro clic a meno di 12 punti che ha cambiato il comando (\"secondo clic necessario\"): {second}"
    ));
    out
}

fn menu_report(frames: &[Frame]) -> Vec<String> {
    let mut o = vec![
        String::new(),
        "[Misure dei menu] (formato 5; misure in pixel della pagina, che sono i punti di Volumen; fisici = pixel dello schermo)".into(),
        format!(
            "Motore delle pagine: {}",
            engine().unwrap_or_else(|| "non comunicato".into())
        ),
    ];
    // every event with its frame's time
    let events: Vec<(f64, &MenuEvent)> = frames
        .iter()
        .flat_map(|f| f.menu.iter().map(move |e| (f.t, e)))
        .collect();
    let asks: Vec<(f64, &MenuAsk)> = events
        .iter()
        .filter_map(|(t, e)| match e {
            MenuEvent::Asked(a) => Some((*t, &**a)),
            _ => None,
        })
        .collect();
    if asks.is_empty() {
        o.push("Nessuna misura chiesta dai menu.".into());
        return o;
    }
    // runs: requests of one menu less than 100 ms apart
    let key = |a: &MenuAsk| a.id.split(" > ").next().unwrap_or("").to_string();
    let mut runs: Vec<Vec<(f64, &MenuAsk)>> = vec![];
    for (t, a) in &asks {
        match runs.last_mut() {
            Some(r) if t - r[r.len() - 1].0 <= 0.1 && key(r[0].1) == key(a) => r.push((*t, a)),
            _ => runs.push(vec![(*t, a)]),
        }
    }
    o.push(format!(
        "Richieste di misura: {}, in {} sequenze (richieste dello stesso menu a meno di 100 ms l'una dall'altra)",
        asks.len(),
        runs.len()
    ));
    for (k, r) in runs.iter().enumerate() {
        let (t0, t1) = (r[0].0, r[r.len() - 1].0);
        let col = |i: usize| r.iter().map(|(_, a)| a.asked[i]).collect::<Vec<f64>>();
        let mut why: Vec<(String, usize)> = vec![];
        for (_, a) in r {
            match why.iter_mut().find(|(w, _)| *w == a.why) {
                Some((_, n)) => *n += 1,
                None => why.push((a.why.clone(), 1)),
            }
        }
        let why: Vec<String> = why.iter().map(|(w, n)| format!("{w} {n}")).collect();
        let mut ids: Vec<&str> = r.iter().map(|(_, a)| a.id.as_str()).collect();
        ids.dedup();
        let scrolls = r
            .iter()
            .filter(|(_, a)| a.scroll.iter().any(|b| *b))
            .count();
        let first = r[0].1;
        let last = r[r.len() - 1].1;
        o.push(format!(
            "Sequenza {}: da {t0:.3} a {t1:.3} s, {} richieste; menu {}; cause {}; larghezza {}; altezza {}; spostamento a sinistra {}; con barre di scorrimento {}; finestra della pagina da {}x{} a {}x{}; scala {}",
            k + 1,
            r.len(),
            ids.join(", "),
            why.join(", "),
            trend(&col(0)),
            trend(&col(1)),
            trend(&col(2)),
            scrolls,
            first.win[0],
            first.win[1],
            last.win[0],
            last.win[1],
            first.dpr
        ));
    }
    let f = |v: &[Option<f64>]| -> String {
        v.iter()
            .map(|x| x.map_or("-".into(), |x| format!("{x}")))
            .collect::<Vec<_>>()
            .join("x")
    };
    let list = |v: &[[f64; 2]]| -> String {
        v.iter()
            .map(|[w, h]| format!("{w}x{h}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    o.push(
        "Ogni richiesta e ogni collocazione, in ordine (t = secondi della registrazione):".into(),
    );
    for (t, e) in &events {
        o.push(match e {
            MenuEvent::Asked(a) => format!(
                "  {t:.3} chiesta | {} | causa {} | prima {} | ora {}x{} spostamento {}{} | naturali {} | riquadri {} | barre {} | finestra della pagina {}x{} (client {}x{}) | scala {} | in Volumen prima {}x{} spostamento {}",
                a.id,
                a.why,
                f(&a.prev),
                a.asked[0],
                a.asked[1],
                a.asked[2],
                a.raw
                    .map_or(String::new(), |[w, h]| format!(" (prima di arrotondare {w:.3}x{h:.3})")),
                list(&a.nat),
                a.boxes
                    .iter()
                    .map(|b| format!("{:.2},{:.2} {:.2}x{:.2}", b[0], b[1], b[2], b[3]))
                    .collect::<Vec<_>>()
                    .join("; "),
                a.scroll
                    .iter()
                    .map(|b| if *b { "sì" } else { "no" })
                    .collect::<Vec<_>>()
                    .join(","),
                a.win[0],
                a.win[1],
                a.win[2],
                a.win[3],
                a.dpr,
                a.had[0],
                a.had[1],
                a.had[2]
            ),
            MenuEvent::Placed(p) => format!(
                "  {t:.3} applicata | punti {:.3},{:.3} {:.3}x{:.3} | fisici {},{} {}x{} | scala {} | arrotondamento larghezza {:+.3}, altezza {:+.3} punti",
                p.points[0],
                p.points[1],
                p.points[2],
                p.points[3],
                p.phys[0],
                p.phys[1],
                p.phys[2],
                p.phys[3],
                p.scale,
                p.phys[2] as f32 / p.scale - p.points[2],
                p.phys[3] as f32 / p.scale - p.points[3]
            ),
        });
    }
    o
}

/// The report's lines on the web panes (format 4).
fn web_report(frames: &[Frame]) -> Vec<String> {
    let w = web_summary(frames);
    let mut o = vec![
        String::new(),
        "[Pannelli web: menu, barre, finestre] (formato 4; i tempi di una parte comprendono le parti dentro di essa; CPU = tempo di calcolo del thread di Volumen, attesa = tempo meno CPU: risposte di WebView2, sistema)".into(),
    ];
    for (name, what, frames, sp, total, cpu) in &w.parts {
        if *frames == 0 {
            o.push(format!("{what} [{name}]: in 0 fotogrammi; nessun dato"));
            continue;
        }
        o.push(format!(
            "{what} [{name}]: in {frames} fotogrammi; per fotogramma {}; totale {total:.1} ms; {}",
            fmt_spread(*sp),
            match cpu {
                Some(c) => format!(
                    "di cui CPU {c:.1} ms, attesa {:.1} ms",
                    (total - c).max(0.0)
                ),
                None => "CPU non disponibile su questo sistema".into(),
            }
        ));
    }
    o.push(format!(
        "Resto di Menu e barre non diviso in parti (meno le parti qui sopra, la barra in alto e la colonna di sinistra): {}",
        fmt_spread(w.rest)
    ));
    let list = |prefix: &str| -> String {
        let v: Vec<String> = w
            .counts
            .iter()
            .filter(|(n, _)| n.starts_with(prefix))
            .map(|(n, k)| format!("{} {k}", n.trim_start_matches(prefix)))
            .collect();
        if v.is_empty() {
            "nessuno".into()
        } else {
            v.join(", ")
        }
    };
    let total = |prefix: &str| -> u32 {
        w.counts
            .iter()
            .filter(|(n, _)| n.starts_with(prefix))
            .map(|(_, k)| k)
            .sum()
    };
    o.push(format!(
        "Messaggi ricevuti dalle pagine: {} ({})",
        total("web# recv "),
        list("web# recv ")
    ));
    o.push(format!(
        "Contenuti inviati alle pagine, per pannello: {} ({})",
        total("web# sent "),
        list("web# sent ")
    ));
    o.push(format!(
        "Contenuti non inviati perché identici all'ultimo inviato, per pannello: {} ({})",
        total("web# same "),
        list("web# same ")
    ));
    o.push(format!(
        "Altri script eseguiti nelle pagine: {}",
        w.count("web# script")
    ));
    o.push(format!(
        "Pannelli spostati: {}; ridimensionati: {}; richieste con posizione e misura già in uso (saltate): {}",
        w.count("web# move"),
        w.count("web# resize"),
        w.count("web# place same")
    ));
    o.push(format!(
        "Misure chieste dalle pagine uguali a quella in uso: {} su {}",
        w.count("web# size same"),
        w.count("web# recv size")
    ));
    o.push(format!(
        "Focus dato a un pannello: {}; restituito alle viste: {}",
        w.count("web# focus pane"),
        w.count("web# focus views")
    ));
    o.push(
        "Popup aperti e suggerimenti mostrati (fotogrammi; Menu e barre per fotogramma):".into(),
    );
    if w.popups.is_empty() {
        o.push("  nessuno".into());
    }
    for (k, n, sp) in &w.popups {
        let what = match *k {
            "web# popup menu" => "menu della barra in alto",
            "web# popup context" => "menu contestuale (clic destro)",
            "web# popup rail" => "menu della colonna ripiegata",
            "web# popup palette" => "tavolozza dei comandi",
            "web# popup dialog" => "finestra di dialogo",
            "web# popup toolhelp" => "aiuto rapido dello strumento",
            "web# tip" => "suggerimento (tooltip) di una pagina",
            _ => "altro menu (barra di stato, opzioni)",
        };
        o.push(format!("  {what}: {n} fotogrammi; {}", fmt_spread(*sp)));
    }
    o.push(String::new());
    o.push("[Cause dei fotogrammi] (formato 4: chi ha chiesto il fotogramma, dalle richieste registrate da egui; Menu e barre per fotogramma)".into());
    for (c, n, sp) in &w.causes {
        let what = match *c {
            "input" => "input (mouse, tastiera) sulla finestra di Volumen",
            "pagina web" => "messaggio di una pagina web (menu, barre, finestre)",
            "Volumen" => "richiesta immediata del codice di Volumen",
            "egui" => "richiesta immediata di egui (animazioni, suggerimenti)",
            "diagnostica" => "richiesta immediata del pannello della diagnostica",
            "seconda passata" => "seconda passata di egui (un fotogramma in più dopo ogni richiesta immediata; le richieste ritardate ripetute non contano)",
            _ => "richiesta ritardata (timer: salvataggio automatico, pannello della diagnostica, attesa di un suggerimento, su Linux il ciclo GTK delle pagine)",
        };
        o.push(format!("{what}: {n} fotogrammi; {}", fmt_spread(*sp)));
    }
    if !w.requests.is_empty() {
        let top: Vec<String> = w
            .requests
            .iter()
            .take(12)
            .map(|(r, k)| format!("{r} {k}"))
            .collect();
        o.push(format!(
            "Richieste registrate, per chi le ha fatte, file e riga (in quanti fotogrammi): {}",
            top.join(", ")
        ));
    }
    o.push(String::new());
    o.push("[Latenza misurata nelle pagine] (formato 4; orologio della pagina: dall'input ricevuto dalla pagina al suo fotogramma successivo; la luce sul monitor arriva dopo)".into());
    o.push(format!(
        "Input nella pagina fino al suo fotogramma successivo: {}",
        fmt_spread(w.page_local)
    ));
    if w.page_round.is_empty() {
        o.push("Andata e ritorno (messaggio a Volumen, risposta, fotogramma della pagina): nessun dato".into());
    }
    for (k, sp) in &w.page_round {
        o.push(format!(
            "Andata e ritorno dopo un messaggio {k} (fino al fotogramma della pagina dopo la risposta di Volumen): {}",
            fmt_spread(*sp)
        ));
    }
    o.push(match cpu_clock_check() {
        Some((busy, idle)) => format!(
            "Verifica del tempo CPU su questo computer: 5 ms di calcolo misurati come {busy:.1} ms di CPU, 5 ms di attesa come {idle:.1} ms (se non tornano, CPU e attesa delle parti non sono affidabili)"
        ),
        None => "Verifica del tempo CPU: non disponibile su questo sistema".into(),
    });
    o
}

/// The report's format: 5 since 3/12/2026, later (the menus' sizes asked
/// for and applied, the pages' engine: a block more); 4 since 3/12/2026 (the web panes' parts timed
/// and as CPU time, their messages, contents and placements counted, why
/// each frame was drawn, the pages' own latency; two columns more at the
/// end of each frame's row); 3 since 2/12/2026 (a move armed from a button,
/// waiting for a view, is "command waiting", not dragging; a window
/// selection being dragged is dragging); 2 from 1/12/2026 (phases, drag
/// FPS from frames over time, OSNAP, selection and command per frame, the
/// right column measured as a difference); 1 before. What changed is in
/// docs/prestazioni/diagnostica-formati.md.
pub const REPORT_FORMAT: u32 = 6;

static PRESENTATION: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// P-6: how the window's frames reach the screen, as the app asked the
/// graphics card at start. Until P-6 the report said "up to 2 frames
/// queued", a fixed text that no longer matched eframe's default (1).
pub fn set_presentation(mode: &str, latency: Option<u32>, backend: &str) {
    let queued = match latency {
        Some(1) => "al massimo 1 fotogramma in coda".to_string(),
        Some(n) => format!("al massimo {n} fotogrammi in coda"),
        None => "fotogrammi in coda scelti dal motore grafico".to_string(),
    };
    let note = match backend {
        "Vulkan" => "; con Vulkan il driver può tenerne di più (numero minimo di immagini), non rilevabile dal programma",
        "Gl" => "; con OpenGL il limite non si applica (decide il driver)",
        _ => "",
    };
    let _ = PRESENTATION.set(format!(
        "{mode}, {queued} (impostazione chiesta alla scheda grafica{note})"
    ));
}

/// How the frames reach the screen, for the report.
pub fn presentation() -> String {
    PRESENTATION
        .get()
        .cloned()
        .unwrap_or_else(|| "non rilevata (senza scheda grafica)".into())
}

/// The civil date (year, month, day) of a count of days since 1/1/1970
/// (Howard Hinnant's algorithm).
fn civil(day: i64) -> (i64, i64, i64) {
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// A report's file name: when (UTC) and which build.
pub fn report_name() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    let (day, s) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let (y, m, d) = civil(day);
    format!(
        "Volumen-diagnostica-{y:04}{m:02}{d:02}-{:02}{:02}{:02}-{}.txt",
        s / 3600,
        s / 60 % 60,
        s % 60,
        env!("CREABIM_COMMIT").replace(|c: char| !c.is_ascii_alphanumeric(), "_")
    )
}

/// The element kinds of `model`, counted (the kind's name only).
pub fn kinds(model: &creabim_core::Model) -> Vec<(String, usize)> {
    let mut by: HashMap<String, usize> = HashMap::new();
    for e in model.iter() {
        let k = format!("{:?}", e.kind);
        let k = k.split(['(', ' ', '{']).next().unwrap_or("?").to_string();
        *by.entry(k).or_insert(0) += 1;
    }
    let mut v: Vec<_> = by.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    use super::ONE;

    fn frame(t: f64, interval: Option<f64>, cpu: Option<f64>, events: u32, working: bool) -> Frame {
        Frame {
            t,
            interval_ms: interval,
            cpu_ms: cpu,
            events,
            working,
            ..Default::default()
        }
    }

    #[test]
    fn spread_gives_the_median_percentiles_and_maximum() {
        let v: Vec<f64> = (1..=100).map(f64::from).collect();
        let s = spread(&v).unwrap();
        assert_eq!(
            (s.n, s.p50, s.p95, s.p99, s.max),
            (100, 51.0, 95.0, 99.0, 100.0)
        );
        assert!(spread(&[]).is_none());
    }

    #[test]
    fn idle_gaps_are_not_counted_as_slowness() {
        // two bursts of interaction at 16 ms, a 2 s pause between them
        let mut f = vec![];
        let mut t = 0.0;
        for i in 0..10 {
            f.push(frame(t, (i > 0).then_some(16.0), Some(5.0), 1, false));
            t += 0.016;
        }
        t += 2.0;
        f.push(frame(t, Some(2000.0), Some(5.0), 1, false));
        for _ in 0..10 {
            t += 0.016;
            f.push(frame(t, Some(16.0), Some(5.0), 1, false));
        }
        let s = summarize(&f);
        let i = s.interval.unwrap();
        assert_eq!(i.max, 16.0, "the pause is idleness, not a slow frame");
        assert!((s.fps.unwrap() - 62.5).abs() < 0.01);
        assert_eq!(
            s.wait.unwrap().p50,
            11.0,
            "the wait is estimated as interval less CPU"
        );
    }

    #[test]
    fn slow_frames_in_a_row_are_slowness_not_idleness() {
        // frames of 600 ms of work each, one after the other
        let mut f = vec![];
        for i in 0..6 {
            f.push(frame(
                f64::from(i) * 0.61,
                (i > 0).then_some(610.0),
                Some(600.0),
                1,
                true,
            ));
        }
        let s = summarize(&f);
        let i = s.interval.expect("the slow frames are measured");
        assert_eq!((i.n, i.max), (5, 610.0));
        assert!(s.fps.unwrap() < 2.0);
    }

    #[test]
    fn a_model_change_with_nothing_moving_is_an_idle_update() {
        let mut busy = frame(0.0, None, None, 0, true);
        busy.model_changed = true;
        let mut moved = frame(0.0, None, None, 1, true);
        moved.model_changed = true;
        assert!(busy.idle_update());
        assert!(!moved.idle_update());
        assert_eq!(summarize(&[busy, moved]).idle_updates, 1);
    }

    #[test]
    fn off_nothing_is_kept_and_on_frames_and_sections_are() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        set_enabled(false);
        frame_begin(1, true, false, None);
        section("snap exclusion", 3.0);
        frame_end(true, true, Default::default());
        assert!(recent(60.0).is_empty(), "off: nothing kept");
        set_enabled(true);
        frame_begin(1, true, false, None);
        section("snap exclusion", 3.0);
        section("snap exclusion", 2.0);
        count("worker: drawing started");
        frame_end(true, true, Default::default());
        frame_begin(0, false, false, Some(0.012));
        frame_end(false, false, Default::default());
        let f = recent(60.0);
        assert_eq!(f.len(), 2);
        assert_eq!(f[0].section("snap exclusion"), Some((5.0, 2)));
        assert_eq!(f[0].section("worker: drawing started"), Some((0.0, 1)));
        let cpu = f[0]
            .cpu_ms
            .expect("eframe's CPU time goes to the frame it measured");
        assert!((cpu - 12.0).abs() < 1e-3, "{cpu}");
        set_enabled(false);
        assert!(recent(60.0).is_empty(), "off again: dropped");
    }

    #[test]
    fn a_recording_keeps_the_frames_of_its_time() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        set_enabled(true);
        start_recording();
        assert!(recording_left().unwrap() > RECORD_SECONDS - 1.0);
        for _ in 0..5 {
            frame_begin(1, true, false, Some(0.004));
            frame_end(true, false, Default::default());
        }
        assert!(take_recording(false).is_none(), "not before its time");
        let r = take_recording(true).unwrap();
        assert_eq!(r.len(), 5);
        assert!(recording_left().is_none());
        set_enabled(false);
    }

    #[test]
    fn the_report_names_no_project_and_no_path() {
        let mut model = creabim_core::starter::starter_house();
        let secret = "Villa Segreta Rossi";
        let id = model.iter().next().unwrap().id;
        let mut e = model.get(id).unwrap().clone();
        e.name = secret.into();
        model = creabim_core::Model::from_elements(model.iter().cloned().map(|x| {
            if x.id == id {
                e.clone()
            } else {
                x
            }
        }))
        .unwrap();
        let ctx = Context {
            gpu: "Scheda (Dx12, driver 1)".into(),
            os: "Windows 11".into(),
            window: "3840 x 2160 pixel, scala 1.5".into(),
            settings: vec![("Stile 3D".into(), "Shaded".into())],
            elements: kinds(&model),
            selected: 3,
            command: "Move".into(),
        };
        let mut f = frame(0.0, None, Some(4.0), 1, true);
        f.sections.push(("snap exclusion", 2.0, 1));
        let text = report(&ctx, &[f.clone(), f]);
        assert!(!text.contains(secret), "no element names");
        assert!(
            !text.contains("/home") && !text.contains("C:\\"),
            "no paths"
        );
        for want in [
            "[Sistema]",
            "Scheda (Dx12, driver 1)",
            "Elementi selezionati: 3",
            "Comando attivo: Move",
            "Wall:",
            "Tempo GPU: non disponibile",
            "non misurabile dal programma",
            "Snap: esclusione degli elementi in movimento",
            "[Fotogrammi]",
        ] {
            assert!(text.contains(want), "the report says {want:?}:\n{text}");
        }
    }

    /// A frame of a Move at `t` s, `interval` ms after the one before.
    fn moving(t: f64, interval: f64, cpu: f64, before: bool, after: bool, active: bool) -> Frame {
        let mut f = frame(t, Some(interval), Some(cpu), 1, active || after);
        f.pointer_moved = true;
        f.followed_before = before;
        f.doing = Doing {
            command: "Move".into(),
            active,
            following: after,
            osnap: true,
            selected: 640,
            progress: 0,
        };
        f
    }

    /// Format 6 (DF-1): each press and release with the snap shown the
    /// frame before, and whether the command took it; a click that did
    /// nothing followed by one close by that did is a second click needed.
    #[test]
    fn the_report_lists_the_clicks_and_the_ones_lost() {
        let at = |t: f64, progress: u64| {
            let mut f = moving(t, 16.0, 5.0, true, true, true);
            f.doing.progress = progress;
            f.snap_shown = Some(([100.0, 50.0], "Endpoint"));
            f
        };
        let press = |f: &mut Frame, p: bool, x: f32| {
            f.buttons.push(Button {
                pressed: p,
                at: [x, 50.0],
            })
        };
        let mut frames = vec![at(0.0, 1)];
        // a click taken: the command moves on in the frame of the release
        let mut f = at(0.1, 1);
        press(&mut f, true, 101.0);
        frames.push(f);
        let mut f = at(0.2, 2);
        press(&mut f, false, 101.0);
        f.clicked = true;
        frames.push(f);
        frames.push(at(0.3, 2));
        // one lost (egui saw no click), then a second one that is taken
        let mut f = at(1.0, 2);
        press(&mut f, true, 103.0);
        press(&mut f, false, 103.0);
        frames.push(f);
        frames.push(at(1.1, 2));
        let mut f = at(1.5, 2);
        press(&mut f, true, 104.0);
        frames.push(f);
        let mut f = at(1.6, 3);
        press(&mut f, false, 104.0);
        f.clicked = true;
        frames.push(f);
        let text = click_report(&frames).join("\n");
        for want in [
            "[Clic]",
            "rilascio a (101.0, 50.0)",
            "snap mostrato nel fotogramma prima: Endpoint a (100.0, 50.0) (a 1.0 dal tasto)",
            "clic per egui: no",
            "Riepilogo: 3 pressioni, 3 rilasci, 2 contati come clic da egui; clic (pressione e rilascio) senza cambiamento del comando: 1; di questi, seguiti entro 2 s da un altro clic a meno di 12 punti che ha cambiato il comando (\"secondo clic necessario\"): 1",
        ] {
            assert!(text.contains(want), "{want}\n{text}");
        }
        assert!(click_report(&[at(0.0, 1)])
            .join("\n")
            .contains("Nessun clic registrato."));
    }

    #[test]
    fn each_frame_has_its_phase() {
        let p = |before, after, active| moving(0.0, 16.0, 5.0, before, after, active).phase();
        assert_eq!(p(false, false, false), Phase::Idle);
        assert_eq!(p(false, false, true), Phase::Waiting);
        assert_eq!(p(false, true, true), Phase::Starting);
        assert_eq!(p(true, true, true), Phase::Dragging);
        assert_eq!(p(true, false, false), Phase::Ending);
    }

    #[test]
    fn a_frame_begins_followed_as_the_one_before_left_things() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        set_enabled(true);
        let follow = Doing {
            following: true,
            active: true,
            ..Default::default()
        };
        frame_begin(1, true, false, None);
        frame_end(true, false, follow.clone());
        frame_begin(1, true, false, None);
        frame_end(true, true, follow);
        frame_begin(1, false, true, None);
        frame_end(false, true, Doing::default());
        let f = recent(60.0);
        let phases: Vec<Phase> = f.iter().map(Frame::phase).collect();
        assert_eq!(phases, [Phase::Starting, Phase::Dragging, Phase::Ending]);
        set_enabled(false);
    }

    #[test]
    fn the_drag_fps_are_its_frames_over_its_time_not_the_mixed_median() {
        // 30 frames of selection at 60 fps, then a drag at 20 fps for 2 s:
        // the old figure, 1000 over the mixed median, said 60
        let mut f = vec![];
        let mut t = 0.0;
        for _ in 0..90 {
            f.push(moving(t, 16.0, 4.0, false, false, false));
            t += 0.016;
        }
        f.push(moving(t, 16.0, 40.0, false, true, true));
        for _ in 0..40 {
            t += 0.050;
            f.push(moving(t, 50.0, 45.0, true, true, true));
        }
        t += 0.050;
        f.push(moving(t, 50.0, 30.0, true, false, false));
        let s = summarize(&f);
        assert!(s.fps.unwrap() > 55.0, "the old method: {:?}", s.fps);
        let drag = s
            .phases
            .iter()
            .find(|p| p.phase == Phase::Dragging)
            .unwrap();
        assert_eq!(drag.frames, 40);
        assert!((drag.fps.unwrap() - 20.0).abs() < 0.01, "{:?}", drag.fps);
        assert_eq!(drag.cpu_moving.unwrap().p50, 45.0);
        assert_eq!(s.drag_osnap, (40, 0));
        assert_eq!(s.drag_selected, Some((640, 640)));
        assert_eq!(s.drag_commands, ["Move"]);
        let order: Vec<Phase> = s.phases.iter().map(|p| p.phase).collect();
        assert_eq!(
            order,
            [Phase::Idle, Phase::Starting, Phase::Dragging, Phase::Ending]
        );
    }

    #[test]
    fn the_right_column_is_the_difference_of_its_two_timers() {
        let mut f = moving(0.0, 16.0, 30.0, true, true, true);
        f.sections = vec![
            ("frame: properties on", 41.3, 1),
            ("frame: areas on", 27.3, 1),
            ("properties", 0.08, 1),
        ];
        let s = summarize(&[f]);
        let col = s
            .drag_sections
            .iter()
            .find(|x| x.0 == "right column")
            .unwrap();
        assert!((col.3.unwrap().p50 - 14.0).abs() < 1e-9);
        let props = s
            .drag_sections
            .iter()
            .find(|x| x.0 == "properties")
            .unwrap();
        assert_eq!(props.3.unwrap().p50, 0.08, "the tab's content alone");
        assert!(
            !SECTIONS.iter().any(|x| x.2 == "Pannello proprietà"),
            "the misleading label is gone"
        );
    }

    #[test]
    fn the_report_has_the_phases_and_each_frame_its_state() {
        let ctx = Context::default();
        let frames = [
            moving(0.0, 16.0, 5.0, false, true, true),
            moving(0.016, 16.0, 5.0, true, true, true),
            moving(0.032, 16.0, 5.0, true, false, false),
        ];
        let text = report(&ctx, &frames);
        assert!(text.contains(&format!("Formato del rapporto: {REPORT_FORMAT}")));
        assert!(text.contains("[Fasi]"));
        assert!(text.contains("trascinamento: 1 fotogrammi"));
        assert!(text.contains("OSNAP acceso in 1 fotogrammi, spento in 0"));
        let rows: Vec<&str> = text
            .lines()
            .skip_while(|l| !l.starts_with("[Fotogrammi]"))
            .collect();
        // format 4 adds two columns at the end (cause, page latencies):
        // the first 14 are as in format 3
        assert_eq!(rows[0].split(';').count(), 16);
        assert_eq!(
            rows[2].split(';').take(14).skip(10).collect::<Vec<_>>(),
            ["trascinamento", "1", "640", "Move"],
            "{}",
            rows[2]
        );
        // the columns of format 1 stay where they were: old scripts read them
        assert_eq!(rows[2].split(';').nth(4), Some("1"));
    }

    /// Format 4: off, a web call is not timed at all; on, it is timed as
    /// its time and as the thread's CPU time, and a wait counts as time,
    /// not as CPU.
    #[test]
    fn a_web_call_is_timed_as_time_and_cpu_only_when_on() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        set_enabled(false);
        assert!(
            timed("web: send", "web: send cpu").is_none(),
            "off: nothing"
        );
        set_enabled(true);
        frame_begin(0, false, false, None);
        {
            // work until this thread has used 4 ms of CPU (or, where that
            // is not known, 4 ms have passed)
            let _t = timed("web: send", "web: send cpu");
            let (t0, c0) = (Instant::now(), thread_cpu_ns());
            let mut x = 1u64;
            loop {
                x = std::hint::black_box(x.wrapping_mul(3).wrapping_add(1));
                let done = match (c0, thread_cpu_ns()) {
                    (Some(a), Some(b)) => b - a >= 4_000_000,
                    _ => t0.elapsed().as_secs_f64() >= 0.004,
                };
                if done {
                    break;
                }
            }
        }
        {
            let _t = timed("web: resize", "web: resize cpu");
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        frame_end(false, false, Default::default());
        let f = recent(60.0).pop().unwrap();
        set_enabled(false);
        let (send, _) = f.section("web: send").unwrap();
        let (resize, _) = f.section("web: resize").unwrap();
        assert!(send >= 4.0 && resize >= 4.0, "{send} {resize}");
        if thread_cpu_ns().is_some() {
            let (cpu, _) = f.section("web: send cpu").unwrap();
            let (wait, _) = f.section("web: resize cpu").unwrap();
            assert!(
                cpu >= 3.9 && cpu <= send + 0.1,
                "working: CPU {cpu} of {send}"
            );
            assert!(wait < 1.0, "waiting: CPU {wait} of {resize}");
        }
    }

    /// Format 4: the thread's CPU clock tells work from waiting here (the
    /// check each report repeats on the user's computer).
    #[test]
    fn the_cpu_clock_tells_work_from_waiting() {
        if let Some((busy, idle)) = cpu_clock_check() {
            // tests run side by side: the busy loop may be kept waiting
            assert!(busy > 0.5 && busy < 6.0, "5 ms of work: {busy} ms of CPU");
            assert!(idle < 1.0, "5 ms of waiting: {idle} ms of CPU");
        } else {
            #[cfg(target_os = "linux")]
            panic!("the thread's CPU time is known on Linux");
        }
    }

    /// Format 4: what drew a frame, most direct first.
    #[test]
    fn each_frame_has_its_cause() {
        let mut f = frame(0.0, None, None, 0, false);
        assert_eq!(frame_cause(&f, &[]), "ritardata", "asked for only later");
        assert_eq!(frame_causes_text(&f), "ritardata");
        f.immediate = true;
        assert_eq!(frame_cause(&f, &[]), "seconda passata");
        assert_eq!(frame_causes_text(&f), "seconda passata");
        f.causes = vec![(
            ".cargo/registry/src/x/egui-0.36.2/src/containers/area.rs",
            642,
        )];
        assert_eq!(frame_cause(&f, &[]), "egui");
        f.causes.push(("crates/creabim-app/src/diagui.rs", 10));
        assert_eq!(frame_cause(&f, &[]), "egui", "egui before the panel");
        f.causes
            .push(("crates\\creabim-app\\src\\planview.rs", 1437));
        assert_eq!(frame_cause(&f, &[]), "Volumen");
        f.causes.push(("crates/creabim-app/src/webui.rs", 207));
        assert_eq!(frame_cause(&f, &[]), "pagina web");
        // a call seen asking only for later frames does not make one at once
        assert_eq!(
            frame_cause(&f, &[("crates/creabim-app/src/webui.rs", 207)]),
            "Volumen"
        );
        assert_eq!(
            frame_cause(
                &f,
                &[
                    ("crates/creabim-app/src/webui.rs", 207),
                    ("crates\\creabim-app\\src\\planview.rs", 1437),
                    (
                        ".cargo/registry/src/x/egui-0.36.2/src/containers/area.rs",
                        642
                    ),
                    ("crates/creabim-app/src/diagui.rs", 10),
                ]
            ),
            "seconda passata"
        );
        f.events = 2;
        assert_eq!(frame_cause(&f, &[]), "input");
        assert_eq!(
            frame_causes_text(&f),
            "input+egui:area.rs:642+diagnostica:diagui.rs:10+Volumen:planview.rs:1437+pagina web:webui.rs:207"
        );
        assert_eq!(cause_name("C:\\Users\\x\\egui\\area.rs", 3), "area.rs:3");
    }

    #[test]
    fn messages_and_popups_have_their_kinds() {
        assert_eq!(received("size"), "web# recv size");
        assert_eq!(received("something new"), "web# recv other");
        assert_eq!(message_kind("act"), "act");
        assert_eq!(popup_kind("menu:File"), "web# popup menu");
        assert_eq!(popup_kind("context"), "web# popup context");
        assert_eq!(popup_kind("ctx:3d"), "web# popup context");
        assert_eq!(popup_kind("rail:Views"), "web# popup rail");
        assert_eq!(popup_kind("palette"), "web# popup palette");
        assert_eq!(popup_kind("newproject"), "web# popup dialog");
        assert_eq!(popup_kind("closeask"), "web# popup dialog");
        assert_eq!(popup_kind("toolhelp"), "web# popup toolhelp");
        assert_eq!(popup_kind("osnapmenu"), "web# popup other");
        assert!(is_count("web# recv size") && !is_count("web: send"));
    }

    /// Format 4: causes and page samples go to the frame being made, on
    /// its own thread only; off, nowhere.
    #[test]
    fn causes_and_page_samples_go_to_the_frame_being_made() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        set_enabled(false);
        frame_causes(vec![("webui.rs", 1)], true);
        page_samples(&[1.0], &[]);
        set_enabled(true);
        frame_begin(0, false, false, None);
        frame_causes(vec![("crates/creabim-app/src/webui.rs", 207)], true);
        page_samples(&[12.5], &[("size", 30.0)]);
        page_samples(&[7.5], &[]);
        std::thread::spawn(|| {
            frame_causes(vec![("other thread", 1)], true);
            page_samples(&[99.0], &[]);
        })
        .join()
        .unwrap();
        frame_end(false, false, Default::default());
        let f = recent(60.0).pop().unwrap();
        set_enabled(false);
        assert_eq!(f.causes, vec![("crates/creabim-app/src/webui.rs", 207)]);
        assert!(f.immediate);
        assert_eq!(f.page_local, vec![12.5, 7.5]);
        assert_eq!(f.page_round, vec![("size", 30.0)]);
    }

    /// Format 4: the web panes' block sums the parts (time, CPU, wait),
    /// counts messages, contents and placements, sorts frames by cause and
    /// popups by kind, and gives the pages' latency; each frame's row has
    /// two columns more at its end, the others where they were.
    #[test]
    fn the_report_has_the_web_panes_block() {
        let mut a = frame(0.0, None, Some(20.0), 0, false);
        a.sections = vec![
            ("web_panels", 18.0, 1),
            ("web: resize", 12.0, 1),
            ("web: resize cpu", 2.0, 1),
            ("web: send", 3.0, 2),
            ("web: send cpu", 1.0, 2),
            ("web# recv size", 0.0, 2),
            ("web# recv tip", 0.0, 1),
            ("web# size same", 0.0, 1),
            ("web# sent popup", 0.0, 2),
            ("web# same left", 0.0, 1),
            ("web# resize", 0.0, 1),
            ("web# popup menu", 0.0, 1),
        ];
        a.causes = vec![("crates/creabim-app/src/webui.rs", 207)];
        a.immediate = true;
        a.page_local = vec![8.0];
        a.page_round = vec![("size", 40.0)];
        let mut b = frame(0.5, Some(500.0), Some(2.0), 0, false);
        b.causes = vec![("crates/creabim-app/src/diagui.rs", 120)];
        b.sections = vec![("web_panels", 1.0, 1), ("web# place same", 0.0, 3)];
        assert_eq!(
            later_calls(&[a.clone(), b.clone()]),
            vec![("crates/creabim-app/src/diagui.rs", 120)],
            "the panel's call asked only for a later frame"
        );
        let w = web_summary(&[a.clone(), b.clone()]);
        assert_eq!(w.count("web# recv size"), 2);
        assert_eq!(w.count("web# place same"), 3);
        let resize = w.parts.iter().find(|p| p.0 == "web: resize").unwrap();
        assert_eq!((resize.2, resize.4, resize.5), (1, 12.0, Some(2.0)));
        assert_eq!(
            w.causes.iter().map(|c| (c.0, c.1)).collect::<Vec<_>>(),
            vec![("pagina web", 1), ("ritardata", 1)]
        );
        assert_eq!(w.popups[0].0, "web# popup menu");
        let text = report(&Context::default(), &[a, b]);
        assert!(text.contains(&format!("Formato del rapporto: {REPORT_FORMAT}")));
        for want in [
            "[Pannelli web: menu, barre, finestre]",
            "Ridimensionamento di un pannello (WebView2: la misura cambia) [web: resize]: in 1 fotogrammi",
            "totale 12.0 ms; di cui CPU 2.0 ms, attesa 10.0 ms",
            "Messaggi ricevuti dalle pagine: 3 (size 2, tip 1)",
            "Contenuti inviati alle pagine, per pannello: 2 (popup 2)",
            "Contenuti non inviati perché identici all'ultimo inviato, per pannello: 1 (left 1)",
            "Pannelli spostati: 0; ridimensionati: 1; richieste con posizione e misura già in uso (saltate): 3",
            "Misure chieste dalle pagine uguali a quella in uso: 1 su 2",
            "menu della barra in alto: 1 fotogrammi",
            "[Cause dei fotogrammi]",
            "messaggio di una pagina web (menu, barre, finestre): 1 fotogrammi",
            "richiesta ritardata (timer: salvataggio automatico",
            "(ritardata) diagnostica:diagui.rs:120 1",
            "[Latenza misurata nelle pagine]",
            "Input nella pagina fino al suo fotogramma successivo: mediana 8.0 ms",
            "Andata e ritorno dopo un messaggio size",
            "Verifica del tempo CPU",
        ] {
            assert!(text.contains(want), "the report says {want:?}:\n{text}");
        }
        let rows: Vec<&str> = text
            .lines()
            .skip_while(|l| !l.starts_with("[Fotogrammi]"))
            .collect();
        assert!(rows[0].ends_with(";comando;causa;latenze_pagina_ms"));
        assert_eq!(rows[0].split(';').count(), 16);
        assert!(
            rows[1].ends_with(";Select;pagina web:webui.rs:207;locale 8.0 size 40.0")
                || rows[1].ends_with(";;pagina web:webui.rs:207;locale 8.0 size 40.0"),
            "{}",
            rows[1]
        );
        assert!(
            rows[2].ends_with(";ritardata+diagnostica:diagui.rs:120;"),
            "{}",
            rows[2]
        );
    }

    /// Format 5: a run of sizes is told steady, growing, shrinking, back
    /// and forth or otherwise.
    #[test]
    fn a_run_of_sizes_has_its_trend() {
        assert_eq!(trend(&[695.0]), "una sola richiesta");
        assert_eq!(trend(&[695.0, 695.0, 695.0]), "ferma a 695");
        assert_eq!(
            trend(&[695.0, 696.0, 697.0, 698.0]),
            "cresce da 695 a 698 (3 passi di 1)"
        );
        assert_eq!(
            trend(&[700.0, 699.0, 697.0]),
            "cala da 700 a 697 (2 passi di 1-2)"
        );
        assert_eq!(
            trend(&[401.0, 402.0, 401.0, 402.0]),
            "oscilla tra 401 e 402"
        );
        assert_eq!(trend(&[1.0, 3.0, 2.0, 3.0, 1.0]), "oscilla tra 1 e 2 e 3");
        assert!(
            trend(&[1.0, 5.0, 2.0, 9.0, 3.0]).starts_with("irregolare: 5 valori diversi tra 1 e 9")
        );
    }

    /// Format 5: the engine keeps only its own words from the user agent.
    #[test]
    fn the_pages_engine_is_kept_without_the_rest() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        set_enabled(true);
        page_engine("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Safari/537.36 Edg/142.0.3595.53");
        assert_eq!(
            engine().as_deref(),
            Some("AppleWebKit/537.36 Chrome/142.0.0.0 Edg/142.0.3595.53")
        );
        page_engine("nonsense");
        assert_eq!(engine().as_deref(), Some("sconosciuto"));
        set_enabled(false);
        assert_eq!(engine(), None, "off: dropped");
    }

    /// Format 5: the menus' block sums up each run (one menu, requests
    /// less than 100 ms apart) and lists every request and placement.
    #[test]
    fn the_report_has_the_menus_sizes() {
        let ask = |id: &str, why: &str, h: f64| {
            MenuEvent::Asked(Box::new(MenuAsk {
                id: id.into(),
                why: why.into(),
                asked: [401.0, h, 0.0],
                prev: [Some(401.0), Some(h - 1.0), Some(0.0)],
                nat: vec![[232.0, h - 2.0]],
                boxes: vec![[0.0, 0.0, 234.0, h]],
                scroll: vec![false],
                win: [401.0, h - 1.0, 401.0, h - 1.0],
                dpr: 1.5,
                had: [401.0, (h - 1.0) as f32, 0.0],
                ..Default::default()
            }))
        };
        let mut frames = vec![];
        for (k, h) in [695.0, 696.0, 697.0].into_iter().enumerate() {
            let mut f = frame(0.033 * k as f64, Some(33.0), None, 0, false);
            f.menu = vec![
                ask("menu:View > Render", "resize", h),
                MenuEvent::Placed(MenuPlaced {
                    points: [113.0, 33.0, 401.0, h as f32],
                    phys: [170, 50, 602, (h * 1.5).round() as i64],
                    scale: 1.5,
                }),
            ];
            frames.push(f);
        }
        // another menu right after (sliding along the bar): a run of its own
        let mut e = frame(0.09, Some(24.0), None, 0, false);
        e.menu = vec![ask("menu:Edit", "contenuto", 500.0)];
        frames.push(e);
        // another, later
        let mut g = frame(2.0, Some(500.0), None, 0, false);
        g.menu = vec![ask("menu:File", "contenuto", 300.0)];
        frames.push(g);
        let text = report(&Context::default(), &frames);
        for want in [
            "Formato del rapporto: 6",
            "[Misure dei menu]",
            "Richieste di misura: 5, in 3 sequenze",
            "Sequenza 1: da 0.000 a 0.066 s, 3 richieste; menu menu:View > Render; cause resize 3; larghezza ferma a 401; altezza cresce da 695 a 697 (2 passi di 1)",
            "Sequenza 2: da 0.090 a 0.090 s, 1 richieste; menu menu:Edit",
            "Sequenza 3: da 2.000 a 2.000 s, 1 richieste; menu menu:File",
            "0.033 chiesta | menu:View > Render | causa resize | prima 401x695x0 | ora 401x696",
            "applicata | punti 113.000,33.000 401.000x696.000 | fisici 170,50 602x1044 | scala 1.5 | arrotondamento larghezza +0.333",
        ] {
            assert!(text.contains(want), "the report says {want:?}:\n{text}");
        }
    }

    /// Only the thread that turned diagnostics on makes their frames:
    /// frames begun and ended meanwhile on another thread (tests side by
    /// side, Windows CI 3/12/2026) neither take the frame being made nor
    /// add frames of their own.
    #[test]
    fn frames_of_other_threads_do_not_take_the_one_being_made() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        set_enabled(true);
        frame_begin(0, false, false, None);
        std::thread::spawn(|| {
            frame_begin(1, true, false, None);
            section("snap exclusion", 1.0);
            frame_end(false, false, Default::default());
        })
        .join()
        .unwrap();
        page_samples(&[3.0], &[]);
        menu_event(MenuEvent::Placed(MenuPlaced::default()));
        frame_end(false, false, Default::default());
        let frames = recent(60.0);
        set_enabled(false);
        assert_eq!(frames.len(), 1, "only this thread's frame");
        assert_eq!(frames[0].page_local, vec![3.0]);
        assert_eq!(frames[0].menu.len(), 1);
    }

    #[test]
    fn day_counts_become_calendar_dates() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(20_785), (2026, 11, 28));
        assert_eq!(civil(11_016), (2000, 2, 29));
    }
}
