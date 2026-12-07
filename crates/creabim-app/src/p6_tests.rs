//! P-6 (docs/prestazioni/p6-risultati.md): how far behind the pointer the
//! drawings are. A frame takes the pointer where it is; the plan and the
//! 3D view show, at the end of it, the preview of some frame: this one, or
//! one before. Measured in frames, and in time at a given frame rate, while
//! the pointer moves and once it stops.

use super::equivalenza::up_to_last;
use super::riferimenti::POINTS;
use super::*;
use crate::commands::Command;
use std::time::{Duration, Instant};

/// The B-4 switch on for this test's thread (as the program ships), put
/// back when dropped; the 3D view made from the fondo even when the change
/// reaches most of the scene, as in the small houses.
struct Local;
impl Local {
    fn on() -> Self {
        creabim_geom::scene_compose::set_local_here(Some(true));
        crate::app::NEVER_MOST_3D.with(|c| c.set(true));
        Local
    }
}
impl Drop for Local {
    fn drop(&mut self) {
        creabim_geom::scene_compose::set_local_here(None);
        crate::app::NEVER_MOST_3D.with(|c| c.set(false));
    }
}

/// Does the plan in front show, at the end of the last frame, the drawing
/// of the model shown now (the preview of this frame)?
pub(super) fn plan_is_current(b: &Bench) -> bool {
    let (view, shown) = crate::app::SHOWN_PLAN
        .with(|s| s.borrow().clone())
        .expect("the plan was drawn");
    let rev = b.app.doc.model().drawing_revision();
    match b.app.drawings.get(&view) {
        Some((r, d)) if std::sync::Arc::ptr_eq(d, &shown) => *r == rev,
        // not the one kept: compared item by item (never while timing)
        _ => super::equivalenza::drawn(b) == super::equivalenza::whole(b, b.app.doc.model()),
    }
}

/// The revision the 3D view shows.
fn shown_3d(b: &Bench) -> Option<u64> {
    b.app.geometry_key.as_ref().map(|k| k.0 .0)
}

/// The 3D view as the window updates it in a frame.
fn frame_3d(b: &mut Bench) -> f64 {
    let t = Instant::now();
    b.app.builds.poll();
    drop(b.app.geometry_3d());
    t.elapsed().as_secs_f64() * 1e3
}

/// The end of the app's frame with a 3D view drawn: with P-6 on, the 3D
/// view's pieces for the preview of this frame start on the worker.
fn kick(b: &mut Bench) -> f64 {
    let t = Instant::now();
    if crate::planview::same_frame() {
        b.app.kick_3d_drawn();
    }
    t.elapsed().as_secs_f64() * 1e3
}

struct Run {
    /// Frames, and of them those whose plan shows an earlier preview.
    frames: usize,
    plan_late: usize,
    /// For each frame, how many frames behind the 3D view is.
    lag_3d: Vec<usize>,
    /// The pointer stopped: frames, and ms, until the 3D view shows it.
    still_frames: usize,
    still_ms: f64,
    /// The window's work per frame (CPU), ms: all, and its parts (the
    /// interface, the triangles, the 3D view).
    cpu: Vec<f64>,
    ui: Vec<f64>,
    tess: Vec<f64>,
    d3: Vec<f64>,
}

