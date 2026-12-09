//! Benchmarks of interactive work (docs/prestazioni): the real plan pane
//! (`show_plan`) driven by real pointer events, frame by frame, on the
//! starter house and on drafting lines added to it.
//!
//! Ignored in ordinary test runs. Run them in an optimised build, one at a
//! time, on a machine left alone:
//!
//! ```text
//! cargo test --profile fast -p creabim-app --bin creabim-app bench_ -- --ignored --nocapture --test-threads=1
//! ```
//!
//! `BENCH_OUT=<file.csv>` appends one row per case; `BENCH_SCREEN=3840x2160x1.5`
//! sets the window (physical pixels, scale); `BENCH_QUICK=1` runs fewer
//! frames. Every case first checks that it does what it says (the command
//! running, its stage, how many elements are selected, that they moved),
//! then warms up, then measures three repetitions.
//!
//! The times are CPU only: the GPU, the presentation and the screen are
//! not part of them (see the diagnostics in the app for those).

use super::*;
use creabim_core::{DetailItem, DetailKind, DraftShape, Element, Transaction};
use std::time::Instant;

/// One frame's cost: the UI (layout, the edit, drawings; the right column
/// included) and the tessellation of what it painted, in ms, the right
/// column alone, and the vertices painted.
#[derive(Clone, Copy)]
struct Cost {
    ui: f64,
    tess: f64,
    right: f64,
    /// The web panes' bands (top, left column, status bar, navigation):
    /// their states worked out and compared with what was sent, as the app
    /// does every frame (from 2/12/2026; part of `ui`).
    panels: f64,
    verts: usize,
    /// The frame asked for the next one at once (not later, nor never).
    repaint_now: bool,
}

struct Bench {
    app: CreaBimApp,
    /// What the web panes were last sent (see [`Cost::panels`]).
    sent: crate::webui::Sent,
    ctx: egui::Context,
    t: f64,
    /// Seconds from one frame to the next, as the app's clock sees them
    /// (1/60 unless a test makes the frames slow: DF-1).
    dt: f64,
    rect: Rect,
    ppp: f32,
}

/// The window the benches draw: from `BENCH_SCREEN` ("3840x2160x1.5":
/// physical pixels and scale), else 1600 × 1000 at 100%.
fn screen() -> (f32, f32, f32) {
    std::env::var("BENCH_SCREEN")
        .ok()
        .and_then(|s| {
            let v: Vec<f32> = s.split('x').filter_map(|x| x.parse().ok()).collect();
            (v.len() == 3).then(|| (v[0], v[1], v[2]))
        })
        .unwrap_or((1600.0, 1000.0, 1.0))
}

thread_local! {
    /// A short run, to check a scenario rather than measure it.
    static CHECK_ONLY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// When set, each frame's shapes are kept here (P-7 B-5's tests).
    static KEPT: std::cell::RefCell<Option<Vec<egui::epaint::ClippedShape>>> = const { std::cell::RefCell::new(None) };
    /// Frames run on this thread.
    static FRAMES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn quick() -> bool {
    CHECK_ONLY.with(|c| c.get()) || std::env::var_os("BENCH_QUICK").is_some_and(|v| !v.is_empty())
}

impl Bench {
    /// `model` open, its ground floor plan in the pane (the plan of the
    /// level nearest the ground when none has that name).
    fn new(model: creabim_core::Model) -> Self {
        // measuring, the program as it ships: without the reference
        // index's checks (on in tests; the short checking runs keep them)
        if !CHECK_ONLY.with(|c| c.get()) {
            creabim_core::model::set_verify_index(false);
        }
        // BENCH_CARD=1: the plan drawn as with a graphics card (P-7 B-5),
        // which the tests don't have; its own work on the card not counted
        if std::env::var_os("BENCH_CARD").is_some_and(|v| !v.is_empty()) {
            crate::plangpu::TEST_ON.with(|t| t.set(Some(true)));
        }
        let mut app = test_app();
        app.load_model(model);
        let plan = app
            .doc
            .model()
            .iter()
            .find(|e| e.name == "Ground Floor plan")
            .map(|e| e.id)
            .or_else(|| super::diagui::first_plan(app.doc.model()))
            .expect("a ground floor plan");
        app.active_view = Some(plan);
        crate::units::set(creabim_core::Units::metric());
        let (w, h, ppp) = screen();
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(ppp);
        let mut b = Bench {
            app,
            sent: Default::default(),
            ctx,
            t: 0.0,
            dt: 1.0 / 60.0,
            rect: Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w / ppp, h / ppp)),
            ppp,
        };
        for _ in 0..3 {
            b.frame(vec![]);
        }
        b
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> Cost {
        self.frame_inner(events)
    }

    /// A frame where the modifiers held (Shift, Ctrl…) become `modifiers`
    /// (and stay so until changed again).
    fn frame_with(&mut self, events: Vec<egui::Event>, modifiers: egui::Modifiers) -> Cost {
        let mut all = vec![egui::Event::ModifiersChanged(modifiers)];
        all.extend(events);
        self.frame_inner(all)
    }

    fn frame_inner(&mut self, events: Vec<egui::Event>) -> Cost {
        FRAMES.with(|f| f.set(f.get() + 1));
        self.t += self.dt;
        // a new frame: no snap marker drawn yet, as in the app
        crate::snaps::begin_marks();
        let mut raw = egui::RawInput {
            screen_rect: Some(self.rect),
            events,
            time: Some(self.t),
            max_texture_side: Some(8192),
            ..Default::default()
        };
        raw.viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .native_pixels_per_point = Some(self.ppp);
        let rect = self.rect;
        let app = &mut self.app;
        let sent = &mut self.sent;
        let a = Instant::now();
        let diag = crate::diag::enabled();
        if diag {
            crate::diag::frame_begin(1, true, false, None);
        }
        let revision = app.doc.model().revision();
        let mut right = 0.0;
        let mut panels = 0.0;
        let mut out = self.ctx.run_ui(raw, |ui| {
            if diag {
                crate::app::diagui::frame_clicks(ui.ctx());
            }
            // the web panes' bands, as the app works them out every frame
            let w = Instant::now();
            let states = app.pane_states(ui.ctx());
            for (pane, state) in [
                crate::webui::Pane::Top,
                crate::webui::Pane::Left,
                crate::webui::Pane::Status,
                crate::webui::Pane::Nav,
            ]
            .into_iter()
            .zip(&states)
            {
                std::hint::black_box(sent.update(pane, state));
            }
            panels = w.elapsed().as_secs_f64() * 1000.0;
            // the right column as the app draws it beside the views: tabs,
            // the selection's header with its actions, the tab's content
            let r = Instant::now();
            egui::Panel::right("properties").show(ui, |ui| {
                let _ = app.prop_tabs();
                app.properties_header(ui);
                app.properties(ui);
            });
            right = r.elapsed().as_secs_f64() * 1000.0;
            app.show_plan(ui, rect, Color32::WHITE)
        });
        let ui = a.elapsed().as_secs_f64() * 1000.0;
        if diag {
            crate::diag::frame_end(
                true,
                app.doc.model().revision() != revision,
                app.diag_doing(),
            );
        }
        KEPT.with(|k| {
            if let Some(k) = k.borrow_mut().as_mut() {
                *k = out.shapes.clone();
            }
        });
        let b = Instant::now();
        let prims = self
            .ctx
            .tessellate(std::mem::take(&mut out.shapes), out.pixels_per_point);
        let tess = b.elapsed().as_secs_f64() * 1000.0;
        let verts = prims
            .iter()
            .map(|p| match &p.primitive {
                egui::epaint::Primitive::Mesh(m) => m.vertices.len(),
                _ => 0,
            })
            .sum();
        out.textures_delta.clear();
        let repaint_now = out
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .is_some_and(|v| v.repaint_delay.is_zero());
        Cost {
            ui,
            tess,
            right,
            panels,
            verts,
            repaint_now,
        }
    }

    fn hover(&mut self, p: egui::Pos2) -> Cost {
        self.frame(vec![egui::Event::PointerMoved(p)])
    }

    fn button(&mut self, p: egui::Pos2, b: egui::PointerButton, pressed: bool) -> Cost {
        self.frame(vec![egui::Event::PointerButton {
            pos: p,
            button: b,
            pressed,
            modifiers: Default::default(),
        }])
    }

    fn click(&mut self, p: egui::Pos2) {
        self.hover(p);
        self.button(p, egui::PointerButton::Primary, true);
        self.button(p, egui::PointerButton::Primary, false);
        self.frame(vec![]);
    }

    fn select(&mut self, ids: &[ElementId]) {
        self.app.selection.clear();
        self.app.selection.extend(ids.iter().copied(), false);
        assert_eq!(
            self.app.selection.len(),
            ids.len(),
            "the selection has the size asked for"
        );
    }

    fn on_screen(&self, p: DVec2) -> egui::Pos2 {
        let view = self.app.active_view.unwrap();
        let (center, scale) = self.app.plan.cameras[&view];
        crate::planview::Xf {
            rect: self.rect,
            center,
            scale,
            rot: 0.0,
        }
        .to_screen(p)
    }

    /// Where a point of the screen is in the model (the plan in front).
    fn in_model(&self, p: egui::Pos2) -> DVec2 {
        let view = self.app.active_view.unwrap();
        let (center, scale) = self.app.plan.cameras[&view];
        crate::planview::Xf {
            rect: self.rect,
            center,
            scale,
            rot: 0.0,
        }
        .to_world(p)
    }

    fn elements(&self) -> usize {
        self.app.doc.model().iter().count()
    }
}

/// Points along a short wiggly path to the right of `from`.
fn path(from: egui::Pos2, n: usize) -> Vec<egui::Pos2> {
    (1..=n)
        .map(|i| from + egui::vec2(i as f32 * 3.0, (i % 7) as f32))
        .collect()
}

/// `n` short drafting lines in `app`'s ground floor plan, in a block; their
/// ids, oldest first.
fn add_lines(app: &mut CreaBimApp, n: usize) -> Vec<ElementId> {
    let v = app.active_view.unwrap();
    let mut tx = Transaction::new("bench lines");
    let mut ids = vec![];
    for i in 0..n {
        let x = (i % 100) as f64 * 0.15;
        let y = (i / 100) as f64 * 0.15 - 3.0;
        let e = Element::new(
            "Bench line",
            ElementKind::Detail(DetailItem::new(
                v,
                DetailKind::draft(DraftShape::Line),
                vec![DVec2::new(x, y), DVec2::new(x + 0.1, y + 0.05)],
            )),
        );
        ids.push(e.id);
        tx = tx.insert(e);
    }
    app.doc.commit(tx).unwrap();
    ids
}

fn first_point(app: &CreaBimApp, id: ElementId) -> DVec2 {
    match &app.doc.model().get(id).unwrap().kind {
        ElementKind::Detail(d) => d.points[0],
        ElementKind::Wall(w) => w.start,
        _ => DVec2::ZERO,
    }
}

/// What a case measured, printed and (with `BENCH_OUT`) kept as a row.
struct Report<'a> {
    scenario: &'a str,
    elements: usize,
    selected: usize,
    snaps: bool,
    /// The measured frames as the diagnostics recorded them, for the
    /// sections' times (none: those columns are 0).
    frames: &'a [crate::diag::Frame],
}

fn quantile(v: &[f64], q: f64) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    s[((s.len() - 1) as f64 * q).round() as usize]
}

fn report(r: Report, reps: &[Vec<Cost>]) {
    let all: Vec<Cost> = reps.iter().flatten().copied().collect();
    let total: Vec<f64> = all.iter().map(|c| c.ui + c.tess).collect();
    let rep_medians: Vec<String> = reps
        .iter()
        .map(|r| {
            format!(
                "{:.2}",
                quantile(&r.iter().map(|c| c.ui + c.tess).collect::<Vec<_>>(), 0.5)
            )
        })
        .collect();
    let tess = all.iter().map(|c| c.tess).sum::<f64>() / all.len() as f64;
    let verts = all.iter().map(|c| c.verts).max().unwrap_or(0);
    let right = quantile(&all.iter().map(|c| c.right).collect::<Vec<_>>(), 0.5);
    let panels = quantile(&all.iter().map(|c| c.panels).collect::<Vec<_>>(), 0.5);
    // the sections' medians, when the diagnostics recorded the frames
    let sections = crate::diag::summarize(r.frames).sections;
    let sec = |name: &str| {
        sections
            .iter()
            .find(|x| x.0 == name)
            .and_then(|x| x.3)
            .map_or(0.0, |s| s.p50)
    };
    let parts = [
        ("esclusione snap", sec("snap exclusion")),
        ("ricerca snap", sec("plan snaps: guided")),
        ("pianta ricostruita", sec("drawing_live: build here")),
        ("modifica", sec("edit: model update")),
        ("vista 2D", sec("planview::show")),
        ("colonna destra", right),
        ("pannelli web", panels),
    ];
    let (w, h, ppp) = screen();
    println!(
        "BENCH {:<44} elementi={:6} selezionati={:5} snap={:2} | ms per fotogramma: mediana {:8.2} p95 {:8.2} p99 {:8.2} max {:8.2} | ripetizioni {} | tessellazione {:5.2} | vertici {} | {}",
        r.scenario,
        r.elements,
        r.selected,
        if r.snaps { "si" } else { "no" },
        quantile(&total, 0.5),
        quantile(&total, 0.95),
        quantile(&total, 0.99),
        quantile(&total, 1.0),
        rep_medians.join("/"),
        tess,
        verts,
        parts
            .iter()
            .map(|(k, v)| format!("{k} {v:.2}"))
            .collect::<Vec<_>>()
            .join(" · ")
    );
    if let Ok(path) = std::env::var("BENCH_OUT") {
        use std::io::Write;
        let new = !std::path::Path::new(&path).exists();
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .unwrap();
        if new {
            writeln!(f, "commit,scenario,elements,selected,snaps,screen,frames,p50_ms,p95_ms,p99_ms,max_ms,tess_ms,vertices,snap_exclusion_ms,snap_search_ms,plan_rebuild_ms,edit_ms,plan_view_ms,right_column_ms,web_panels_ms").unwrap();
        }
        writeln!(
            f,
            "{},{},{},{},{},{}x{}@{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{},{}",
            env!("CREABIM_COMMIT"),
            r.scenario,
            r.elements,
            r.selected,
            r.snaps,
            w,
            h,
            ppp,
            all.len(),
            quantile(&total, 0.5),
            quantile(&total, 0.95),
            quantile(&total, 0.99),
            quantile(&total, 1.0),
            tess,
            verts,
            parts
                .iter()
                .map(|(_, v)| format!("{v:.3}"))
                .collect::<Vec<_>>()
                .join(",")
        )
        .unwrap();
    }
}

