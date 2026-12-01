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
}

impl State {
    fn new() -> Self {
        Self {
            start: Instant::now(),
            frames: VecDeque::new(),
            current: None,
            last_begin: None,
            recording: None,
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
    name.starts_with("worker:")
}

/// A frame begins: what input it has, and eframe's CPU time of the frame
/// before (which belongs to that frame).
pub fn frame_begin(events: u32, pointer_moved: bool, buttons_down: bool, prev_cpu_s: Option<f32>) {
    with(|s| {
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

/// The frame's UI is done, leaving the app `doing` this.
pub fn frame_end(working: bool, model_changed: bool, doing: Doing) {
    with(|s| {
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
    line("Presentazione: VSync con fino a 2 fotogrammi in coda (configurazione predefinita di egui-wgpu, non cambiata da Volumen; dal codice, non rilevata)".into());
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
    line(String::new());
    line("[Fotogrammi] t_s;intervallo_ms;interfaccia_ms;cpu_ms;eventi;puntatore;tasti;lavoro;modello_cambiato;sezioni;fase;osnap;selezionati;comando".into());
    for f in frames {
        let secs: Vec<String> = f
            .sections
            .iter()
            .map(|(n, ms, k)| format!("{n}={ms:.2}x{k}"))
            .collect();
        line(format!(
            "{:.4};{};{:.2};{};{};{};{};{};{};{};{};{};{};{}",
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
        ));
    }
    o
}

/// The report's format: 3 since 2/12/2026 (a move armed from a button,
/// waiting for a view, is "command waiting", not dragging; a window
/// selection being dragged is dragging); 2 from 1/12/2026 (phases, drag
/// FPS from frames over time, OSNAP, selection and command per frame, the
/// right column measured as a difference); 1 before. What changed is in
/// docs/prestazioni/diagnostica-formati.md.
pub const REPORT_FORMAT: u32 = 3;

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
        };
        f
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
        assert_eq!(rows[0].split(';').count(), 14);
        assert!(
            rows[2].ends_with(";trascinamento;1;640;Move"),
            "{}",
            rows[2]
        );
        // the columns of format 1 stay where they were: old scripts read them
        assert_eq!(rows[2].split(';').nth(4), Some("1"));
    }

    #[test]
    fn day_counts_become_calendar_dates() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(20_785), (2026, 11, 28));
        assert_eq!(civil(11_016), (2000, 2, 29));
    }
}