/// Move `wall` round, `frames` frames paced at `hz`, the 3D view updated
/// after the plan (`plan_first`) or before it, as the areas are laid out.
fn run(model: &creabim_core::Model, hz: f64, plan_first: bool, frames: usize, p6: bool) -> Run {
    let _local = Local::on();
    crate::planview::TEST_SAME_FRAME.with(|t| t.set(Some(p6)));
    let mut b = Bench::new(model.clone());
    b.app.builds.set_context(b.ctx.clone());
    let wall = b
        .app
        .doc
        .model()
        .iter()
        .find(|e| e.name == "GF South")
        .expect("in the project")
        .id;
    let settle = |b: &mut Bench| {
        let t = Instant::now();
        while shown_3d(b) != Some(b.app.doc.model().revision()) {
            frame_3d(b);
            std::thread::sleep(Duration::from_millis(1));
            assert!(t.elapsed().as_secs() < 120, "caught up");
        }
    };
    settle(&mut b);
    up_to_last(&mut b, &[wall], Command::Move, 2, POINTS[1]);
    settle(&mut b);
    let period = Duration::from_secs_f64(1.0 / hz);
    let mut revs: Vec<u64> = vec![];
    let mut out = Run {
        frames,
        plan_late: 0,
        lag_3d: vec![],
        still_frames: 0,
        still_ms: 0.0,
        cpu: vec![],
        ui: vec![],
        tess: vec![],
        d3: vec![],
    };
    let lag = |revs: &[u64], shown: Option<u64>| {
        let k = revs.len() - 1;
        shown
            .and_then(|s| revs.iter().rposition(|r| *r == s))
            .map_or(k + 1, |i| k - i)
    };
    for k in 1..=frames {
        let start = Instant::now();
        let mut d3 = 0.0;
        if !plan_first {
            d3 += frame_3d(&mut b);
        }
        let c = b.hover(POINTS[1] + egui::vec2(k as f32 * 3.0, k as f32 * -1.5));
        if plan_first {
            d3 += frame_3d(&mut b);
        }
        // the end of the app's frame (P-6): the 3D view's pieces started
        d3 += kick(&mut b);
        out.cpu.push(c.ui + c.tess + d3);
        out.ui.push(c.ui);
        out.tess.push(c.tess);
        out.d3.push(d3);
        revs.push(b.app.doc.model().revision());
        if !plan_is_current(&b) {
            out.plan_late += 1;
        }
        out.lag_3d.push(lag(&revs, shown_3d(&b)));
        if let Some(rest) = period.checked_sub(start.elapsed()) {
            std::thread::sleep(rest);
        }
    }
    // the pointer still: frames as the workers wake the window
    let t = Instant::now();
    while shown_3d(&b) != revs.last().copied() {
        let start = Instant::now();
        b.frame(vec![]);
        frame_3d(&mut b);
        kick(&mut b);
        out.still_frames += 1;
        if let Some(rest) = period.checked_sub(start.elapsed()) {
            std::thread::sleep(rest);
        }
        assert!(t.elapsed().as_secs() < 120, "caught up");
    }
    out.still_ms = t.elapsed().as_secs_f64() * 1e3;
    crate::planview::TEST_SAME_FRAME.with(|t| t.set(None));
    out
}

fn median(mut v: Vec<f64>) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

/// P-6, the delay of the drawings behind the pointer: the plan and the 3D
/// view, the 3D view laid out after the plan and before it, at 60 and 165
/// frames a second. `BENCH_P6=casa,8` limits the projects.
#[test]
#[ignore = "measure"]
fn misura_p6_ritardi() {
    let only = std::env::var("BENCH_P6").ok();
    for n in [0usize, 8, 24] {
        if only.as_deref().is_some_and(|o| {
            !o.split(',')
                .any(|w| w == n.to_string() || (n == 0 && w == "casa"))
        }) {
            continue;
        }
        let model = if n == 0 {
            creabim_core::starter::starter_house()
        } else {
            big_bim(n)
        };
        let name = if n == 0 {
            "casa".to_string()
        } else {
            format!("BIM {n}")
        };
        // P-6 off (as before it) and on, in turns
        for hz in [60.0, 165.0] {
            for plan_first in [true, false] {
                for p6 in [false, true] {
                    let r = run(&model, hz, plan_first, 40, p6);
                    let lags: Vec<f64> = r.lag_3d.iter().map(|l| *l as f64).collect();
                    let max = r.lag_3d.iter().copied().max().unwrap_or(0);
                    eprintln!(
                    "BENCH-P6 {name} {hz:.0} Hz, P-6 {}, 3D {}: pianta indietro in {}/{} fotogrammi; \
                     3D indietro mediana {:.0} fotogrammi (massimo {max}); \
                     fermo il mouse, 3D allineato dopo {} fotogrammi, {:.0} ms; \
                     CPU per fotogramma mediana {:.1} ms (interfaccia {:.1}, triangoli {:.1}, \
                     3D {:.1})",
                    if p6 { "acceso" } else { "spento" },
                    if plan_first {
                        "dopo la pianta"
                    } else {
                        "prima della pianta"
                    },
                    r.plan_late,
                    r.frames,
                    median(lags),
                    r.still_frames,
                    r.still_ms,
                    median(r.cpu.clone()),
                    median(r.ui.clone()),
                    median(r.tess.clone()),
                    median(r.d3.clone()),
                );
                }
            }
        }
    }
}

/// P-6 on or off for this thread's frames until dropped.
struct SameFrame;
impl SameFrame {
    fn new(on: bool) -> Self {
        crate::planview::TEST_SAME_FRAME.with(|t| t.set(Some(on)));
        SameFrame
    }
}
impl Drop for SameFrame {
    fn drop(&mut self) {
        crate::planview::TEST_SAME_FRAME.with(|t| t.set(None));
    }
}

/// The plan in front shows, at the end of the last frame, the whole plan
/// of the model shown now, and the preview moved in that frame.
#[track_caller]
fn shows_now(b: &Bench, before: u64, what: &str) -> u64 {
    let now = b.app.doc.model().revision();
    assert_ne!(now, before, "{what}: the preview moved");
    super::equivalenza::drawn_whole(b, what);
    now
}