/// Warm up, then three repetitions of `frames` frames of `step` (given the
/// frame's index); fewer frames for slow cases, so each case stays under
/// about 20 s.
fn measure(
    b: &mut Bench,
    frames: usize,
    mut step: impl FnMut(&mut Bench, usize) -> Cost,
) -> Vec<Vec<Cost>> {
    let check = CHECK_ONLY.with(|c| c.get());
    let warm: Vec<Cost> = (0..if check { 1 } else { 3 }).map(|i| step(b, i)).collect();
    let per = warm
        .iter()
        .map(|c| c.ui + c.tess)
        .fold(0.0, f64::max)
        .max(0.1);
    let budget = (20_000.0 / 3.0 / per) as usize;
    let n = frames
        .min(budget)
        .max(3)
        .min(if CHECK_ONLY.with(|c| c.get()) {
            2
        } else if quick() {
            10
        } else {
            usize::MAX
        });
    let mut k = 3;
    (0..if check { 1 } else { 3 })
        .map(|_| {
            (0..n)
                .map(|_| {
                    k += 1;
                    step(b, k)
                })
                .collect()
        })
        .collect()
}

/// Move with the Move tool: `ids` selected, a base point, then the pointer
/// following a path; see [`bench_edit`].
fn bench_move(name: &str, b: Bench, ids: &[ElementId], snaps: bool) {
    bench_edit(name, b, ids, snaps, Edit::Move);
}

/// The edit a bench measures.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Edit {
    Move,
    Rotate,
    /// Mirror across a line from the base point: a mirrored copy follows
    /// the pointer (the original stays).
    Mirror,
    /// Offset: a copy follows the pointer, at its distance (the original
    /// stays).
    Offset,
}

thread_local! {
    /// The benches add to each frame what a 3D view beside the plan costs
    /// the snaps (P-7 B-0: the bench cannot draw the 3D view; its snaps
    /// are gathered as the app gathers them for it, and timed).
    static WITH_3D: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// A frame of `b` as [`Bench::hover`], with, when [`WITH_3D`] is set, the
/// 3D view's snaps gathered as the app does for a 3D view beside the
/// plan, their time added to the frame's. The scene shown is brought up
/// to date first, as the app's worker does, and not timed (P-7 B-S: the
/// snaps follow the scene shown; before, the bench kept the first one);
/// what is left out is what the app leaves out during a command.
fn hover_with_3d(b: &mut Bench, p: egui::Pos2) -> Cost {
    let mut c = b.hover(p);
    if WITH_3D.with(|w| w.get()) {
        b.app.scene = (*creabim_geom::shared_scene(b.app.doc.model())).clone();
        b.app.geometry_gen += 1;
        let exclude = b
            .app
            .plan
            .modal
            .as_ref()
            .and_then(|m| m.snap_exclude(&b.app.doc))
            .unwrap_or_else(|| {
                b.app
                    .selection
                    .active
                    .map(|id| crate::planview::joined_with(&b.app.doc, id))
                    .unwrap_or_default()
            });
        let t = Instant::now();
        b.app.refresh_snaps_3d(&exclude);
        c.ui += t.elapsed().as_secs_f64() * 1000.0;
    }
    c
}

/// Every element of `m` finds what it refers to.
#[track_caller]
fn assert_whole(m: &creabim_core::Model, when: &str) {
    for e in m.iter() {
        for r in e.references() {
            assert!(
                m.get(r).is_some(),
                "{when}: {} refers to an element that is not there",
                e.name
            );
        }
    }
}

/// The two models hold the same elements in the same order.
#[track_caller]
fn assert_same(now: &creabim_core::Model, want: &creabim_core::Model, when: &str) {
    if now == want {
        return;
    }
    let differ: Vec<String> = want
        .iter()
        .filter(|e| now.get(e.id) != Some(*e))
        .map(|e| e.name.clone())
        .chain(
            now.iter()
                .filter(|e| want.get(e.id).is_none())
                .map(|e| format!("added {}", e.name)),
        )
        .take(8)
        .collect();
    panic!("{when}: the project differs: {differ:?}");
}

fn key(k: egui::Key) -> egui::Event {
    egui::Event::Key {
        key: k,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    }
}

/// `edit` of the elements `ids`, measured while they follow the pointer,
/// and checked, not only timed:
/// - the command runs, in its following stage, on the selection asked
///   for, and the diagnostics see it so (phase, OSNAP, selection);
/// - while following, every selected element that does not hang on
///   another selected one (a door on its wall) has changed, the hosted
///   ones keep their host, and every reference still finds its element;
/// - Esc gives back the project exactly, adding no undo step;
/// - done again and placed with a click: one undo step; Undo gives back
///   the project exactly, Redo the placed one.
fn bench_edit(name: &str, b: Bench, ids: &[ElementId], snaps: bool, edit: Edit) {
    bench_edit_following(name, b, ids, snaps, edit, &[]);
}

/// As [`bench_edit`], and the elements `followers`, not selected, change
/// while the selection follows the pointer (walls joined to a moved wall
/// stretch to stay joined).
fn bench_edit_following(
    name: &str,
    mut b: Bench,
    ids: &[ElementId],
    snaps: bool,
    edit: Edit,
    followers: &[ElementId],
) {
    // measuring, the diagnostics record each frame for the sections'
    // times (one bench at a time); checking only, they stay off and the
    // checks run side by side
    let record = !CHECK_ONLY.with(|c| c.get());
    let _one = record.then(|| crate::diag::ONE.lock().unwrap_or_else(|e| e.into_inner()));
    if record {
        crate::diag::set_enabled(false);
    }
    b.app.plan.snap.on = snaps;
    let before = b.app.doc.model().clone();
    let steps = b.app.doc.undo_steps().len();
    let ctx = b.ctx.clone();
    let base = egui::Pos2::new(600.0, 500.0);
    let start = |b: &mut Bench| {
        b.select(ids);
        let ctx = b.ctx.clone();
        match edit {
            Edit::Move => {
                b.app
                    .run_command(&ctx, crate::commands::Command::Move, None);
                b.click(base);
            }
            Edit::Rotate => {
                b.app
                    .run_command(&ctx, crate::commands::Command::Rotate, None);
                // the centre, then a reference direction
                b.click(base);
                b.click(base + egui::vec2(100.0, 0.0));
            }
            Edit::Mirror => {
                b.app
                    .run_command(&ctx, crate::commands::Command::Mirror, None);
                // the line's first point; its second follows the pointer
                b.hover(base + egui::vec2(-60.0, -50.0));
                b.click(base);
            }
            Edit::Offset => {
                // it starts as the pointer comes into the plan
                b.app
                    .run_command(&ctx, crate::commands::Command::Offset, None);
                b.hover(base + egui::vec2(-60.0, -50.0));
            }
        }
        b.hover(base + egui::vec2(12.0, 7.0));
    };
    start(&mut b);
    let doing = b.app.diag_doing();
    assert!(
        doing.following && doing.active,
        "{name}: the diagnostics see the drag"
    );
    assert_eq!(
        (doing.selected, doing.osnap),
        (ids.len(), snaps),
        "{name}: the diagnostics see the selection and OSNAP"
    );
    let pts = path(base + egui::vec2(0.0, 20.0), 300);
    if record {
        crate::diag::set_enabled(true);
    }
    if WITH_3D.with(|w| w.get()) {
        b.app.scene = (*creabim_geom::shared_scene(b.app.doc.model())).clone();
    }
    let reps = measure(&mut b, 40, |b, i| {
        let c = hover_with_3d(b, pts[i % pts.len()]);
        assert!(
            b.app.diag_doing().following,
            "{name}: still following the pointer"
        );
        c
    });
    let m = b.app.plan.modal.as_ref().expect("the edit is running");
    let mode = match edit {
        Edit::Move => crate::modal::Mode::Move,
        Edit::Rotate => crate::modal::Mode::Rotate,
        Edit::Mirror => crate::modal::Mode::Mirror,
        Edit::Offset => crate::modal::Mode::Offset,
    };
    assert_eq!(m.mode, mode, "{name}: {mode:?}");
    assert!(m.freezes_snaps(), "{name}: in its following stage");
    assert_eq!(
        b.app.selection.len(),
        ids.len(),
        "{name}: the selection kept its size"
    );
    let during = b.app.doc.model().clone();
    let phases: Vec<crate::diag::Phase> = if record {
        crate::diag::recent(1e9)
            .iter()
            .map(crate::diag::Frame::phase)
            .collect()
    } else {
        vec![]
    };
    // (the first frame recorded has no frame before it to tell that the
    // drag was already going on: it reads as the drag's start)
    assert!(
        phases
            .iter()
            .skip(1)
            .all(|p| *p == crate::diag::Phase::Dragging),
        "{name}: every measured frame is a drag frame: {phases:?}"
    );
    // Mirror and Offset leave the original and show a copy
    let copies = matches!(edit, Edit::Mirror | Edit::Offset);
    if copies {
        assert!(
            during.iter().count() > before.iter().count(),
            "{name}: a copy follows the pointer"
        );
    }
    for id in ids {
        let (Some(was), Some(now)) = (before.get(*id), during.get(*id)) else {
            panic!("{name}: a selected element went missing");
        };
        let hosted = was.references().iter().any(|r| ids.contains(r));
        if copies {
            assert_eq!(was, now, "{name}: {} stays where it was", was.name);
        } else if hosted {
            assert_eq!(
                was.references(),
                now.references(),
                "{name}: {} keeps its host",
                was.name
            );
        } else {
            assert_ne!(was, now, "{name}: {} moved", was.name);
        }
    }
    for id in followers {
        assert_ne!(
            before.get(*id),
            during.get(*id),
            "{name}: a joined element follows"
        );
    }
    assert_whole(&during, name);
    // Esc steps back (from following to the base point, then out of the
    // command): back to exactly what was there, no undo step
    for _ in 0..4 {
        if b.app.plan.modal.is_none() {
            break;
        }
        b.frame(vec![key(egui::Key::Escape)]);
        b.frame(vec![]);
    }
    assert!(b.app.plan.modal.is_none(), "{name}: Esc ends the edit");
    assert_same(b.app.doc.model(), &before, &format!("{name}, after Esc"));
    assert_eq!(
        b.app.doc.undo_steps().len(),
        steps,
        "{name}: Esc adds no step"
    );
    // placed: one step; Undo and Redo exact
    let report_frames = if record {
        crate::diag::recent(1e9)
    } else {
        vec![]
    };
    if record {
        crate::diag::set_enabled(false);
    }
    start(&mut b);
    b.hover(base + egui::vec2(40.0, 25.0));
    b.click(base + egui::vec2(40.0, 25.0));
    assert!(b.app.plan.modal.is_none(), "{name}: the click places it");
    let placed = b.app.doc.model().clone();
    assert!(placed != before, "{name}: placed somewhere else");
    assert_whole(&placed, name);
    assert_eq!(
        b.app.doc.undo_steps().len(),
        steps + 1,
        "{name}: one undo step"
    );
    b.app
        .run_command(&ctx, crate::commands::Command::Undo, None);
    assert_same(b.app.doc.model(), &before, &format!("{name}, after Undo"));
    b.app
        .run_command(&ctx, crate::commands::Command::Redo, None);
    assert_same(b.app.doc.model(), &placed, &format!("{name}, after Redo"));
    report(
        Report {
            scenario: name,
            elements: b.elements(),
            selected: ids.len(),
            snaps,
            frames: &report_frames,
        },
        &reps,
    );
}

/// Move: 1 to 10,000 lines selected, in a project that holds just them
/// (selection = project) and in one with 10,000 lines (the rest of the
/// project counts); snaps off and on.
#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_move_2d_lines() {
    for snaps in [false, true] {
        for k in [1usize, 10, 100, 160, 640, 1000, 5000, 10000] {
            let mut b = Bench::new(creabim_core::sample::sample_house());
            let ids = add_lines(&mut b.app, k);
            bench_move(
                &format!("Sposta {k} linee, progetto piccolo"),
                b,
                &ids,
                snaps,
            );
            let mut b = Bench::new(creabim_core::starter::starter_house());
            let ids = add_lines(&mut b.app, 10000);
            bench_move(&format!("Sposta {k} linee su 10.000"), b, &ids[..k], snaps);
        }
        // as the user's recordings: an empty project of only the lines,
        // all of them moved
        for k in [160usize, 640] {
            let mut b = Bench::new(empty_project());
            let ids = add_lines(&mut b.app, k);
            bench_move(&format!("Sposta {k} linee, progetto vuoto"), b, &ids, snaps);
        }
        // polylines of six points
        for k in [1usize, 100, 1000] {
            let mut b = Bench::new(creabim_core::starter::starter_house());
            let ids = add_polylines(&mut b.app, 1000);
            bench_move(
                &format!("Sposta {k} polilinee su 1.000"),
                b,
                &ids[..k],
                snaps,
            );
        }
    }
}

/// An empty project as File › New project makes it: two levels.
fn empty_project() -> creabim_core::Model {
    let mut d = creabim_core::Document::new();
    let mut tx = Transaction::new("New project");
    for (name, z) in [("Level 0", 0.0), ("Level 1", 3.0)] {
        tx = tx.insert(Element::new(
            name,
            ElementKind::Level(creabim_core::Level {
                elevation: z,
                height: 3.0,
            }),
        ));
    }
    d.commit(tx).unwrap();
    d.model().clone()
}

/// `n` open polylines of six points in `app`'s plan; their ids.
fn add_polylines(app: &mut CreaBimApp, n: usize) -> Vec<ElementId> {
    let v = app.active_view.unwrap();
    let mut tx = Transaction::new("bench polylines");
    let mut ids = vec![];
    for i in 0..n {
        let o = DVec2::new((i % 40) as f64 * 0.4, (i / 40) as f64 * 0.4 - 6.0);
        let pts = (0..6)
            .map(|k| o + DVec2::new(k as f64 * 0.06, if k % 2 == 0 { 0.0 } else { 0.1 }))
            .collect();
        let e = Element::new(
            "Bench polyline",
            ElementKind::Detail(DetailItem::new(v, DetailKind::draft(DraftShape::Line), pts)),
        );
        ids.push(e.id);
        tx = tx.insert(e);
    }
    app.doc.commit(tx).unwrap();
    ids
}

