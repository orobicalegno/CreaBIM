//! P-6 (docs/prestazioni/p6-risultati.md): how far behind the pointer the
//! drawings are. A frame takes the pointer where it is; the plan and the
//! 3D view show, at the end of it, the preview of some frame: this one, or
//! one before. Measured in frames, and in time at a given frame rate, while
//! the pointer moves and once it stops.

use super::riferimenti::POINTS;
use super::*;
use crate::commands::Command;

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