/// OS-2 corrected (P-6): while a command follows the pointer, a grip is
/// dragged, or a click confirms, the plan shows in each frame the preview
/// of that frame (the pointer where it was read), not of the frame before:
/// a wall of the house (drawn whole), a wall of the layered house, a line
/// beside the house (B-2, made from the fondo), with and without the card
/// (B-5). The same steps with P-6 off show the frame before
/// (`the_plan_follows_the_preview_one_frame_late` keeps that pinned).
#[test]
fn the_plan_shows_the_preview_of_the_frame_the_pointer_moved_in() {
    use super::equivalenza::{scene, Scene};
    let _p6 = SameFrame::new(true);
    for card in [false, true] {
        let _b5 = super::b5::On::new(card);
        for s in [Scene::HouseWall, Scene::LayeredWall, Scene::Line] {
            let what = format!("{s:?}, card {card}");
            let (mut b, ids) = scene(s);
            b.select(&ids);
            let ctx = b.ctx.clone();
            b.app.run_command(&ctx, Command::Move, None);
            b.hover(egui::Pos2::new(540.0, 450.0));
            b.click(POINTS[0]);
            let mut rev = b.app.doc.model().revision();
            for k in 0..6 {
                b.hover(POINTS[0] + egui::vec2(9.0 * k as f32 + 7.0, 4.0 * k as f32 + 3.0));
                rev = shows_now(&b, rev, &format!("{what}, frame {k}"));
            }
            // the click confirms in its frame: the project as confirmed
            let at = POINTS[1];
            b.hover(at);
            b.button(at, egui::PointerButton::Primary, true);
            b.button(at, egui::PointerButton::Primary, false);
            assert!(b.app.plan.modal.is_none(), "{what}: confirmed");
            assert_eq!(
                b.app.doc.model().revision(),
                b.app.doc.confirmed().revision(),
                "{what}: no preview left"
            );
            super::equivalenza::drawn_whole(&b, &format!("{what}, confirmed"));
        }
        // a grip: the wall's middle dragged
        let (mut b, ids) = scene(Scene::HouseWall);
        let wall = ids[0];
        b.select(&[wall]);
        let mid = match &b.app.doc.model().get(wall).unwrap().kind {
            ElementKind::Wall(x) => x.start + (x.end - x.start) * 0.3,
            _ => unreachable!(),
        };
        let at = b.on_screen(mid);
        b.hover(at);
        b.button(at, egui::PointerButton::Primary, true);
        let mut rev = b.app.doc.model().revision();
        for i in 1..6 {
            b.hover(at + egui::vec2(i as f32 * 9.0, i as f32 * 13.0));
            if i == 1 {
                // the drag starts once the pointer has gone far enough
                rev = b.app.doc.model().revision();
                continue;
            }
            rev = shows_now(&b, rev, &format!("grip, card {card}, frame {i}"));
        }
        assert!(b.app.plan.grip.is_some(), "the wall is being dragged");
        b.button(
            at + egui::vec2(54.0, 78.0),
            egui::PointerButton::Primary,
            false,
        );
        super::equivalenza::drawn_whole(&b, &format!("grip, card {card}, let go"));
    }
}

/// The inverse proof, kept as a test: with P-6 off (the switch in the
/// diagnostics) the same steps show the preview of the frame before.
#[test]
fn off_the_plan_shows_the_preview_of_the_frame_before() {
    use super::equivalenza::{scene, Scene};
    let _p6 = SameFrame::new(false);
    let (mut b, ids) = scene(Scene::HouseWall);
    b.select(&ids);
    let ctx = b.ctx.clone();
    b.app.run_command(&ctx, Command::Move, None);
    b.hover(egui::Pos2::new(540.0, 450.0));
    b.click(POINTS[0]);
    for k in 0..3 {
        b.hover(POINTS[0] + egui::vec2(9.0 * k as f32 + 7.0, 4.0 * k as f32 + 3.0));
        assert!(!plan_is_current(&b), "frame {k}: the preview before");
    }
}

/// What a frame paints, the shapes made nothing left out (P-6 leaves the
/// place of the shapes it takes out and puts back empty).
fn painted_shapes(b: &mut Bench, events: Vec<egui::Event>) -> Vec<super::b5::Token> {
    super::b5::painted(b, events)
        .tokens
        .into_iter()
        .filter(|t| {
            !matches!(
                t,
                super::b5::Token::Shape(s) if matches!(s.shape, egui::Shape::Noop)
            )
        })
        .collect()
}