/// An empty project with `n` × `n` rooms of simple walls (one material,
/// no layers, no doors), 4 m apart, on its first level.
fn simple_walls(n: usize) -> creabim_core::Model {
    let mut model = empty_project();
    let level = model.iter().find(|e| e.name == "Level 0").unwrap().id;
    let mut tx = Transaction::new("bench walls");
    let side = 4.0 * n as f64;
    for k in 0..=n {
        let c = 4.0 * k as f64;
        for (a, b) in [
            (DVec2::new(c, 0.0), DVec2::new(c, side)),
            (DVec2::new(0.0, c), DVec2::new(side, c)),
        ] {
            tx = tx.insert(Element::new(
                "Bench wall",
                ElementKind::Wall(creabim_core::Wall::new(level, a, b, 0.2, 3.0)),
            ));
        }
    }
    tx.apply(&mut model).unwrap();
    model
}

/// The starter house with `copies` more copies of its ground floor beside
/// it (walls with their layers, doors and windows, slabs, columns, beams,
/// stairs, railings, footings, objects, and the joins and cuts between
/// them), 30 m apart: a large project of real BIM elements.
fn big_bim(copies: usize) -> creabim_core::Model {
    let mut b = Bench::new(creabim_core::starter::starter_house());
    b.app.select_test_bim(super::diagui::BimSet::Mixed);
    let model = b.app.doc.model().clone();
    let picked = b.app.selection.all();
    let mut ids = creabim_core::transform::copy_set(&model, &picked);
    // the joins between copied walls go with them
    for e in model.iter() {
        if let ElementKind::Join(j) = &e.kind {
            if ids.contains(&j.a) && ids.contains(&j.b) && !ids.contains(&e.id) {
                ids.push(e.id);
            }
        }
    }
    let originals: Vec<Element> = ids
        .iter()
        .filter_map(|id| model.get(*id).cloned())
        .collect();
    let mut model = model;
    for k in 1..=copies {
        let (copied, dropped) = creabim_core::transform::fresh_copies(&model, &originals);
        assert_eq!(dropped, 0, "every copy keeps its references");
        let d = glam::DVec3::new(30.0 * (k % 5) as f64, 30.0 * (k / 5) as f64, 0.0);
        let xf = creabim_core::transform::Xform::Move(d);
        let mut left: Vec<Element> = copied
            .into_iter()
            .map(|e| match e.kind {
                // openings and joins sit on their walls: they go with them
                ElementKind::Opening(_) | ElementKind::Join(_) | ElementKind::Cut(_) => e,
                _ => creabim_core::transform::transformed(&model, &e, &xf).unwrap_or(e),
            })
            .collect();
        // each copy after what it refers to
        let mut tx = Transaction::new("bench copies");
        let mut there: std::collections::HashSet<ElementId> = model.iter().map(|e| e.id).collect();
        while !left.is_empty() {
            let (ready, wait): (Vec<Element>, Vec<Element>) = left
                .into_iter()
                .partition(|e| e.references().iter().all(|r| there.contains(r)));
            assert!(
                !ready.is_empty(),
                "the copies refer to each other in a ring"
            );
            for e in ready {
                there.insert(e.id);
                tx = tx.insert(e);
            }
            left = wait;
        }
        tx.apply(&mut model).unwrap();
    }
    model
}

/// Move of BIM elements: one wall, the ground floor's walls.
#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_move_bim() {
    for snaps in [false, true] {
        let b = Bench::new(creabim_core::starter::starter_house());
        let one: Vec<ElementId> = b
            .app
            .doc
            .model()
            .iter()
            .filter(|e| e.name == "GF South")
            .map(|e| e.id)
            .collect();
        bench_move("Sposta 1 muro", b, &one, snaps);
        let b = Bench::new(creabim_core::starter::starter_house());
        let walls: Vec<ElementId> = b
            .app
            .doc
            .model()
            .iter()
            .filter(|e| e.name.starts_with("GF ") && matches!(e.kind, ElementKind::Wall(_)))
            .map(|e| e.id)
            .collect();
        assert!(walls.len() > 5);
        bench_move("Sposta i muri del piano terra", b, &walls, snaps);
    }
}

/// A BIM test set of `b`'s plan in front (see the diagnostics panel).
fn bim(b: &mut Bench, set: super::diagui::BimSet) -> Vec<ElementId> {
    let n = b.app.select_test_bim(set);
    assert!(n > 0, "{set:?}: something to select");
    b.app.selection.all()
}

/// A wall of `b`'s plan in front that other walls follow when it moves
/// (their ends meet it), and one of those walls.
fn joined_wall(b: &mut Bench) -> (ElementId, ElementId) {
    let walls = bim(b, super::diagui::BimSet::Walls);
    let model = b.app.doc.model();
    let shift = creabim_core::transform::Xform::Move(glam::DVec3::new(0.3, 0.2, 0.0));
    walls
        .iter()
        .find_map(|w| {
            let moved = creabim_core::transform::transformed(model, model.get(*w)?, &shift)?;
            let follows = creabim_core::joins::follow(model, &mut [moved]);
            follows
                .iter()
                .find(|(e, _)| matches!(e.kind, ElementKind::Wall(_)))
                .map(|(e, _)| (*w, e.id))
        })
        .expect("a wall with joined walls")
}

/// The scenarios of BIM work, each checked as [`bench_edit`] says:
/// simple walls, layered walls, walls with their doors and windows, a
/// joined wall (its neighbour follows), slabs and roofs, a mixed group, a
/// large project with few and with many elements moved, a rotation.
fn bim_scenarios(snaps: bool, large: usize, pick: impl Fn(usize) -> bool) {
    use super::diagui::BimSet;
    if pick(0) {
        let mut b = Bench::new(simple_walls(6));
        let all = bim(&mut b, BimSet::Walls);
        bench_move("Muri semplici: 1 muro", b, &all[..1], snaps);
    }
    if pick(1) {
        let mut b = Bench::new(simple_walls(6));
        let all = bim(&mut b, BimSet::Walls);
        bench_move("Muri semplici: tutti", b, &all, snaps);
    }
    if pick(2) {
        let mut b = Bench::new(creabim_core::sample::layered_house());
        let walls = bim(&mut b, BimSet::Walls);
        bench_move("Muri multistrato: 1 muro", b, &walls[..1], snaps);
    }
    if pick(3) {
        let mut b = Bench::new(creabim_core::sample::layered_house());
        let walls = bim(&mut b, BimSet::Walls);
        bench_move("Muri multistrato: tutti", b, &walls, snaps);
    }
    if pick(4) {
        let mut b = Bench::new(creabim_core::starter::starter_house());
        let set = bim(&mut b, BimSet::WallsOpenings);
        bench_move("Muri con porte e finestre", b, &set, snaps);
    }
    if pick(5) {
        let mut b = Bench::new(creabim_core::starter::starter_house());
        let (wall, other) = joined_wall(&mut b);
        bench_edit_following(
            "Muro con giunzione (il vicino segue)",
            b,
            &[wall],
            snaps,
            Edit::Move,
            &[other],
        );
    }
    if pick(6) {
        let b = Bench::new(creabim_core::starter::starter_house());
        let set: Vec<ElementId> = b
            .app
            .doc
            .model()
            .iter()
            .filter(|e| matches!(e.kind, ElementKind::Slab(_) | ElementKind::Roof(_)))
            .map(|e| e.id)
            .collect();
        assert!(set.len() > 1);
        bench_move("Solai e coperture", b, &set, snaps);
    }
    if pick(7) {
        let mut b = Bench::new(creabim_core::starter::starter_house());
        let set = bim(&mut b, BimSet::Mixed);
        bench_move("Gruppo misto BIM", b, &set, snaps);
    }
    if pick(8) {
        let mut b = Bench::new(creabim_core::starter::starter_house());
        let set = bim(&mut b, BimSet::Mixed);
        bench_edit("Ruota il gruppo misto BIM", b, &set, snaps, Edit::Rotate);
    }
    if pick(9) {
        let mut b = Bench::new(big_bim(large));
        let walls = bim(&mut b, BimSet::Walls);
        bench_move(
            &format!("Progetto grande ({large} copie): 1 muro"),
            b,
            &walls[..1],
            snaps,
        );
    }
    if pick(10) {
        let mut b = Bench::new(big_bim(large));
        let set = bim(&mut b, BimSet::Mixed);
        bench_move(
            &format!("Progetto grande ({large} copie): gruppo misto di tutto il piano"),
            b,
            &set,
            snaps,
        );
    }
}

/// BIM work: see [`bim_scenarios`]; snaps off and on.
#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_move_bim_scenarios() {
    for snaps in [false, true] {
        bim_scenarios(snaps, 24, |_| true);
    }
}

/// P-7 B-0 point 6: few elements moved in a large project (1 wall, 1
/// line, in the BIM project of `sizes` copies), with and without a 3D
/// view beside the plan (its snaps; see [`WITH_3D`]); Mirror and Offset
/// of a wall of the house. Snaps as `snaps`.
fn b0_scenarios(snaps: bool, sizes: &[usize], with_3d: &[bool]) {
    for &three in with_3d {
        WITH_3D.with(|w| w.set(three));
        let beside = if three { ", con vista 3D accanto" } else { "" };
        for &copies in sizes {
            let mut b = Bench::new(big_bim(copies));
            let walls = bim(&mut b, super::diagui::BimSet::Walls);
            bench_move(
                &format!("BIM {copies} copie: 1 muro{beside}"),
                b,
                &walls[..1],
                snaps,
            );
            let mut b = Bench::new(big_bim(copies));
            let line = add_lines(&mut b.app, 1);
            bench_move(
                &format!("BIM {copies} copie: 1 linea{beside}"),
                b,
                &line,
                snaps,
            );
        }
        for (name, edit) in [("Specchia", Edit::Mirror), ("Offset", Edit::Offset)] {
            let b = Bench::new(creabim_core::starter::starter_house());
            let w = b
                .app
                .doc
                .model()
                .iter()
                .find(|e| e.name == "GF South")
                .unwrap()
                .id;
            bench_edit(
                &format!("{name} 1 muro (casa){beside}"),
                b,
                &[w],
                snaps,
                edit,
            );
        }
    }
    WITH_3D.with(|w| w.set(false));
}

/// See [`b0_scenarios`]: 8, 16 and 24 copies, snaps off and on, with and
/// without the 3D view's snaps.
#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_p7_b0_scenarios() {
    for snaps in [false, true] {
        b0_scenarios(snaps, &[8, 16, 24], &[false, true]);
    }
}

/// P-7 B-1 before and after, in the same build and conditions: the
/// classic preview (the path before B-1, D5) and the preview of B-1, on
/// 1 wall and 1 line in BIM 8, Mirror and Offset, with and without the 3D
/// view's snaps, OSNAP on; then 1 line among 10,000.
#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_p7_b1_before_after() {
    for classic in [true, false] {
        crate::modal::TEST_CLASSIC_PREVIEW.with(|c| c.set(Some(classic)));
        println!(
            "== anteprima {}",
            if classic {
                "classica (prima di B-1)"
            } else {
                "B-1"
            }
        );
        b0_scenarios(true, &[8], &[false, true]);
        let mut b = Bench::new(creabim_core::starter::starter_house());
        let ids = add_lines(&mut b.app, 10000);
        bench_move("Sposta 1 linea su 10.000", b, &ids[..1], true);
    }
    crate::modal::TEST_CLASSIC_PREVIEW.with(|c| c.set(None));
}

/// P-7 B-S: before and after, in the same conditions (run once on the
/// code before B-S, once after): 1 wall and 1 line in BIM 8, Mirror and
/// Offset, with and without the 3D view's snaps, OSNAP on; then 1 line
/// among 10,000.
#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_p7_bs() {
    b0_scenarios(true, &[8], &[false, true]);
    let mut b = Bench::new(creabim_core::starter::starter_house());
    let ids = add_lines(&mut b.app, 10000);
    bench_move("Sposta 1 linea su 10.000", b, &ids[..1], true);
}

/// P-7 B-S, before and after in the same program, taking turns (the
/// machine's speed changes from one run to the next more than B-S
/// does): the snaps as before (see `snaps::TEST_CLASSIC_SNAPS`) and as
/// now, twice each.
#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_p7_bs_turns() {
    for round in 1..=2 {
        for classic in [true, false] {
            crate::snaps::TEST_CLASSIC_SNAPS.with(|c| c.set(classic));
            println!(
                "== giro {round}, snap {}",
                if classic { "come prima di B-S" } else { "B-S" }
            );
            bench_p7_bs();
        }
    }
    crate::snaps::TEST_CLASSIC_SNAPS.with(|c| c.set(false));
}

/// The difference of B-1 on 1 line among 10,000 (112 ms with the classic
/// preview, 123 ms with B-1's, measured once each), measured again:
/// three rounds, the two previews taking turns, in the same build.
#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_p7_b1_line_among_10000_again() {
    for round in 1..=3 {
        for classic in [true, false] {
            crate::modal::TEST_CLASSIC_PREVIEW.with(|c| c.set(Some(classic)));
            let mut b = Bench::new(creabim_core::starter::starter_house());
            let ids = add_lines(&mut b.app, 10000);
            let what = if classic { "classica" } else { "B-1" };
            bench_move(
                &format!("Sposta 1 linea su 10.000, giro {round}, anteprima {what}"),
                b,
                &ids[..1],
                true,
            );
        }
    }
    crate::modal::TEST_CLASSIC_PREVIEW.with(|c| c.set(None));
}

/// The B-0 benches check what they measure (2 copies, a short run).
#[test]
fn b0_benches_do_what_they_say() {
    CHECK_ONLY.with(|c| c.set(true));
    b0_scenarios(true, &[2], &[false, true]);
}

/// P-7 B-1: what one change of a command's preview costs, as the
/// classic preview made it (a step committed, the one before taken back)
/// and as B-1 makes it (a copy of the project with the change in it):
/// one element moved a little further at each call, 40 calls.
fn preview_cost(name: &str, b: &mut Bench, id: ElementId) {
    for classic in [true, false] {
        crate::modal::TEST_CLASSIC_PREVIEW.with(|c| c.set(Some(classic)));
        let original = b.app.doc.model().get(id).unwrap().clone();
        let mut edit = crate::modal::LiveEdit::new("Move", vec![original.clone()]);
        let mut ms = vec![];
        for i in 0..43 {
            let shift = creabim_core::transform::Xform::Move(glam::DVec3::new(
                0.01 * (i + 1) as f64,
                0.0,
                0.0,
            ));
            let moved =
                creabim_core::transform::transformed(b.app.doc.model(), &original, &shift).unwrap();
            let t = Instant::now();
            edit.update(&mut b.app.doc, vec![moved]).unwrap();
            if i >= 3 {
                ms.push(t.elapsed().as_secs_f64() * 1000.0);
            }
        }
        assert!(edit.cancel(&mut b.app.doc), "{name}: taken back");
        println!(
            "B1COSTO {name} | {} | elementi {} | anteprima per cambiamento: mediana {:.2} ms, p95 {:.2} ms, massimo {:.2} ms",
            if classic { "classica (passo)" } else { "B-1 (copia)" },
            b.elements(),
            quantile(&ms, 0.5),
            quantile(&ms, 0.95),
            ms.iter().copied().fold(0.0, f64::max)
        );
    }
    crate::modal::TEST_CLASSIC_PREVIEW.with(|c| c.set(None));
}