/// P-6 changes when the drawing is taken, not how it is painted: with the
/// pointer still, and while zooming and panning (the view is read before
/// painting either way), every frame paints exactly the same shapes, in
/// the same order, with P-6 on and off; with and without the card (B-5),
/// on light and dark paper, with a selection, a hover and a command
/// waiting for its point.
#[test]
fn still_and_in_zoom_and_pan_the_plan_paints_the_same() {
    use super::equivalenza::{scene, Scene};
    // the steps: each a frame's events, compared frame by frame
    let at = egui::Pos2::new(520.0, 430.0);
    let wheel = |notches: f32| {
        vec![
            egui::Event::PointerMoved(at),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: egui::vec2(0.0, notches),
                modifiers: Default::default(),
                phase: egui::TouchPhase::Move,
            },
        ]
    };
    let mid = |pressed: bool, p: egui::Pos2| egui::Event::PointerButton {
        pos: p,
        button: egui::PointerButton::Middle,
        pressed,
        modifiers: Default::default(),
    };
    let steps: Vec<Vec<egui::Event>> = vec![
        vec![],
        vec![egui::Event::PointerMoved(at)],
        vec![],
        wheel(1.0),
        wheel(3.0),
        wheel(-2.0),
        vec![],
        vec![mid(true, at)],
        vec![egui::Event::PointerMoved(at + egui::vec2(12.0, 5.0))],
        vec![egui::Event::PointerMoved(at + egui::vec2(40.0, 18.0))],
        vec![mid(false, at + egui::vec2(40.0, 18.0))],
        vec![],
        vec![],
    ];
    let run = |p6: bool, card: bool, dark: bool, select: bool, command: bool| {
        let _p6 = SameFrame::new(p6);
        let _b5 = super::b5::On::new(card);
        let (mut b, ids) = scene(Scene::HouseWall);
        if dark {
            b.app.shell.settings.drawing_paper = "dark".into();
        }
        if select {
            b.select(&ids);
        }
        if command {
            b.select(&ids);
            let ctx = b.ctx.clone();
            b.app.run_command(&ctx, Command::Move, None);
        }
        b.frame(vec![]);
        b.frame(vec![]);
        steps
            .iter()
            .map(|e| painted_shapes(&mut b, e.clone()))
            .collect::<Vec<_>>()
    };
    for card in [false, true] {
        for (dark, select, command) in [
            (false, false, false),
            (true, false, false),
            (false, true, false),
            (false, false, true),
        ] {
            let what = format!("card {card}, dark {dark}, selected {select}, command {command}");
            let off = run(false, card, dark, select, command);
            let again = run(false, card, dark, select, command);
            assert!(
                off == again,
                "{what}: two runs paint the same (the test's own check)"
            );
            let on = run(true, card, dark, select, command);
            for (k, (a, z)) in off.iter().zip(&on).enumerate() {
                assert!(
                    a == z,
                    "{what}, step {k}: P-6 on paints otherwise ({} against {} shapes)",
                    z.len(),
                    a.len()
                );
            }
        }
    }
}

/// P-6, the 3D view laid out before the plan: the moment a frame moves
/// the preview, the pieces of that preview start being composed on the
/// worker, at the end of that frame (before, at the 3D view's turn in the
/// next frame). Off, they had not started.
#[test]
fn the_3d_pieces_start_in_the_frame_the_preview_moves() {
    use super::equivalenza::{scene, Scene};
    for on in [false, true] {
        let _p6 = SameFrame::new(on);
        let _local = Local::on();
        let (mut b, ids) = scene(Scene::HouseWall);
        b.app.builds.set_context(b.ctx.clone());
        let settle = |b: &mut Bench| {
            let t = Instant::now();
            while shown_3d(b) != Some(b.app.doc.model().revision()) {
                frame_3d(b);
                std::thread::sleep(Duration::from_millis(1));
                assert!(t.elapsed().as_secs() < 600, "caught up");
            }
        };
        settle(&mut b);
        up_to_last(&mut b, &ids, Command::Move, 2, POINTS[1]);
        settle(&mut b);
        let mut started = vec![];
        for k in 1..6 {
            // the 3D view first, then the plan moves the preview
            frame_3d(&mut b);
            b.hover(POINTS[1] + egui::vec2(k as f32 * 5.0, k as f32 * -2.0));
            kick(&mut b);
            let now = b.app.doc.model().revision();
            let live = b
                .app
                .live3d
                .as_ref()
                .expect("the 3D view follows from its fondo");
            started.push(
                live.job.as_ref().map(|j| j.0) == Some(now)
                    || live.done.as_ref().map(|d| d.0) == Some(now),
            );
            settle(&mut b);
        }
        if on {
            assert!(
                started.iter().all(|s| *s),
                "started at the frame's end: {started:?}"
            );
        } else {
            assert!(
                started.iter().all(|s| !s),
                "off: at the next frame: {started:?}"
            );
        }
    }
}