#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_p7_b1_preview_cost() {
    let mut b = Bench::new(creabim_core::starter::starter_house());
    let lines = add_lines(&mut b.app, 10000);
    preview_cost("casa + 10.000 linee, 1 linea", &mut b, lines[0]);
    for copies in [8, 24] {
        let mut b = Bench::new(big_bim(copies));
        let walls = bim(&mut b, super::diagui::BimSet::Walls);
        preview_cost(&format!("BIM {copies} copie, 1 muro"), &mut b, walls[0]);
    }
}

/// The preview cost bench checks what it measures (a short run).
#[test]
fn preview_cost_bench_does_what_it_says() {
    CHECK_ONLY.with(|c| c.set(true));
    let mut b = Bench::new(creabim_core::starter::starter_house());
    let lines = add_lines(&mut b.app, 50);
    let before = b.app.doc.model().clone();
    preview_cost("verifica", &mut b, lines[0]);
    assert!(b.app.doc.model() == &before, "the project as it was");
}

/// Move following the pointer, then the mouse still: what each frame
/// costs with no input, and how many of them changed the model (none
/// should: P-3); then a length typed with the mouse still, which must move
/// the selection exactly that far (the preview follows the keyboard).
fn bench_still(name: &str, mut b: Bench, ids: &[ElementId], snaps: bool) {
    let record = !CHECK_ONLY.with(|c| c.get());
    let _one = record.then(|| crate::diag::ONE.lock().unwrap_or_else(|e| e.into_inner()));
    b.app.plan.snap.on = snaps;
    b.select(ids);
    let ctx = b.ctx.clone();
    b.app
        .run_command(&ctx, crate::commands::Command::Move, None);
    let base = egui::Pos2::new(600.0, 500.0);
    b.click(base);
    let at = base + egui::vec2(40.0, 25.0);
    b.hover(at);
    b.hover(at);
    assert!(
        b.app.diag_doing().following,
        "{name}: the move follows the pointer"
    );
    if record {
        crate::diag::set_enabled(true);
    }
    let mut changed = 0usize;
    let mut frames = 0usize;
    let reps = measure(&mut b, 40, |b, _| {
        let r = b.app.doc.model().revision();
        let c = b.frame(vec![]);
        frames += 1;
        changed += usize::from(b.app.doc.model().revision() != r);
        c
    });
    let report_frames = if record {
        crate::diag::recent(1e9)
    } else {
        vec![]
    };
    if record {
        crate::diag::set_enabled(false);
    }
    println!(
        "BENCH-FERMO {name}: col mouse fermo il modello è cambiato in {changed} fotogrammi su {frames}"
    );
    // a length typed with the mouse still: the selection goes exactly that
    // far, along the pointer's direction
    let before = b.app.doc.model().clone();
    b.frame(vec![egui::Event::Text("2m".into())]);
    let m = b.app.plan.modal.as_ref().expect("the move goes on");
    assert!(
        (m.delta().length() - 2.0).abs() < 1e-9,
        "{name}: typed 2 m, moved {}",
        m.delta().length()
    );
    assert!(
        b.app.doc.model() != &before,
        "{name}: the typed length moves the preview"
    );
    for _ in 0..4 {
        if b.app.plan.modal.is_none() {
            break;
        }
        b.frame(vec![key(egui::Key::Escape)]);
        b.frame(vec![]);
    }
    report(
        Report {
            scenario: &format!("{name}, mouse fermo"),
            elements: b.elements(),
            selected: ids.len(),
            snaps,
            frames: &report_frames,
        },
        &reps,
    );
}

/// Move with the mouse still and a length typed: lines in an empty
/// project, walls with their doors and windows, the starter house with
/// 10,000 more lines (all of them and the walls selected).
fn still_scenarios(snaps: bool) {
    use super::diagui::BimSet;
    let mut b = Bench::new(empty_project());
    let ids = add_lines(&mut b.app, 640);
    bench_still("Sposta 640 linee, progetto vuoto", b, &ids, snaps);
    let mut b = Bench::new(creabim_core::starter::starter_house());
    let set = bim(&mut b, BimSet::WallsOpenings);
    bench_still("Muri con porte e finestre", b, &set, snaps);
    let mut b = Bench::new(creabim_core::starter::starter_house());
    let mut ids = add_lines(&mut b.app, 10000);
    ids.extend(bim(&mut b, BimSet::WallsOpenings));
    bench_still(
        "Casa + 10.000 linee, linee e muri selezionati",
        b,
        &ids,
        snaps,
    );
}

#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_move_still_and_typed() {
    for snaps in [false, true] {
        still_scenarios(snaps);
    }
}

/// Rotate and Scale with their tools, and copies (Move with copies left
/// behind) of one wall.
#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_copy_rotate_scale() {
    for (name, cmd, mode) in [
        (
            "Ruota 1 muro",
            crate::commands::Command::Rotate,
            crate::modal::Mode::Rotate,
        ),
        (
            "Scala 1 muro",
            crate::commands::Command::Scale,
            crate::modal::Mode::Scale,
        ),
    ] {
        let mut b = Bench::new(creabim_core::starter::starter_house());
        let w = b
            .app
            .doc
            .model()
            .iter()
            .find(|e| e.name == "GF South")
            .unwrap()
            .id;
        b.select(&[w]);
        let ctx = b.ctx.clone();
        b.app.run_command(&ctx, cmd, None);
        let base = egui::Pos2::new(600.0, 500.0);
        if mode == crate::modal::Mode::Rotate {
            // the centre, then a reference direction
            b.click(base);
            b.click(base + egui::vec2(100.0, 0.0));
        } else {
            // Scale starts as the pointer comes into the view
            b.hover(base);
            b.hover(base + egui::vec2(5.0, 0.0));
        }
        let pts = path(base + egui::vec2(100.0, 20.0), 300);
        let reps = measure(&mut b, 40, |b, i| b.hover(pts[i % pts.len()]));
        let m = b
            .app
            .plan
            .modal
            .as_ref()
            .unwrap_or_else(|| panic!("{name} is running"));
        assert_eq!(m.mode, mode, "{name}");
        report(
            Report {
                scenario: name,
                elements: b.elements(),
                selected: 1,
                snaps: true,
                frames: &[],
            },
            &reps,
        );
    }
    // copies: Duplicate's copy follows the pointer
    let mut b = Bench::new(creabim_core::starter::starter_house());
    let w = b
        .app
        .doc
        .model()
        .iter()
        .find(|e| e.name == "GF South")
        .unwrap()
        .id;
    b.select(&[w]);
    let n = b.elements();
    let ctx = b.ctx.clone();
    b.app
        .run_command(&ctx, crate::commands::Command::Duplicate, None);
    let pts = path(egui::Pos2::new(600.0, 500.0), 300);
    let reps = measure(&mut b, 40, |b, i| b.hover(pts[i % pts.len()]));
    let m = b
        .app
        .plan
        .modal
        .as_ref()
        .expect("the copy follows the pointer");
    assert!(m.duplicated, "a duplicate");
    assert!(b.elements() > n, "the copy is there");
    report(
        Report {
            scenario: "Copia (Duplica) 1 muro",
            elements: b.elements(),
            selected: 1,
            snaps: true,
            frames: &[],
        },
        &reps,
    );
}

/// A wall dragged by its middle (a grip drag).
#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_grip_drag() {
    let mut b = Bench::new(creabim_core::starter::starter_house());
    let w = b
        .app
        .doc
        .model()
        .iter()
        .find(|e| e.name == "GF South")
        .unwrap()
        .id;
    b.select(&[w]);
    let mid = match &b.app.doc.model().get(w).unwrap().kind {
        ElementKind::Wall(x) => x.start + (x.end - x.start) * 0.3,
        _ => unreachable!(),
    };
    let at = b.on_screen(mid);
    let before = first_point(&b.app, w);
    b.hover(at);
    b.button(at, egui::PointerButton::Primary, true);
    let reps = measure(&mut b, 40, |b, i| {
        b.hover(at + egui::vec2((i % 150) as f32 * 2.0, 0.0))
    });
    assert!(b.app.plan.grip.is_some(), "the wall is being dragged");
    assert_ne!(first_point(&b.app, w), before, "it moved");
    report(
        Report {
            scenario: "Trascina un muro (maniglia)",
            elements: b.elements(),
            selected: 1,
            snaps: true,
            frames: &[],
        },
        &reps,
    );
}

/// A wall's rubber band after its first click, and a polyline's after
/// three points typed.
#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_draw() {
    let mut b = Bench::new(creabim_core::starter::starter_house());
    let i = crate::planview::Tool::ALL
        .iter()
        .position(|x| *x == crate::planview::Tool::Wall)
        .unwrap();
    let ctx = b.ctx.clone();
    b.app.run_action(&ctx, &format!("tool:{i}"));
    b.click(egui::Pos2::new(600.0, 450.0));
    assert!(
        b.app.plan.pending.is_some(),
        "a wall's first point is waiting"
    );
    let pts = path(egui::Pos2::new(600.0, 480.0), 300);
    let reps = measure(&mut b, 40, |b, i| b.hover(pts[i % pts.len()]));
    report(
        Report {
            scenario: "Disegna un muro (elastico)",
            elements: b.elements(),
            selected: 0,
            snaps: true,
            frames: &[],
        },
        &reps,
    );
    let mut b = Bench::new(creabim_core::starter::starter_house());
    let ctx = b.ctx.clone();
    b.app.cmd_start(&ctx, "PLINE");
    b.frame(vec![]);
    for p in ["0,0", "5,0", "5,4"] {
        b.app.cmd_enter(&ctx, p);
        b.frame(vec![]);
    }
    let picked = b.app.plan.cmd_pick.as_ref().map_or(0, |(_, p)| p.len());
    assert_eq!(picked, 3, "three polyline points taken");
    let pts = path(egui::Pos2::new(600.0, 480.0), 300);
    let reps = measure(&mut b, 40, |b, i| b.hover(pts[i % pts.len()]));
    report(
        Report {
            scenario: "Disegna una polilinea (elastico)",
            elements: b.elements(),
            selected: 0,
            snaps: true,
            frames: &[],
        },
        &reps,
    );
}

/// Pan with the middle button, zoom with the wheel, a window selection.
#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_navigate_and_select() {
    for lines in [0usize, 10000] {
        let mut b = Bench::new(creabim_core::starter::starter_house());
        add_lines(&mut b.app, lines);
        let view = b.app.active_view.unwrap();
        let cam = b.app.plan.cameras[&view];
        let p0 = egui::Pos2::new(800.0, 500.0);
        b.hover(p0);
        b.button(p0, egui::PointerButton::Middle, true);
        let reps = measure(&mut b, 40, |b, i| {
            b.hover(p0 + egui::vec2((i % 100) as f32 * 3.0, 0.0))
        });
        b.button(p0, egui::PointerButton::Middle, false);
        assert_ne!(b.app.plan.cameras[&view].0, cam.0, "the plan panned");
        report(
            Report {
                scenario: "Pan (tasto centrale)",
                elements: b.elements(),
                selected: 0,
                snaps: true,
                frames: &[],
            },
            &reps,
        );
        let cam = b.app.plan.cameras[&view];
        let reps = measure(&mut b, 40, |b, i| {
            b.frame(vec![egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: egui::vec2(0.0, if (i / 10) % 2 == 0 { 1.0 } else { -1.0 }),
                modifiers: Default::default(),
                phase: egui::TouchPhase::Move,
            }])
        });
        assert_ne!(b.app.plan.cameras[&view].1, cam.1, "the plan zoomed");
        report(
            Report {
                scenario: "Zoom (rotellina)",
                elements: b.elements(),
                selected: 0,
                snaps: true,
                frames: &[],
            },
            &reps,
        );
        let p1 = egui::Pos2::new(300.0, 200.0);
        b.app.selection.clear();
        b.hover(p1);
        b.button(p1, egui::PointerButton::Primary, true);
        let reps = measure(&mut b, 40, |b, i| {
            b.hover(p1 + egui::vec2(10.0 + (i % 80) as f32 * 10.0, 10.0 + (i % 80) as f32 * 6.0))
        });
        let end = p1 + egui::vec2(800.0, 480.0);
        b.hover(end);
        b.button(end, egui::PointerButton::Primary, false);
        b.frame(vec![]);
        assert!(!b.app.selection.is_empty(), "the window selected something");
        report(
            Report {
                scenario: "Selezione a finestra",
                elements: b.elements(),
                selected: b.app.selection.len(),
                snaps: true,
                frames: &[],
            },
            &reps,
        );
    }
}

/// P-7 B-5: the projects of growing size that zoom and pan are measured
/// on: CAD (lines drawn by hand among the house's) and BIM (the house, the
/// layered house, the large project of 8, 16 and 24 copies).
fn b5_projects() -> Vec<(String, Box<dyn Fn() -> Bench>)> {
    let lines = |n: usize| -> Box<dyn Fn() -> Bench> {
        Box::new(move || {
            let mut b = Bench::new(creabim_core::starter::starter_house());
            add_lines(&mut b.app, n);
            b
        })
    };
    let mut v: Vec<(String, Box<dyn Fn() -> Bench>)> = vec![
        ("CAD 1000 linee".into(), lines(1000)),
        ("CAD 10000 linee".into(), lines(10000)),
        (
            "BIM casa".into(),
            Box::new(|| Bench::new(creabim_core::starter::starter_house())),
        ),
        (
            "BIM multistrato".into(),
            Box::new(|| Bench::new(creabim_core::sample::layered_house())),
        ),
    ];
    for copies in [8usize, 16, 24] {
        v.push((
            format!("BIM {copies} copie"),
            Box::new(move || Bench::new(big_bim(copies))),
        ));
    }
    v
}

/// A notch (or `notches`) of the wheel over `at`.
fn wheel_at(b: &mut Bench, at: egui::Pos2, notches: f32) -> Cost {
    b.frame(vec![
        egui::Event::PointerMoved(at),
        egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, notches),
            modifiers: Default::default(),
            phase: egui::TouchPhase::Move,
        },
    ])
}

/// P-7 B-5 zoom and pan, frame by frame, on [`b5_projects`]: a slow zoom
/// (a notch every fourth frame), a fast one (three notches a frame), a
/// slow and a fast pan with the middle button, the first frame once the
/// motion stops, and the pointer moving over the plan at rest. The plan
/// must really zoom and pan (checked).
fn b5_navigation(pick: impl Fn(&str) -> bool) {
    let p0 = egui::Pos2::new(700.0, 450.0);
    for (name, make) in b5_projects() {
        if !pick(&name) {
            continue;
        }
        let mut b = make();
        let view = b.app.active_view.unwrap();
        b.hover(p0);
        // measuring, the diagnostics record each frame, for the heaviest
        // sections of each case (one bench at a time)
        let record = !CHECK_ONLY.with(|c| c.get());
        let _one = record.then(|| crate::diag::ONE.lock().unwrap_or_else(|e| e.into_inner()));
        // what the plan sent to the card (BENCH_CARD): drawings kept
        // there the first time they are drawn, each frame's own geometry,
        // and the view's numbers
        let mut known = std::collections::HashSet::new();
        crate::plangpu::SEEN.with(|s| s.borrow_mut().clear());
        let mut from = FRAMES.with(|f| f.get());
        let mut sent = || {
            let now = FRAMES.with(|f| f.get());
            let n = now - from;
            from = now;
            let seen = crate::plangpu::SEEN.with(|s| std::mem::take(&mut *s.borrow_mut()));
            if seen.is_empty() {
                return;
            }
            let mut bytes = 0usize;
            let mut kept = 0usize;
            let mut dynamic = std::collections::HashSet::new();
            for s in &seen {
                let g = |g: &crate::plangpu::Geometry| {
                    g.vertices.len() * std::mem::size_of::<crate::plangpu::Vertex>()
                        + g.indices.len() * 4
                };
                if known.insert(s.batch.id) {
                    kept += g(&s.batch.geometry);
                }
                if let Some(d) = &s.dynamic {
                    if dynamic.insert(std::sync::Arc::as_ptr(d) as usize) {
                        bytes += g(d);
                    }
                }
                bytes += std::mem::size_of::<crate::plangpu::View>();
            }
            println!(
                "      scheda grafica: disegni tenuti inviati {:.1} kB in tutto; ogni fotogramma in media {:.2} kB ({} disegni del piano)",
                kept as f64 / 1024.0,
                bytes as f64 / 1024.0 / n.max(1) as f64,
                seen.len() / n.max(1)
            );
        };
        let rep = |b: &Bench, what: &str, reps: &[Vec<Cost>]| {
            let frames = if record {
                crate::diag::recent(1e9)
            } else {
                vec![]
            };
            report(
                Report {
                    scenario: &format!("{name}: {what}"),
                    elements: b.elements(),
                    selected: 0,
                    snaps: true,
                    frames: &frames,
                },
                reps,
            );
            if record {
                // each section's median over the frames that ran it
                let mut by: std::collections::BTreeMap<&str, Vec<f64>> = Default::default();
                for f in &frames {
                    for (k, ms, _) in &f.sections {
                        by.entry(k).or_default().push(*ms);
                    }
                }
                let mut s: Vec<(String, f64)> = by
                    .into_iter()
                    .map(|(k, v)| (k.to_string(), quantile(&v, 0.5)))
                    .collect();
                s.sort_by(|a, b| b.1.total_cmp(&a.1));
                s.truncate(6);
                println!(
                    "      sezioni (mediana ms): {}",
                    s.iter()
                        .map(|(k, v)| format!("{k} {v:.2}"))
                        .collect::<Vec<_>>()
                        .join(" · ")
                );
                crate::diag::set_enabled(false);
                crate::diag::set_enabled(true);
            }
        };
        if record {
            crate::diag::set_enabled(true);
        }
        let cam = b.app.plan.cameras[&view];
        let reps = measure(&mut b, 80, |b, i| {
            let dir = if (i / 40) % 2 == 0 { 1.0 } else { -1.0 };
            if i % 4 == 0 {
                wheel_at(b, p0, dir)
            } else {
                b.hover(p0)
            }
        });
        assert_ne!(b.app.plan.cameras[&view].1, cam.1, "the plan zoomed");
        rep(&b, "zoom lento", &reps);
        sent();
        let reps = measure(&mut b, 60, |b, i| {
            let dir = if (i / 6) % 2 == 0 { 3.0 } else { -3.0 };
            wheel_at(b, p0, dir)
        });
        rep(&b, "zoom rapido", &reps);
        sent();
        for (what, step) in [("pan lento", 3.0f32), ("pan rapido", 30.0)] {
            let cam = b.app.plan.cameras[&view];
            b.hover(p0);
            b.button(p0, egui::PointerButton::Middle, true);
            let reps = measure(&mut b, 60, |b, i| {
                let k = (i % 20) as f32 - 10.0;
                b.hover(p0 + egui::vec2(k * step, k * step * 0.3))
            });
            b.button(p0, egui::PointerButton::Middle, false);
            assert_ne!(b.app.plan.cameras[&view].0, cam.0, "the plan panned");
            rep(&b, what, &reps);
            sent();
        }
        // a notch, then the frame drawn once the motion has stopped
        let reps = measure(&mut b, 20, |b, i| {
            wheel_at(b, p0, if i % 2 == 0 { 1.0 } else { -1.0 });
            b.t += 0.5;
            b.hover(p0)
        });
        rep(&b, "fine del movimento", &reps);
        sent();
        b.t += 0.5;
        let reps = measure(&mut b, 60, |b, i| {
            b.hover(p0 + egui::vec2((i % 30) as f32, (i % 7) as f32))
        });
        rep(&b, "mouse che si muove, vista ferma", &reps);
        sent();
        if record {
            crate::diag::set_enabled(false);
        }
    }
}

/// See [`b5_navigation`]: every project, or those whose name holds
/// `BENCH_B5` ("BIM 24").
#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_p7_b5_navigation() {
    let only = std::env::var("BENCH_B5").unwrap_or_default();
    b5_navigation(|n| n.contains(&only));
}

/// The B-5 benches zoom and pan what they say (a short run).
#[test]
fn b5_navigation_bench_does_what_it_says() {
    CHECK_ONLY.with(|c| c.set(true));
    b5_navigation(|n| n == "CAD 1000 linee" || n == "BIM casa");
}

/// The 3D scene built from the model (on a worker in the app): its CPU
/// cost. Orbiting and moving in 3D need a real graphics card: measure them
/// in the app with Help › Performance diagnostics.
#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_3d_scene() {
    for lines in [0usize, 10000] {
        let mut b = Bench::new(creabim_core::starter::starter_house());
        add_lines(&mut b.app, lines);
        let mut reps = vec![];
        for _ in 0..3 {
            let mut r = vec![];
            for _ in 0..5 {
                let a = Instant::now();
                std::hint::black_box(creabim_geom::scene::build_scene(b.app.doc.model()));
                r.push(Cost {
                    ui: a.elapsed().as_secs_f64() * 1000.0,
                    tess: 0.0,
                    right: 0.0,
                    panels: 0.0,
                    verts: 0,
                    repaint_now: false,
                });
            }
            reps.push(r);
        }
        report(
            Report {
                scenario: "Scena 3D costruita dal modello (CPU)",
                elements: b.elements(),
                selected: 0,
                snaps: false,
                frames: &[],
            },
            &reps,
        );
    }
}

/// The phase the diagnostics give each frame, as the app leaves it: the
/// frame before's "following" carried over, as `diag::frame_begin` does.
struct Phases {
    following: bool,
    seen: Vec<crate::diag::Phase>,
}

impl Phases {
    fn new() -> Self {
        Self {
            following: false,
            seen: vec![],
        }
    }

    /// A frame of `b` with `events`; its phase.
    fn frame(&mut self, b: &mut Bench, events: Vec<egui::Event>) -> crate::diag::Phase {
        b.frame(events);
        let f = crate::diag::Frame {
            followed_before: self.following,
            doing: b.app.diag_doing(),
            ..Default::default()
        };
        self.following = f.doing.following;
        let p = f.phase();
        self.seen.push(p);
        p
    }

    fn hover(&mut self, b: &mut Bench, p: egui::Pos2) -> crate::diag::Phase {
        self.frame(b, vec![egui::Event::PointerMoved(p)])
    }

    fn button(&mut self, b: &mut Bench, p: egui::Pos2, pressed: bool) -> crate::diag::Phase {
        self.frame(
            b,
            vec![egui::Event::PointerButton {
                pos: p,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            }],
        )
    }

    /// A click: the phases of its press and release frames, and of the
    /// frame after.
    fn click(&mut self, b: &mut Bench, p: egui::Pos2) -> Vec<crate::diag::Phase> {
        self.hover(b, p);
        vec![
            self.button(b, p, true),
            self.button(b, p, false),
            self.frame(b, vec![]),
        ]
    }
}

/// Every interactive command's frames get the phase they are in: waiting
/// (a command waiting for its points, a move armed from a button before
/// the pointer is over a view: counted as dragging in format 2), the
/// frame something starts to follow the pointer, dragging, and the end.
#[test]
fn the_diagnostics_give_every_command_its_phases() {
    use crate::diag::Phase::{Dragging, Ending, Idle, Starting, Waiting};
    // a check, not a measurement: the reference index's checks stay on
    // (a bench turns them off for the whole process)
    CHECK_ONLY.with(|c| c.set(true));
    let house = || Bench::new(creabim_core::starter::starter_house());
    let wall_of = |b: &Bench| {
        b.app
            .doc
            .model()
            .iter()
            .find(|e| e.name == "GF South")
            .unwrap()
            .id
    };
    let base = egui::Pos2::new(600.0, 500.0);
    let away = egui::Pos2::new(700.0, 560.0);
    // Move from its button, nothing selected yet: armed, waiting for a view
    // and then for what to move: waiting, never dragging
    let mut b = house();
    let mut ph = Phases::new();
    b.app.selection.clear();
    let ctx = b.ctx.clone();
    b.app
        .run_command(&ctx, crate::commands::Command::Move, None);
    for _ in 0..5 {
        assert_eq!(
            ph.frame(&mut b, vec![]),
            Waiting,
            "Move armed, nothing selected"
        );
    }
    assert!(
        b.app.plan.armed.is_some() || b.app.plan.modal.is_some(),
        "Move is armed or picking"
    );
    assert_eq!(b.app.diag_doing().command, "Move");
    // Move from its button with a wall selected: waiting, then the base
    // point starts the drag, the place ends it
    let mut b = house();
    let mut ph = Phases::new();
    let w = wall_of(&b);
    b.select(&[w]);
    let ctx = b.ctx.clone();
    b.app
        .run_command(&ctx, crate::commands::Command::Move, None);
    assert_eq!(ph.frame(&mut b, vec![]), Waiting, "Move armed");
    assert_eq!(
        ph.hover(&mut b, base),
        Waiting,
        "Move waits for its base point"
    );
    let c = ph.click(&mut b, base);
    assert!(
        c.contains(&Starting),
        "the base point starts the drag: {c:?}"
    );
    for k in 0..4 {
        assert_eq!(
            ph.hover(&mut b, base + egui::vec2(10.0 * k as f32, 5.0)),
            Dragging
        );
    }
    let c = ph.click(&mut b, away);
    assert!(c.contains(&Ending), "the click that places ends it: {c:?}");
    assert!(
        matches!(ph.frame(&mut b, vec![]), Idle | Waiting),
        "after the move"
    );
    // Rotate: the centre and the reference wait, the turn drags, Esc ends
    let mut b = house();
    let mut ph = Phases::new();
    let w = wall_of(&b);
    b.select(&[w]);
    let ctx = b.ctx.clone();
    b.app
        .run_command(&ctx, crate::commands::Command::Rotate, None);
    let c = ph.click(&mut b, base);
    assert!(
        c.iter().all(|p| *p == Waiting),
        "the centre given, the reference waits: {c:?}"
    );
    let c = ph.click(&mut b, base + egui::vec2(100.0, 0.0));
    assert!(
        c.contains(&Starting),
        "the reference starts the turn: {c:?}"
    );
    assert_eq!(ph.hover(&mut b, base + egui::vec2(80.0, 60.0)), Dragging);
    let mut end = vec![];
    for _ in 0..4 {
        if b.app.plan.modal.is_none() {
            break;
        }
        end.push(ph.frame(&mut b, vec![key(egui::Key::Escape)]));
        end.push(ph.frame(&mut b, vec![]));
    }
    assert!(end.contains(&Ending), "Esc ends the turn: {end:?}");
    // a wall drawn: the first point starts the rubber band
    let mut b = house();
    let mut ph = Phases::new();
    let i = crate::planview::Tool::ALL
        .iter()
        .position(|x| *x == crate::planview::Tool::Wall)
        .unwrap();
    let ctx = b.ctx.clone();
    b.app.run_action(&ctx, &format!("tool:{i}"));
    assert_eq!(ph.hover(&mut b, base), Waiting, "the Wall tool waits");
    let c = ph.click(&mut b, base);
    assert!(c.contains(&Starting), "the first point starts it: {c:?}");
    assert_eq!(ph.hover(&mut b, base + egui::vec2(60.0, 0.0)), Dragging);
    // a grip dragged: pressed on the wall, it drags; released, it ends
    let mut b = house();
    let mut ph = Phases::new();
    let w = wall_of(&b);
    b.select(&[w]);
    let mid = match &b.app.doc.model().get(w).unwrap().kind {
        ElementKind::Wall(x) => x.start + (x.end - x.start) * 0.3,
        _ => unreachable!(),
    };
    let at = b.on_screen(mid);
    ph.hover(&mut b, at);
    ph.button(&mut b, at, true);
    let mut drag = vec![];
    for k in 1..6 {
        drag.push(ph.hover(&mut b, at + egui::vec2(6.0 * k as f32, 0.0)));
    }
    assert!(b.app.plan.grip.is_some(), "the wall is dragged");
    assert!(drag.contains(&Dragging), "{drag:?}");
    let up = ph.button(&mut b, at + egui::vec2(30.0, 0.0), false);
    let after = ph.frame(&mut b, vec![]);
    assert!(
        up == Ending || after == Ending,
        "the release ends it: {up:?} {after:?}"
    );
    // Duplicate: the copy follows the pointer at once, a click places it
    let mut b = house();
    let mut ph = Phases::new();
    let w = wall_of(&b);
    b.select(&[w]);
    let ctx = b.ctx.clone();
    b.app
        .run_command(&ctx, crate::commands::Command::Duplicate, None);
    let mut follow = vec![];
    for k in 0..4 {
        follow.push(ph.hover(&mut b, base + egui::vec2(8.0 * k as f32, 3.0)));
    }
    assert!(follow.contains(&Dragging), "the copy follows: {follow:?}");
    let c = ph.click(&mut b, away);
    assert!(c.contains(&Ending), "placed: {c:?}");
    // a window selection: dragging from the press to the release
    let mut b = house();
    let mut ph = Phases::new();
    b.app.selection.clear();
    let p1 = egui::Pos2::new(300.0, 200.0);
    ph.hover(&mut b, p1);
    ph.button(&mut b, p1, true);
    let mut drag = vec![];
    for k in 1..6 {
        drag.push(ph.hover(&mut b, p1 + egui::vec2(40.0 * k as f32, 25.0 * k as f32)));
    }
    assert!(drag.contains(&Dragging), "the window follows: {drag:?}");
    let up = ph.button(&mut b, p1 + egui::vec2(200.0, 125.0), false);
    let after = ph.frame(&mut b, vec![]);
    assert!(
        up == Ending || after == Ending,
        "the release ends it: {up:?} {after:?}"
    );
    assert!(!b.app.selection.is_empty(), "the window selected something");
}

/// The plan's Frame the selection button frames what is selected, worked
/// out when it is clicked (P-4), as it was worked out every frame before:
/// the same centre and scale; with nothing selected it does nothing.
#[test]
fn frame_the_selection_frames_it_when_clicked() {
    CHECK_ONLY.with(|c| c.set(true));
    let mut b = Bench::new(creabim_core::starter::starter_house());
    let view = b.app.active_view.unwrap();
    let w = b
        .app
        .doc
        .model()
        .iter()
        .find(|e| e.name == "GF South")
        .unwrap()
        .id;
    // the button: the fourth of the column at the plan's top right
    let (size, rect) = (28.0, b.rect);
    let button = egui::pos2(
        rect.right() - size - 10.0 + size / 2.0,
        rect.top() + 10.0 + 3.0 * size + size / 2.0,
    );
    let press = |b: &mut Bench| {
        b.hover(button);
        b.button(button, egui::PointerButton::Primary, true);
        b.button(button, egui::PointerButton::Primary, false);
        b.frame(vec![]);
    };
    // nothing selected: the camera stays
    b.app.selection.clear();
    let before = b.app.plan.cameras[&view];
    press(&mut b);
    assert_eq!(b.app.plan.cameras[&view], before, "nothing to frame");
    // the wall selected: framed as the selection's drawing is
    b.select(&[w]);
    let drawing = b.app.drawing(view).unwrap();
    let picked = creabim_geom::PlanView {
        items: drawing
            .items
            .iter()
            .filter(|i| i.id() == w)
            .cloned()
            .collect(),
    };
    assert!(!picked.items.is_empty());
    let want = crate::planview::fit(&picked, rect);
    press(&mut b);
    assert_eq!(b.app.plan.cameras[&view], want, "framed on the wall");
}

/// The reference index (`Model::dependents`): what it costs to build from
/// scratch, its memory, a change that touches it (an element in and out),
/// a copy of the model, and every wall's dependents looked up through it
/// against a search of the model.
#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_reference_index() {
    creabim_core::model::set_verify_index(false);
    let time = |n: usize, mut f: Box<dyn FnMut() + '_>| {
        let a = Instant::now();
        for _ in 0..n {
            f();
        }
        a.elapsed().as_secs_f64() * 1000.0 / n as f64
    };
    let mut lines = Bench::new(creabim_core::starter::starter_house());
    add_lines(&mut lines.app, 10000);
    for (name, model) in [
        ("casa di esempio", creabim_core::starter::starter_house()),
        ("casa + 10.000 linee", lines.app.doc.model().clone()),
        ("progetto grande (24 copie)", big_bim(24)),
    ] {
        let walls: Vec<ElementId> = model
            .iter()
            .filter(|e| matches!(e.kind, ElementKind::Wall(_)))
            .map(|e| e.id)
            .collect();
        let build = time(
            5,
            Box::new(|| {
                std::hint::black_box(creabim_core::RefIndex::of_model(&model));
            }),
        );
        let (referred, refs, bytes) = model.ref_index().size();
        let indexed = time(
            5,
            Box::new(|| {
                for w in &walls {
                    std::hint::black_box(model.dependents(*w));
                }
            }),
        );
        let searched = time(
            1,
            Box::new(|| {
                for w in &walls {
                    std::hint::black_box(model.dependents_by_search(*w));
                }
            }),
        );
        let copy = time(
            20,
            Box::new(|| {
                std::hint::black_box(model.clone());
            }),
        );
        // a change through the index: a door into a wall and out again
        let mut doc = creabim_core::Document::from_model(model.clone());
        let door = model
            .iter()
            .find(|e| matches!(e.kind, ElementKind::Opening(_)))
            .cloned()
            .unwrap();
        let change = time(
            50,
            Box::new(|| {
                let mut e = Element::new("bench door", door.kind.clone());
                if let ElementKind::Opening(o) = &mut e.kind {
                    o.offset = 0.1;
                }
                doc.commit(Transaction::new("in").insert(e)).unwrap();
                doc.undo();
            }),
        );
        println!(
            "BENCH Indice dei riferimenti, {name}: {} elementi, {} muri | costruzione da zero {build:.2} ms | memoria circa {:.0} kB ({referred} elementi riferiti, {refs} riferimenti) | dipendenti di tutti i muri: indice {indexed:.3} ms, ricerca {searched:.1} ms | copia del modello {copy:.2} ms | una porta dentro e fuori (2 transazioni) {change:.3} ms",
            model.len(),
            walls.len(),
            bytes as f64 / 1024.0,
        );
    }
}

/// The benches check what they measure: a short run of each, so a change
/// that breaks a scenario (the selection not taken, the move not running)
/// fails here in ordinary test runs, not silently in a measurement.
#[test]
fn benches_do_what_they_say() {
    CHECK_ONLY.with(|c| c.set(true));
    let mut b = Bench::new(creabim_core::sample::sample_house());
    let ids = add_lines(&mut b.app, 100);
    bench_move("verifica: Sposta 100 linee", b, &ids[..10], true);
    let mut b = Bench::new(empty_project());
    let ids = add_polylines(&mut b.app, 20);
    bench_move("verifica: Sposta 20 polilinee", b, &ids, false);
}

/// The mouse-still and typed-length bench checks the typed length moves
/// the preview exactly (in ordinary test runs).
#[test]
fn still_bench_does_what_it_says() {
    CHECK_ONLY.with(|c| c.set(true));
    let mut b = Bench::new(empty_project());
    let ids = add_lines(&mut b.app, 20);
    bench_still("verifica: 20 linee", b, &ids, true);
}

/// The BIM benches check what they measure (see [`bim_scenarios`]; the
/// large project with 2 copies), in three parts that run side by side.
#[test]
fn bim_benches_do_what_they_say_1() {
    CHECK_ONLY.with(|c| c.set(true));
    bim_scenarios(true, 2, |k| k < 4);
}

#[test]
fn bim_benches_do_what_they_say_2() {
    CHECK_ONLY.with(|c| c.set(true));
    bim_scenarios(true, 2, |k| (4..8).contains(&k));
}

#[test]
fn bim_benches_do_what_they_say_3() {
    CHECK_ONLY.with(|c| c.set(true));
    bim_scenarios(false, 2, |k| k >= 8);
}

/// What Help › Performance diagnostics costs: the same Move with the
/// diagnostics off and on (each frame then recorded as the app does).
#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_diagnostics_overhead() {
    let _one = crate::diag::ONE.lock().unwrap_or_else(|e| e.into_inner());
    for lines in [0usize, 1000] {
        for on in [false, true] {
            crate::diag::set_enabled(on);
            let mut b = Bench::new(creabim_core::starter::starter_house());
            let ids = if lines == 0 {
                vec![
                    b.app
                        .doc
                        .model()
                        .iter()
                        .find(|e| e.name == "GF South")
                        .unwrap()
                        .id,
                ]
            } else {
                add_lines(&mut b.app, 10000)[..lines].to_vec()
            };
            b.select(&ids);
            let ctx = b.ctx.clone();
            b.app
                .run_command(&ctx, crate::commands::Command::Move, None);
            let base = egui::Pos2::new(600.0, 500.0);
            b.click(base);
            let pts = path(base, 300);
            let reps = measure(&mut b, 60, |b, i| {
                let r = b.app.doc.model().revision();
                crate::diag::frame_begin(1, true, false, Some(0.01));
                let c = b.hover(pts[i % pts.len()]);
                crate::diag::frame_end(true, b.app.doc.model().revision() != r, Default::default());
                c
            });
            assert!(b.app.plan.modal.is_some(), "the move is running");
            if on {
                assert!(!crate::diag::recent(60.0).is_empty(), "frames recorded");
            }
            let what = if lines == 0 {
                "1 muro".to_string()
            } else {
                format!("{lines} linee su 10.000")
            };
            report(
                Report {
                    scenario: &format!(
                        "Diagnostica {}: Sposta {what}",
                        if on { "attiva" } else { "spenta" }
                    ),
                    elements: b.elements(),
                    selected: ids.len(),
                    snaps: true,
                    frames: &[],
                },
                &reps,
            );
        }
    }
    crate::diag::set_enabled(false);
}

/// The diagnostics' own cost per call, off and on: a timed section, and a
/// frame's begin and end.
#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_diagnostics_per_call() {
    let _one = crate::diag::ONE.lock().unwrap_or_else(|e| e.into_inner());
    for on in [false, true] {
        crate::diag::set_enabled(on);
        crate::diag::frame_begin(1, true, false, None);
        let n = 1_000_000;
        let a = Instant::now();
        for _ in 0..n {
            crate::diag::section(std::hint::black_box("snap exclusion"), 0.1);
        }
        let section_ns = a.elapsed().as_secs_f64() * 1e9 / n as f64;
        crate::diag::frame_end(true, false, Default::default());
        let k = 10_000;
        let a = Instant::now();
        for _ in 0..k {
            crate::diag::frame_begin(1, true, false, Some(0.01));
            crate::diag::section("snap exclusion", 0.1);
            crate::diag::frame_end(true, true, Default::default());
        }
        let frame_us = a.elapsed().as_secs_f64() * 1e6 / k as f64;
        // the panel: the last 5 s summed up, every frame it is drawn
        let a = Instant::now();
        for _ in 0..100 {
            std::hint::black_box(crate::diag::summarize(&crate::diag::recent(5.0)));
        }
        let panel_ms = a.elapsed().as_secs_f64() * 1000.0 / 100.0;
        let kept = crate::diag::recent(5.0).len();
        // format 4: a web call timed twice (wall and the thread's CPU time),
        // a count, and a frame's causes
        crate::diag::frame_begin(1, true, false, None);
        let m = 100_000;
        let a = Instant::now();
        for _ in 0..m {
            drop(std::hint::black_box(crate::diag::timed(
                "web: send",
                "web: send cpu",
            )));
        }
        let timed_ns = a.elapsed().as_secs_f64() * 1e9 / m as f64;
        let a = Instant::now();
        for _ in 0..m {
            crate::diag::count(std::hint::black_box("web# sent left"));
        }
        let count_ns = a.elapsed().as_secs_f64() * 1e9 / m as f64;
        let a = Instant::now();
        for _ in 0..m {
            crate::diag::frame_causes(vec![("crates/creabim-app/src/webui.rs", 207)], true);
        }
        let causes_ns = a.elapsed().as_secs_f64() * 1e9 / m as f64;
        crate::diag::frame_end(true, false, Default::default());
        let frames = crate::diag::recent(60.0);
        let a = Instant::now();
        for _ in 0..10 {
            std::hint::black_box(crate::diag::web_summary(&frames));
        }
        let web_ms = a.elapsed().as_secs_f64() * 1000.0 / 10.0;
        println!(
            "BENCH Diagnostica {}: una sezione {section_ns:.1} ns; un fotogramma (inizio, una sezione, fine) {frame_us:.2} µs; riepilogo del pannello su {kept} fotogrammi {panel_ms:.3} ms; formato 4: chiamata web cronometrata (tempo e CPU) {timed_ns:.1} ns, conteggio {count_ns:.1} ns, cause del fotogramma {causes_ns:.1} ns, riepilogo dei pannelli web su {} fotogrammi {web_ms:.3} ms",
            if on { "attiva" } else { "spenta" },
            frames.len()
        );
    }
    crate::diag::set_enabled(false);
}

/// P-5: with OSNAP off the 3D view gathers no snaps while a command runs
/// in a plan; turned on in the middle of the command they are there at
/// once, at the model's revision, with the selection left out; Esc, Undo
/// and Redo leave them following the model.
#[test]
fn snaps_3d_are_gathered_only_with_osnap_on_and_at_once_when_turned_on() {
    // a check, not a measurement: the reference index's checks stay on
    CHECK_ONLY.with(|c| c.set(true));
    let mut b = Bench::new(creabim_core::starter::starter_house());
    b.app.scene = (*creabim_geom::shared_scene(b.app.doc.model())).clone();
    let wall = b
        .app
        .doc
        .model()
        .iter()
        .find(|e| matches!(e.kind, ElementKind::Wall(_)))
        .map(|e| e.id)
        .unwrap();
    let exclude = |b: &Bench| {
        b.app
            .selection
            .active
            .map(|id| crate::planview::joined_with(&b.app.doc, id))
            .unwrap_or_default()
    };
    let held = |b: &Bench| b.app.snaps_3d.as_ref().map(|s| s.2.held());
    let at_rev =
        |b: &Bench| b.app.snaps_3d.as_ref().map(|s| s.0) == Some(b.app.doc.model().revision());
    b.app.plan.snap.on = false;
    b.select(&[wall]);
    let ctx = b.ctx.clone();
    b.app
        .run_command(&ctx, crate::commands::Command::Move, None);
    let base = egui::Pos2::new(600.0, 500.0);
    b.click(base);
    for p in path(base + egui::vec2(0.0, 20.0), 5) {
        b.hover(p);
        assert!(b.app.diag_doing().following);
        let ex = exclude(&b);
        b.app.refresh_snaps_3d(&ex);
        assert_eq!(held(&b), Some(0), "OSNAP off: nothing gathered");
    }
    // F3 in the middle of the move: gathered at once, the moved wall and
    // what joins it left out
    b.app.plan.snap.on = true;
    b.hover(base + egui::vec2(30.0, 30.0));
    let ex = exclude(&b);
    assert!(ex.contains(&wall));
    b.app.refresh_snaps_3d(&ex);
    assert!(
        held(&b).is_some_and(|n| n > 100),
        "gathered: {:?}",
        held(&b)
    );
    assert!(at_rev(&b), "at the model as it is now");
    assert_eq!(
        b.app.snaps_3d.as_ref().unwrap().1,
        ex,
        "the selection left out"
    );
    // and off again: let go
    b.app.plan.snap.on = false;
    b.hover(base + egui::vec2(35.0, 30.0));
    b.app.refresh_snaps_3d(&exclude(&b));
    assert_eq!(held(&b), Some(0));
    // Esc: the project as it was; OSNAP on: the snaps follow it
    b.frame(vec![key(egui::Key::Escape)]);
    b.frame(vec![key(egui::Key::Escape)]);
    assert!(b.app.plan.modal.is_none());
    b.app.plan.snap.on = true;
    b.app.refresh_snaps_3d(&exclude(&b));
    assert!(at_rev(&b) && held(&b).is_some_and(|n| n > 100));
    // placed, undone, redone: each time at the new revision
    b.app
        .run_command(&ctx, crate::commands::Command::Move, None);
    b.click(base);
    b.click(base + egui::vec2(40.0, 25.0));
    assert!(b.app.plan.modal.is_none(), "placed");
    for c in [
        crate::commands::Command::Undo,
        crate::commands::Command::Redo,
    ] {
        b.app.run_command(&ctx, c, None);
        b.app.refresh_snaps_3d(&exclude(&b));
        assert!(at_rev(&b) && held(&b).is_some_and(|n| n > 100), "{c:?}");
    }
}

/// P-5: with OSNAP off, what the 3D view's snaps give is the same point
/// whether they hold the model or nothing: every cursor, with and without a
/// start point, Ortho and the step set or not, Alt held or not.
#[test]
fn with_osnap_off_the_3d_snaps_give_the_same_point_full_or_empty() {
    let model = creabim_core::starter::starter_house();
    let scene = creabim_geom::scene::build_scene(&model);
    let mut full = crate::snaps::Snapper::from_scene(&scene, &[]);
    full.add_guides(&model, GUIDE_REACH_3D);
    assert!(full.held() > 100);
    let empty = crate::snaps::Snapper::new();
    // a plan seen from above, 40 px a metre
    let project = |p: glam::DVec3| Some(egui::pos2(p.x as f32 * 40.0, -p.y as f32 * 40.0));
    let mut compared = 0;
    for (ortho, increment) in [(false, false), (true, false), (false, true), (true, true)] {
        let cfg = crate::snaps::SnapSettings {
            on: false,
            ortho,
            increment,
            ..Default::default()
        };
        for alt in [false, true] {
            let cfg = cfg.live(alt);
            for x in (-40..640).step_by(37) {
                for y in (-400..40).step_by(37) {
                    let cursor = egui::pos2(x as f32, y as f32);
                    let free = Some(glam::DVec3::new(x as f64 / 40.0, -y as f64 / 40.0, 0.0));
                    for from in [None, Some(glam::DVec3::new(1.0, 1.0, 0.0))] {
                        assert_eq!(
                            full.snap(&cfg, cursor, &project, from, free),
                            empty.snap(&cfg, cursor, &project, from, free),
                            "{cursor:?} {from:?} ortho {ortho} step {increment}"
                        );
                        compared += 1;
                    }
                }
            }
        }
    }
    assert!(compared > 2_000, "{compared}");
}

/// The 3D view's snaps beside a plan (P-5): Move in the plan, the 3D view
/// open next to it, OSNAP off and on. The tests have no graphics card, so
/// the 3D view is not drawn: each frame runs what it runs for its snaps
/// ([`CreaBimApp::refresh_snaps_3d`], with the selection left out, as the
/// 3D view does while a command runs in another view), on the 3D scene of
/// the project as it was when the drag began. Prints the median time of
/// that call per frame and in how many frames the 3D snaps were gathered
/// again from the model.
#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_snaps_3d_beside_plan() {
    let first_wall = |m: &creabim_core::Model| {
        m.iter()
            .find(|e| matches!(e.kind, ElementKind::Wall(_)))
            .map(|e| e.id)
            .expect("a wall")
    };
    for snaps in [false, true] {
        let mut cases: Vec<(String, Bench, Vec<ElementId>)> = vec![];
        let b = Bench::new(creabim_core::starter::starter_house());
        let one = vec![first_wall(b.app.doc.model())];
        cases.push(("casa, 1 muro".into(), b, one));
        let mut b = Bench::new(creabim_core::starter::starter_house());
        let lines = add_lines(&mut b.app, 10000);
        cases.push(("casa + 10.000 linee, tutte le linee".into(), b, lines));
        let b = Bench::new(big_bim(8));
        let one = vec![first_wall(b.app.doc.model())];
        cases.push(("BIM 8 copie, 1 muro".into(), b, one));
        for (name, mut b, ids) in cases {
            b.app.plan.snap.on = snaps;
            b.app.scene = (*creabim_geom::shared_scene(b.app.doc.model())).clone();
            let base = egui::Pos2::new(600.0, 500.0);
            b.select(&ids);
            let ctx = b.ctx.clone();
            b.app
                .run_command(&ctx, crate::commands::Command::Move, None);
            b.click(base);
            let pts = path(base + egui::vec2(0.0, 20.0), 300);
            let frames = if quick() { 5 } else { 30 };
            let (mut ms, mut gathered) = (vec![], 0usize);
            for (i, p) in pts.iter().take(frames + 3).enumerate() {
                b.hover(*p);
                assert!(b.app.diag_doing().following, "{name}: following");
                let exclude = b
                    .app
                    .selection
                    .active
                    .map(|id| crate::planview::joined_with(&b.app.doc, id))
                    .unwrap_or_default();
                let before = b.app.snaps_3d.as_ref().map(|s| s.0);
                let t = Instant::now();
                b.app.refresh_snaps_3d(&exclude);
                let took = t.elapsed().as_secs_f64() * 1000.0;
                // the first frames warm up
                if i >= 3 {
                    ms.push(took);
                    // gathered from the model: a new revision, and something in it
                    if b.app.snaps_3d.as_ref().map(|s| s.0) != before
                        && b.app.snaps_3d.as_ref().is_some_and(|s| s.2.held() > 0)
                    {
                        gathered += 1;
                    }
                }
            }
            b.frame(vec![key(egui::Key::Escape)]);
            b.frame(vec![key(egui::Key::Escape)]);
            ms.sort_by(|a, b| a.total_cmp(b));
            println!(
                "SNAP3D {name}: OSNAP {} | elementi {} selezionati {} | snap 3D per fotogramma: mediana {:.2} ms, massimo {:.2} ms | raccolti di nuovo in {gathered} fotogrammi su {}",
                if snaps { "acceso" } else { "spento" },
                b.elements(),
                ids.len(),
                ms[ms.len() / 2],
                ms[ms.len() - 1],
                ms.len()
            );
        }
    }
}

/// A plan drawing in a form that two builds of the same model share: each
/// room's outline starts from its lowest corner (x, then y). The outline
/// of a room comes out of a walk round the walls that starts wherever a
/// hash set happens to start, so the same closed polygon can begin at any
/// of its corners from one build to the next; nothing else is touched,
/// every coordinate is compared bit for bit.
fn plan_canon(d: &creabim_geom::section::Drawing) -> Vec<creabim_geom::plan::PlanItem> {
    d.items
        .iter()
        .cloned()
        .map(|mut i| {
            if let creabim_geom::plan::PlanItem::Room { points, .. } = &mut i {
                if let Some(k) = (0..points.len()).min_by(|&a, &b| {
                    let (p, q) = (points[a], points[b]);
                    p.x.total_cmp(&q.x).then(p.y.total_cmp(&q.y))
                }) {
                    points.rotate_left(k);
                }
            }
            i
        })
        .collect()
}

/// `text` (Debug output) with every element's id written as its place in
/// the order the model's elements were made: ids are new at every run of
/// the benchmark, the order is not, so fingerprints compare across runs.
fn by_order(model: &creabim_core::Model, text: &str) -> String {
    let place: std::collections::HashMap<String, usize> = model
        .iter()
        .enumerate()
        .map(|(i, e)| (e.id.to_string(), i))
        .collect();
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(k) = rest.find("ElementId(") {
        out.push_str(&rest[..k]);
        let after = &rest[k + "ElementId(".len()..];
        let end = after.find(')').unwrap_or(after.len());
        match place.get(&after[..end]) {
            Some(i) => out.push_str(&format!("E#{i}")),
            None => out.push_str(&format!("E?{}", &after[..end])),
        }
        rest = &after[(end + 1).min(after.len())..];
    }
    out.push_str(rest);
    out
}

/// One build of the ground floor plan's drawing from scratch (P-7, phase
/// A): projects of real BIM elements of growing size and the starter house
/// with growing numbers of lines. Each build is of a new revision (an
/// unrelated material renamed in between), so nothing kept for a revision
/// is reused. Prints the median time and a fingerprint of the drawing
/// (every item, as Debug prints it, hashed, in the form of [`plan_canon`]):
/// an optimisation must leave every fingerprint as it was.
#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_plan_build() {
    use std::hash::{Hash, Hasher};
    let runs = if quick() { 1 } else { 5 };
    let mut cases: Vec<(String, creabim_core::Model, usize)> = vec![];
    for copies in [1, 4, 8, 16] {
        cases.push((
            format!("BIM, {copies} copie"),
            big_bim(copies),
            if copies >= 16 { 1 } else { runs },
        ));
    }
    for lines in [0, 5000, 10000] {
        let mut b = Bench::new(creabim_core::starter::starter_house());
        add_lines(&mut b.app, lines);
        cases.push((
            format!("casa + {lines} linee"),
            b.app.doc.model().clone(),
            runs,
        ));
    }
    for (name, model, runs) in cases {
        let b = Bench::new(model);
        let view = b.app.active_view.unwrap();
        let mut model = b.app.doc.model().clone();
        let first = creabim_geom::section::view_drawing_with(&model, view, false).unwrap();
        let first_canon = plan_canon(&first);
        let mut h = std::collections::hash_map::DefaultHasher::new();
        by_order(&model, &format!("{first_canon:?}")).hash(&mut h);
        let material = model
            .iter()
            .find(|e| matches!(e.kind, ElementKind::Material(_)))
            .cloned()
            .expect("a material to rename");
        let mut ms = vec![];
        for k in 0..runs {
            let mut m = material.clone();
            m.name = format!("{} {k}", material.name);
            Transaction::new("bench rename")
                .replace(material.clone(), m)
                .apply(&mut model)
                .unwrap();
            let t = Instant::now();
            let d = creabim_geom::section::view_drawing_with(&model, view, false).unwrap();
            ms.push(t.elapsed().as_secs_f64() * 1000.0);
            assert_eq!(
                plan_canon(&d),
                first_canon,
                "{name}: the same drawing at every revision"
            );
        }
        ms.sort_by(|a, b| a.total_cmp(b));
        let hung = model
            .iter()
            .filter(|e| creabim_core::objects::hung(&model, e))
            .count();
        println!(
            "PIANTA {name}: elementi {}, oggetti appesi al soffitto {hung}, controsoffitti {} | costruzione mediana {:.1} ms ({} volte) | disegno {} voci, impronta {:016x}",
            model.len(),
            model.iter().filter(|e| matches!(e.kind, ElementKind::Ceiling(_))).count(),
            ms[ms.len() / 2],
            runs,
            first.items.len(),
            h.finish()
        );
    }
}

/// P-3: what an edit shows, step by step, the mouse still between the
/// steps, and the same with every preview made again each frame (as
/// before P-3): the two must not differ in anything.
mod still_preview {
    use super::*;
    use crate::commands::Command;

    /// What a step leaves: the model, the undo and redo stacks' sizes, the
    /// edit's move and whether it copies.
    #[derive(Debug, PartialEq)]
    struct Seen {
        step: String,
        model: Vec<String>,
        undo: usize,
        redo: usize,
        delta: Option<DVec3>,
        copy: Option<bool>,
    }

    /// The model with each element as JSON, the ids of the elements not
    /// in `base` (copies: their ids are new every time) named by their
    /// order, so that two runs from the same project compare.
    fn canon(m: &creabim_core::Model, base: &creabim_core::Model) -> Vec<String> {
        let new: Vec<String> = m
            .iter()
            .filter(|e| base.get(e.id).is_none())
            .map(|e| e.id.0.to_string())
            .collect();
        m.iter()
            .map(|e| {
                let mut j = serde_json::to_string(e).unwrap();
                for (k, id) in new.iter().enumerate() {
                    j = j.replace(id, &format!("new-{k}"));
                }
                j
            })
            .collect()
    }

    thread_local! {
        /// The project every run starts from (the same ids each time).
        static HOUSE: (creabim_core::Model, Vec<ElementId>) = {
            let mut b = Bench::new(creabim_core::starter::starter_house());
            let ids = add_lines(&mut b.app, 20);
            (b.app.doc.model().clone(), ids)
        };
    }

    /// The starter house, 20 lines, one wall's end point (unselected) to
    /// snap to; the lines and the south wall selected (its joined walls
    /// follow it, its door and window go with it). The same project, ids
    /// and all, every time in a thread.
    fn house() -> (Bench, Vec<ElementId>, DVec2) {
        let (model, mut ids) = HOUSE.with(|h| h.clone());
        let mut b = Bench::new(model);
        let m = b.app.doc.model();
        let wall = |n: &str| m.iter().find(|e| e.name == n).unwrap().id;
        let south = wall("GF South");
        let corner = match &m.get(wall("GF North")).unwrap().kind {
            ElementKind::Wall(w) => w.start,
            _ => unreachable!(),
        };
        ids.push(south);
        let hosted: Vec<_> = m
            .iter()
            .filter(|e| matches!(&e.kind, ElementKind::Opening(o) if o.host == south))
            .map(|e| e.id)
            .collect();
        assert!(!hosted.is_empty(), "the south wall has its openings");
        ids.extend(hosted);
        b.select(&ids);
        (b, ids, corner)
    }

    fn shift() -> egui::Modifiers {
        egui::Modifiers {
            shift: true,
            ..Default::default()
        }
    }

    fn ctrl() -> egui::Modifiers {
        egui::Modifiers {
            ctrl: true,
            command: true,
            ..Default::default()
        }
    }

    fn text(t: &str) -> egui::Event {
        egui::Event::Text(t.into())
    }

    /// Frames with nothing new until the app asks for no more (egui draws
    /// one more after a change; zoom glides a little; what shows fades
    /// in): how many of them changed the model, if any did.
    /// At most `most` frames (made again every frame it never rests).
    fn rest(b: &mut Bench, most: usize) -> Option<usize> {
        let mut changed = 0;
        for _ in 0..most {
            let r = b.app.doc.model().revision();
            let c = b.frame(vec![]);
            changed += usize::from(b.app.doc.model().revision() != r);
            if !c.repaint_now {
                break;
            }
        }
        (changed > 0).then_some(changed)
    }

    /// The app, at rest, stays so: three more frames with nothing new
    /// ask for none.
    fn settled(b: &mut Bench) -> bool {
        (0..3).all(|_| {
            let r = b.app.doc.model().revision();
            !b.frame(vec![]).repaint_now && b.app.doc.model().revision() == r
        })
    }

    /// Move driven by everything that changes its preview without the
    /// pointer moving, each step followed by frames with nothing new;
    /// what every step leaves, the steps after which frames with nothing
    /// new changed the model, and those after which the app did not come
    /// to rest (asking for frame after frame).
    fn moved(always: bool) -> (Vec<Seen>, Vec<String>, Vec<String>) {
        crate::modal::ALWAYS_UPDATE.with(|a| a.set(always));
        let (mut b, _, corner) = house();
        let base_model = b.app.doc.model().clone();
        b.app.plan.snap.on = false;
        let ctx = b.ctx.clone();
        let mut seen = vec![];
        let (mut changed, mut repaints) = (vec![], vec![]);
        let mut step = |b: &mut Bench, name: &str, f: &mut dyn FnMut(&mut Bench)| {
            f(b);
            if let Some(n) = rest(b, if always { 3 } else { 30 }) {
                changed.push(format!("{name} ({n} frames)"));
            }
            if !settled(b) {
                repaints.push(name.to_string());
            }
            let m = b.app.plan.modal.as_ref();
            seen.push(Seen {
                step: name.into(),
                model: canon(b.app.doc.model(), &base_model),
                undo: b.app.doc.undo_steps().len(),
                redo: b.app.doc.redo_steps().len(),
                delta: m.map(|m| m.delta()),
                copy: m.map(|m| m.copy),
            });
        };
        let base = egui::Pos2::new(600.0, 500.0);
        // near the corner, not on it: only a snap takes the pointer there
        let near = b.on_screen(corner) + egui::vec2(3.0, 2.0);
        step(&mut b, "base", &mut |b| {
            b.app.run_command(&ctx, Command::Move, None);
            b.click(base);
        });
        step(&mut b, "pointer", &mut |b| {
            b.hover(near);
        });
        step(&mut b, "Shift down", &mut |b| {
            b.frame_with(vec![], shift());
        });
        step(&mut b, "Shift up", &mut |b| {
            b.frame_with(vec![], Default::default());
        });
        step(&mut b, "X axis", &mut |b| {
            b.frame(vec![text("x")]);
        });
        step(&mut b, "X axis off", &mut |b| {
            b.frame(vec![text("x")]);
        });
        step(&mut b, "typed 2", &mut |b| {
            b.frame(vec![text("2")]);
        });
        step(&mut b, "typed 2.5m", &mut |b| {
            b.frame(vec![text(".5m")]);
        });
        step(&mut b, "Backspace", &mut |b| {
            b.frame(vec![key(egui::Key::Backspace)]);
        });
        step(&mut b, "Esc clears the typed length", &mut |b| {
            b.frame(vec![key(egui::Key::Escape)]);
        });
        step(&mut b, "OSNAP on", &mut |b| {
            b.app.plan.snap.on = true;
            b.frame(vec![]);
        });
        step(&mut b, "OSNAP off", &mut |b| {
            b.app.plan.snap.on = false;
            b.frame(vec![]);
        });
        step(&mut b, "Ctrl: copies", &mut |b| {
            b.frame_with(vec![], ctrl());
            b.frame_with(vec![], Default::default());
        });
        step(&mut b, "copies, typed 1m", &mut |b| {
            b.frame(vec![text("1m")]);
        });
        step(&mut b, "copies, Esc", &mut |b| {
            b.frame(vec![key(egui::Key::Escape)]);
        });
        step(&mut b, "Ctrl: no copies", &mut |b| {
            b.frame_with(vec![], ctrl());
            b.frame_with(vec![], Default::default());
        });
        step(&mut b, "zoom", &mut |b| {
            b.frame(vec![egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: egui::vec2(0.0, 2.0),
                modifiers: Default::default(),
                phase: egui::TouchPhase::Move,
            }]);
        });
        step(&mut b, "pan", &mut |b| {
            let view = b.app.active_view.unwrap();
            b.app.plan.cameras.get_mut(&view).unwrap().0 += DVec2::new(0.7, -0.3);
            b.frame(vec![]);
        });
        step(&mut b, "Undo meanwhile", &mut |b| {
            b.app.run_command(&ctx, Command::Undo, None);
        });
        step(&mut b, "Redo meanwhile", &mut |b| {
            b.app.run_command(&ctx, Command::Redo, None);
        });
        step(&mut b, "pointer again", &mut |b| {
            b.hover(base + egui::vec2(-30.0, 45.0));
        });
        step(&mut b, "Esc", &mut |b| {
            b.frame(vec![key(egui::Key::Escape)]);
        });
        step(&mut b, "Esc again", &mut |b| {
            b.frame(vec![key(egui::Key::Escape)]);
            b.frame(vec![key(egui::Key::Escape)]);
        });
        crate::modal::ALWAYS_UPDATE.with(|a| a.set(false));
        (seen, changed, repaints)
    }

    /// With the mouse still Move shows what it showed and asks for no
    /// new frame; Shift, an axis, a typed length, Backspace, Esc, OSNAP,
    /// Ctrl's copies, zoom, pan, Undo and Redo meanwhile all change the
    /// preview exactly as when it was made again every frame; Esc gives
    /// back the project as it was.
    #[test]
    fn a_still_mouse_shows_the_same_and_every_change_shows() {
        CHECK_ONLY.with(|c| c.set(true));
        let (want, changed_before, busy_before) = moved(true);
        let (seen, changed, repaints) = moved(false);
        assert!(
            !changed_before.is_empty(),
            "made again every frame, the model changes with the mouse still: {changed_before:?}"
        );
        assert!(
            !busy_before.is_empty(),
            "made again every frame, the app never rests: {busy_before:?}"
        );
        assert!(
            changed.is_empty(),
            "the model changed with nothing new: {changed:?}"
        );
        assert!(
            repaints.is_empty(),
            "the app does not rest after: {repaints:?}"
        );
        assert_eq!(seen.len(), want.len());
        for (s, w) in seen.iter().zip(&want) {
            assert!(
                s == w,
                "after {:?}: not as made again every frame\n{s:#?}\n{w:#?}",
                w.step
            );
        }
        let at = |n: &str| seen.iter().position(|s| s.step == n).unwrap();
        // every change of these shows
        for (a, b) in [
            ("pointer", "Shift down"),
            ("Shift down", "Shift up"),
            ("Shift up", "X axis"),
            ("X axis", "X axis off"),
            ("X axis off", "typed 2"),
            ("typed 2", "typed 2.5m"),
            ("typed 2.5m", "Backspace"),
            ("Backspace", "Esc clears the typed length"),
            ("Esc clears the typed length", "OSNAP on"),
            ("OSNAP on", "OSNAP off"),
            ("OSNAP off", "Ctrl: copies"),
            ("Ctrl: copies", "copies, typed 1m"),
            ("copies, typed 1m", "copies, Esc"),
            ("copies, Esc", "Ctrl: no copies"),
            // zoom keeps the point under the pointer where it is: the
            // preview stays; a pan moves it
            ("zoom", "pan"),
        ] {
            assert!(
                seen[at(a)].model != seen[at(b)].model,
                "{b} changes the preview"
            );
        }
        let d = seen[at("typed 2.5m")].delta.unwrap();
        assert!((d.length() - 2.5).abs() < 1e-9, "typed 2.5 m: {d}");
        let d = seen[at("X axis")].delta.unwrap();
        assert!(d.y.abs() < 1e-12 && d.x.abs() > 0.0, "X keeps to X: {d}");
        assert_eq!(seen[at("Ctrl: copies")].copy, Some(true));
        assert!(
            seen[at("copies, typed 1m")].model.len() > seen[at("base")].model.len(),
            "the copies are there"
        );
        assert_eq!(
            seen[at("Esc again")].model,
            seen[0].model,
            "Esc gives back the project"
        );
        assert_eq!(seen.last().unwrap().delta, None, "the move is over");
    }

    /// A move placed, then undone and redone: as made again every frame.
    fn placed(always: bool) -> Vec<Vec<String>> {
        crate::modal::ALWAYS_UPDATE.with(|a| a.set(always));
        let (mut b, _, _) = house();
        let ctx = b.ctx.clone();
        let before = b.app.doc.model().clone();
        b.app.run_command(&ctx, Command::Move, None);
        let base = egui::Pos2::new(600.0, 500.0);
        b.click(base);
        let to = base + egui::vec2(80.0, 30.0);
        b.hover(to);
        b.frame(vec![]);
        b.frame(vec![]);
        b.click(to);
        b.frame(vec![]);
        assert!(b.app.plan.modal.is_none(), "placed");
        let after = b.app.doc.model().clone();
        assert!(after != before, "it moved");
        b.app.run_command(&ctx, Command::Undo, None);
        b.frame(vec![]);
        let undone = b.app.doc.model().clone();
        assert_eq!(undone, before, "Undo gives back the project");
        b.app.run_command(&ctx, Command::Redo, None);
        b.frame(vec![]);
        let redone = b.app.doc.model().clone();
        assert_eq!(redone, after, "Redo the move");
        crate::modal::ALWAYS_UPDATE.with(|a| a.set(false));
        [after, undone, redone]
            .iter()
            .map(|m| canon(m, &before))
            .collect()
    }

    #[test]
    fn a_placed_move_undoes_and_redoes_as_before() {
        CHECK_ONLY.with(|c| c.set(true));
        assert!(placed(false) == placed(true), "as made again every frame");
    }

    /// Every edit that follows the pointer, with the mouse still: the
    /// model stays as it is, the app comes to rest, and the preview the
    /// same as made again every frame. `busy_before`: made again every
    /// frame (before P-3) it changed the model with the mouse still.
    /// `asks_anyway`: it asks for frame after frame for a reason of its
    /// own, not the model (a grip's drag: handles.rs, left as it was).
    fn still_after(name: &str, busy_before: bool, asks_anyway: bool, start: &dyn Fn(&mut Bench)) {
        let run = |always: bool| {
            crate::modal::ALWAYS_UPDATE.with(|a| a.set(always));
            let (mut b, _, _) = house();
            let base = b.app.doc.model().clone();
            start(&mut b);
            let shown = canon(b.app.doc.model(), &base);
            let changed = rest(&mut b, 30).unwrap_or(0);
            let rests = settled(&mut b);
            crate::modal::ALWAYS_UPDATE.with(|a| a.set(false));
            (shown, canon(b.app.doc.model(), &base), changed, rests)
        };
        let (shown0, still0, changed0, rests0) = run(true);
        let (shown, still, changed, rests) = run(false);
        assert_eq!(
            changed0 > 0,
            busy_before,
            "{name}: made again every frame, the model changes"
        );
        assert_eq!(
            !rests0,
            busy_before || asks_anyway,
            "{name}: made again every frame, never at rest"
        );
        assert!(
            shown == shown0 && still == still0,
            "{name}: as made again every frame"
        );
        assert!(still == shown, "{name}: still, it shows the same");
        assert_eq!(changed, 0, "{name}: the model changed with nothing new");
        assert_eq!(rests, !asks_anyway, "{name}: the app comes to rest");
    }

    #[test]
    fn every_edit_that_follows_the_pointer_rests_with_it() {
        CHECK_ONLY.with(|c| c.set(true));
        let base = egui::Pos2::new(600.0, 500.0);
        let wall = |b: &Bench| {
            b.app
                .doc
                .model()
                .iter()
                .find(|e| e.name == "GF South")
                .unwrap()
                .id
        };
        let run = |b: &mut Bench, cmd: Command| {
            let ctx = b.ctx.clone();
            b.app.run_command(&ctx, cmd, None);
        };
        still_after("Move, copies", true, false, &|b| {
            run(b, Command::Move);
            b.click(base);
            b.frame_with(vec![], ctrl());
            b.frame_with(vec![], Default::default());
            b.hover(base + egui::vec2(50.0, 20.0));
            assert_eq!(b.app.plan.modal.as_ref().map(|m| m.copy), Some(true));
        });
        still_after("Rotate", true, false, &|b| {
            run(b, Command::Rotate);
            b.click(base);
            b.click(base + egui::vec2(100.0, 0.0));
            b.hover(base + egui::vec2(80.0, 60.0));
        });
        still_after("Scale", true, false, &|b| {
            run(b, Command::Scale);
            b.hover(base);
            b.hover(base + egui::vec2(5.0, 0.0));
            b.hover(base + egui::vec2(60.0, 0.0));
        });
        still_after("Duplicate", false, false, &|b| {
            let w = wall(b);
            b.select(&[w]);
            run(b, Command::Duplicate);
            b.hover(base);
            b.hover(base + egui::vec2(40.0, 10.0));
            assert!(b.app.plan.modal.as_ref().is_some_and(|m| m.duplicated));
        });
        // Mirror leaves copies unless Ctrl says not to
        still_after("Mirror, copies", true, false, &|b| {
            run(b, Command::Mirror);
            b.click(base);
            b.hover(base + egui::vec2(60.0, 90.0));
            assert_eq!(b.app.plan.modal.as_ref().map(|m| m.copy), Some(true));
        });
        still_after("Mirror, no copies", true, false, &|b| {
            run(b, Command::Mirror);
            b.click(base);
            b.frame_with(vec![], ctrl());
            b.frame_with(vec![], Default::default());
            b.hover(base + egui::vec2(60.0, 90.0));
            assert_eq!(b.app.plan.modal.as_ref().map(|m| m.copy), Some(false));
        });
        still_after("grip drag", true, true, &|b| {
            let w = wall(b);
            b.select(&[w]);
            let mid = match &b.app.doc.model().get(w).unwrap().kind {
                ElementKind::Wall(x) => x.start + (x.end - x.start) * 0.3,
                _ => unreachable!(),
            };
            let at = b.on_screen(mid);
            b.hover(at);
            b.button(at, egui::PointerButton::Primary, true);
            b.hover(at + egui::vec2(20.0, 0.0));
            b.hover(at + egui::vec2(40.0, 3.0));
            assert!(b.app.plan.grip.is_some(), "the wall is being dragged");
        });
    }
}

/// P-7 fase B-0 and DF-2: the reference tests (docs/prestazioni/p7-piano.md).
#[path = "p7b0_tests.rs"]
mod p7b0;
