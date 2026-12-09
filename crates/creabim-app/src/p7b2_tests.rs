//! P-7 fase B-2 (docs/prestazioni/p7-piano.md, 3.2, 3.4 and B-2): while a
//! command or a grip follows the pointer, the plan in front is made from
//! its drawing as the project was (the fondo), with only what the preview
//! changed drawn again (see `creabim_geom::recompose`), whenever that is
//! the whole plan's drawing; else the whole plan is drawn, as before.
//!
//! Every frame checked here compares the drawing shown with the whole plan
//! of the model shown, built from nothing, item for item and in order
//! (E1, the same check as B-0's); and tells whether it was made from the
//! fondo, so that the tests prove the new path, not the old one.

use super::equivalenza::{drawn_whole, model_shown, whole, Scene};
use super::riferimenti::{clicks_to_finish, POINTS};
use super::*;
use crate::commands::Command;
use creabim_geom::plan::PlanItem;
use creabim_geom::recompose::Whole;

/// How each plan of a preview was drawn since last asked: made from the
/// fondo (`None`), or whole and why.
pub(super) fn taken() -> Vec<Option<Whole>> {
    crate::app::RECOMPOSED.with(|r| std::mem::take(&mut *r.borrow_mut()))
}

/// A test, not a benchmark: the projects keep the reference index's
/// checks on. `Bench::new` turns them off for every test running beside
/// it unless CHECK_ONLY is set (the checks of B-S and of the index read
/// them), as `equivalenza::scene` does.
pub(super) fn checking() {
    CHECK_ONLY.with(|c| c.set(true));
}

/// The starter house and `all` drafted lines; the lines `moved` of them.
fn house_and_lines(all: usize, moved: std::ops::Range<usize>) -> (Bench, Vec<ElementId>) {
    let mut b = Bench::new(creabim_core::starter::starter_house());
    let ids = add_lines(&mut b.app, all);
    (b, ids[moved].to_vec())
}

/// The pointer to `p`, then still a frame (the plan follows a frame
/// late: OS-2), and the drawing shown checked.
pub(super) fn hover_checked(b: &mut Bench, p: egui::Pos2, what: &str) -> Vec<PlanItem> {
    b.hover(p);
    b.frame(vec![]);
    drawn_whole(b, what)
}

/// The labels, tags and notes a plan may move clear of the rest, as
/// they are placed.
fn movable_labels(items: &[PlanItem]) -> Vec<PlanItem> {
    items
        .iter()
        .filter(|i| creabim_geom::declutter::text_box(i, 1.0).is_some_and(|(_, movable)| movable))
        .cloned()
        .collect()
}

/// `c` on the lines `moved` of `all` in the house, as far as its last
/// point, then the pointer moved round: every frame the whole plan, and
/// made from the fondo when `recomposed`; then confirmed (and undone and
/// redone), or given up with Esc.
fn lines_follow(all: usize, moved: std::ops::Range<usize>, c: Command, recomposed: bool) {
    for confirm in [true, false] {
        let what = format!("{} of {all} lines, {c:?}", moved.len());
        let (mut b, ids) = house_and_lines(all, moved.clone());
        let before = b.app.doc.model().clone();
        let stages = clicks_to_finish(c);
        let at = POINTS[stages - 1];
        taken();
        super::equivalenza::up_to_last(&mut b, &ids, c, stages, at);
        for (k, d) in [(23.0, -17.0), (-41.0, 35.0), (66.0, 12.0)]
            .iter()
            .enumerate()
        {
            hover_checked(
                &mut b,
                at + egui::vec2(d.0, d.1),
                &format!("{what}, frame {k}"),
            );
        }
        let ways = taken();
        assert!(!ways.is_empty(), "{what}: the plan drew the preview");
        if recomposed {
            assert!(
                ways.iter().all(Option::is_none),
                "{what}: every plan made from the fondo: {ways:?}"
            );
        }
        if confirm {
            let shown = drawn_whole(&b, &format!("{what}, before the click"));
            b.click(at + egui::vec2(66.0, 12.0));
            assert!(b.app.plan.modal.is_none(), "{what}: confirmed");
            b.frame(vec![]);
            let confirmed = b.app.doc.model().clone();
            assert!(
                shown == whole(&b, &confirmed),
                "{what}: the confirmed project draws what was shown"
            );
            drawn_whole(&b, &format!("{what}, confirmed"));
            let ctx = b.ctx.clone();
            b.app.run_command(&ctx, Command::Undo, None);
            b.frame(vec![]);
            assert!(model_shown(&b) == before, "{what}: undone");
            drawn_whole(&b, &format!("{what}, undone"));
            b.app.run_command(&ctx, Command::Redo, None);
            b.frame(vec![]);
            assert!(model_shown(&b) == confirmed, "{what}: redone");
            drawn_whole(&b, &format!("{what}, redone"));
        } else {
            esc_until_over(&mut b);
            b.frame(vec![]);
            assert!(model_shown(&b) == before, "{what}: Esc, as it was");
            drawn_whole(&b, &format!("{what}, Esc"));
        }
        assert!(b.app.doc.preview_id().is_none(), "{what}: no preview left");
    }
}

/// 1 line of 3, and 160 of 200, in the house: Move, Rotate, Scale made
/// from the fondo; Mirror (which leaves the lines and shows mirrored
/// copies) drawn as it can; all of them the whole plan, frame by frame.
#[test]
fn lines_that_follow_are_drawn_again_alone_into_the_whole_plan() {
    checking();
    for (all, moved) in [(3, 1..2), (200, 20..180)] {
        for c in [Command::Move, Command::Rotate, Command::Scale] {
            lines_follow(all, moved.clone(), c, true);
        }
        lines_follow(all, moved.clone(), Command::Mirror, false);
    }
}

/// A wall of the house and the mixed group (walls, doors, windows,
/// lines): what hangs on the walls and what they trim is drawn otherwise
/// with them, so the whole plan is drawn, as before B-2 (B-3 will draw
/// them alone, if authorised), and it is the whole plan of the model
/// shown.
#[test]
fn walls_with_what_hangs_on_them_draw_the_whole_plan() {
    checking();
    for s in [Scene::HouseWall, Scene::LayeredWall, Scene::HouseMixed] {
        let (mut b, ids) = super::equivalenza::scene(s);
        let stages = clicks_to_finish(Command::Move);
        let at = POINTS[stages - 1];
        taken();
        super::equivalenza::up_to_last(&mut b, &ids, Command::Move, stages, at);
        hover_checked(&mut b, at + egui::vec2(31.0, -22.0), &format!("{s:?}"));
        let ways = taken();
        assert!(
            !ways.is_empty() && ways.iter().all(Option::is_some),
            "{s:?}: the whole plan, every frame: {ways:?}"
        );
        assert!(
            ways.iter().flatten().all(|w| matches!(
                w,
                Whole::Dependents | Whole::Neighbours | Whole::Marks | Whole::Most
            )),
            "{s:?}: for what hangs on them or stands near: {ways:?}"
        );
    }
}

/// A line moved across the house: the labels the plan moves clear of
/// the lines are placed again round it, as the whole plan places them
/// (the passes over the whole drawing run again over the fondo).
#[test]
fn labels_are_placed_again_round_a_line_that_follows() {
    checking();
    let (mut b, ids) = house_and_lines(3, 1..2);
    let before = b.app.doc.model().clone();
    let first = movable_labels(&whole(&b, &before));
    assert!(!first.is_empty(), "the house has labels");
    let (a, z) = match &before.get(ids[0]).unwrap().kind {
        ElementKind::Detail(d) => (d.points[0], d.points[1]),
        _ => unreachable!(),
    };
    let mid = b.on_screen((a + z) * 0.5);
    let stages = clicks_to_finish(Command::Move);
    let base = POINTS[stages - 2];
    super::equivalenza::up_to_last(&mut b, &ids, Command::Move, stages, POINTS[stages - 1]);
    taken();
    let mut moved_labels = 0;
    for l in &first {
        let (bx, _) = creabim_geom::declutter::text_box(l, 1.0).unwrap();
        let on = b.on_screen((bx.lo + bx.hi) * 0.5);
        for d in [egui::vec2(0.0, 0.0), egui::vec2(3.0, 2.0)] {
            let p = base + (on - mid) + d;
            let shown = hover_checked(&mut b, p, &format!("over {l:?}"));
            if movable_labels(&shown) != first {
                moved_labels += 1;
            }
        }
    }
    let ways = taken();
    assert!(
        ways.iter().all(Option::is_none),
        "made from the fondo: {ways:?}"
    );
    assert!(
        moved_labels > 0,
        "somewhere the line moves a label (else this test proves nothing)"
    );
    esc_until_over(&mut b);
}

/// A line's grip dragged, and copies left with Ctrl during Move: made
/// from the fondo (a fondo again after each copy left), the whole plan.
#[test]
fn a_grip_drag_and_ctrl_copies_of_lines() {
    checking();
    let (mut b, ids) = house_and_lines(3, 1..2);
    b.select(&ids);
    let (a, z) = match &b.app.doc.model().get(ids[0]).unwrap().kind {
        ElementKind::Detail(d) => (d.points[0], d.points[1]),
        _ => unreachable!(),
    };
    let at = b.on_screen(a + (z - a) * 0.5);
    b.hover(at);
    taken();
    b.button(at, egui::PointerButton::Primary, true);
    for i in 1..8 {
        hover_checked(
            &mut b,
            at + egui::vec2(i as f32 * 5.0, i as f32 * 3.0),
            &format!("grip, frame {i}"),
        );
    }
    assert!(b.app.plan.grip.is_some(), "the line is being dragged");
    let ways = taken();
    assert!(
        !ways.is_empty() && ways.iter().all(Option::is_none),
        "grip: made from the fondo: {ways:?}"
    );
    let end = at + egui::vec2(40.0, 24.0);
    b.button(end, egui::PointerButton::Primary, false);
    b.frame(vec![]);
    assert!(b.app.plan.grip.is_none(), "released");
    hover_checked(&mut b, end, "grip released");

    // Move with Ctrl: copies follow the pointer, each click leaves one
    let (mut b, ids) = house_and_lines(3, 1..2);
    b.select(&ids);
    let ctx = b.ctx.clone();
    b.app.run_command(&ctx, Command::Move, None);
    let base = egui::Pos2::new(600.0, 500.0);
    b.click(base);
    b.frame_with(vec![], egui::Modifiers::CTRL);
    b.frame_with(vec![], egui::Modifiers::default());
    taken();
    let mut placed = b.app.doc.confirmed().len();
    for (k, d) in [(30.0, 40.0), (70.0, 10.0)].into_iter().enumerate() {
        let p = base + egui::vec2(d.0, d.1);
        hover_checked(&mut b, p, &format!("Ctrl copies, before copy {k}"));
        b.click(p);
        assert!(b.app.plan.modal.is_some(), "copy {k}: Move goes on");
        assert!(
            b.app.doc.confirmed().len() > placed,
            "copy {k}: left in the project"
        );
        placed = b.app.doc.confirmed().len();
        hover_checked(
            &mut b,
            p + egui::vec2(9.0, -7.0),
            &format!("Ctrl copies, after copy {k}"),
        );
    }
    let ways = taken();
    assert!(
        !ways.is_empty() && ways.iter().all(Option::is_none),
        "Ctrl copies: made from the fondo: {ways:?}"
    );
    esc_until_over(&mut b);
    b.frame(vec![]);
    drawn_whole(&b, "Ctrl copies, Esc");
}

/// A line in a larger BIM project (2 copies of the house): made from the
/// fondo, the whole plan.
#[test]
fn in_a_larger_project_a_line_is_drawn_again_alone() {
    checking();
    let mut b = Bench::new(big_bim(2));
    let ids = add_lines(&mut b.app, 1);
    let stages = clicks_to_finish(Command::Move);
    taken();
    super::equivalenza::up_to_last(&mut b, &ids, Command::Move, stages, POINTS[stages - 1]);
    for (k, d) in [(23.0, -17.0), (-41.0, 35.0)].iter().enumerate() {
        hover_checked(
            &mut b,
            POINTS[1] + egui::vec2(d.0, d.1),
            &format!("BIM 2, frame {k}"),
        );
    }
    let ways = taken();
    assert!(
        !ways.is_empty() && ways.iter().all(Option::is_none),
        "BIM 2: made from the fondo: {ways:?}"
    );
}

/// With the switch "pianta intera" (as before B-2) the plan is drawn
/// whole, and still is the whole plan.
#[test]
fn the_switch_draws_the_whole_plan_as_before() {
    checking();
    crate::app::TEST_WHOLE_PLANS.with(|c| c.set(Some(true)));
    let (mut b, ids) = house_and_lines(3, 1..2);
    let stages = clicks_to_finish(Command::Move);
    taken();
    super::equivalenza::up_to_last(&mut b, &ids, Command::Move, stages, POINTS[stages - 1]);
    hover_checked(
        &mut b,
        POINTS[stages - 1] + egui::vec2(20.0, 9.0),
        "switch on",
    );
    assert!(taken().is_empty(), "nothing made from a fondo");
    crate::app::TEST_WHOLE_PLANS.with(|c| c.set(None));
}

/// OS-2 (docs/prestazioni/p7-piano.md) checked with B-2: made from the
/// fondo, the plan still shows the preview of the frame before while the
/// pointer moves (the drawing is taken before the command follows the
/// pointer in the same frame), and the one of now a frame later, as
/// `the_plan_follows_the_preview_one_frame_late` pins it for a wall drawn
/// whole. B-2 does not change it: it makes the frame shorter. P-6
/// corrects it (OS-2); this stays as the behaviour with P-6's switch off.
#[test]
fn made_from_the_fondo_the_plan_still_follows_a_frame_late() {
    crate::planview::TEST_SAME_FRAME.with(|t| t.set(Some(false)));
    checking();
    let (mut b, ids) = house_and_lines(3, 1..2);
    b.select(&ids);
    let ctx = b.ctx.clone();
    b.app.run_command(&ctx, Command::Move, None);
    b.hover(egui::Pos2::new(540.0, 450.0));
    b.click(POINTS[0]);
    b.hover(POINTS[0] + egui::vec2(5.0, 5.0));
    taken();
    let mut prev = model_shown(&b);
    for p in [egui::Pos2::new(651.0, 524.0), POINTS[1]] {
        b.hover(p);
        let now = model_shown(&b);
        assert!(now.revision() != prev.revision(), "the preview moved");
        let shown = super::equivalenza::drawn(&b);
        assert!(
            shown == whole(&b, &prev),
            "the frame shows the preview before"
        );
        assert!(shown != whole(&b, &now), "not yet the one of now");
        prev = now;
    }
    b.frame(vec![]);
    assert!(
        super::equivalenza::drawn(&b) == whole(&b, &prev),
        "a frame later, the one of now"
    );
    let ways = taken();
    assert!(
        !ways.is_empty() && ways.iter().all(Option::is_none),
        "made from the fondo: {ways:?}"
    );
    esc_until_over(&mut b);
    crate::planview::TEST_SAME_FRAME.with(|t| t.set(None));
}

/// One run measured by [`bench_p7_b2_turns`].
pub(super) struct Run {
    /// From the command given to the first frame with the preview in
    /// place (the fondo drawn there), in ms.
    pub(super) start: f64,
    /// Each frame following the pointer, in ms.
    pub(super) frames: Vec<f64>,
    /// The click that confirms (or leaves a copy, or lets go of the grip)
    /// and the frame after it, in ms.
    pub(super) confirm: f64,
    pub(super) elements: usize,
    /// Plans made from the fondo, and drawn whole.
    pub(super) fondo: usize,
    pub(super) whole: usize,
}

pub(super) fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

/// The pointer round `at`, frame `k` of a run.
pub(super) fn round_about(at: egui::Pos2, k: usize) -> egui::Pos2 {
    let a = k as f32 * 0.37;
    at + egui::vec2(30.0 * a.cos() + (k % 7) as f32, 22.0 * a.sin())
}

/// The frames of a run, the frame times with the 3D view's snaps when
/// [`WITH_3D`] is set; then (not timed) the drawing shown checked against
/// the whole plan.
pub(super) fn follow(b: &mut Bench, at: egui::Pos2, frames: usize, what: &str) -> Vec<f64> {
    let f = (0..frames)
        .map(|k| {
            let c = hover_with_3d(b, round_about(at, k));
            c.ui + c.tess
        })
        .collect();
    b.frame(vec![]);
    drawn_whole(b, what);
    f
}

pub(super) fn done(b: &mut Bench, what: &str, start: f64, frames: Vec<f64>, confirm: f64) -> Run {
    drawn_whole(b, &format!("{what}, confirmed"));
    let ways = taken();
    Run {
        start,
        frames,
        confirm,
        elements: b.elements(),
        fondo: ways.iter().filter(|w| w.is_none()).count(),
        whole: ways.iter().filter(|w| w.is_some()).count(),
    }
}

/// `c` on `ids` up to its last point, `frames` frames round it, then the
/// last click.
pub(super) fn run_command(
    mut b: Bench,
    ids: &[ElementId],
    c: Command,
    frames: usize,
    what: &str,
) -> Run {
    b.app.plan.snap.on = true;
    // Offset starts as the pointer comes into the plan (as in bench_edit)
    let offset = c == Command::Offset;
    let stages = if offset { 1 } else { clicks_to_finish(c) };
    let at = if offset {
        egui::Pos2::new(612.0, 507.0)
    } else {
        POINTS[stages - 1]
    };
    taken();
    let t = Instant::now();
    b.select(ids);
    let ctx = b.ctx.clone();
    b.app.run_command(&ctx, c, None);
    if offset {
        b.hover(egui::Pos2::new(540.0, 450.0));
    } else {
        b.hover(egui::Pos2::new(540.0, 450.0));
        for p in &POINTS[..stages - 1] {
            super::riferimenti::stage_click(&mut b, *p);
        }
    }
    b.hover(at);
    let start = ms(t);
    let f = follow(&mut b, at, frames, what);
    assert!(b.app.plan.modal.is_some(), "{what}: still going");
    let end = round_about(at, frames);
    let t = Instant::now();
    b.click(end);
    b.frame(vec![]);
    let confirm = ms(t);
    assert!(b.app.plan.modal.is_none(), "{what}: confirmed");
    done(&mut b, what, start, f, confirm)
}

/// A line's grip dragged.
fn run_grip(mut b: Bench, id: ElementId, frames: usize, what: &str) -> Run {
    b.app.plan.snap.on = true;
    b.select(&[id]);
    let (a, z) = match &b.app.doc.model().get(id).unwrap().kind {
        ElementKind::Detail(d) => (d.points[0], d.points[1]),
        _ => unreachable!(),
    };
    let at = b.on_screen(a + (z - a) * 0.5);
    b.hover(at);
    taken();
    let t = Instant::now();
    b.button(at, egui::PointerButton::Primary, true);
    b.hover(at + egui::vec2(12.0, 9.0));
    b.hover(at + egui::vec2(20.0, 15.0));
    let start = ms(t);
    assert!(b.app.plan.grip.is_some(), "{what}: dragging");
    let f = follow(&mut b, at + egui::vec2(40.0, 30.0), frames, what);
    let end = round_about(at + egui::vec2(40.0, 30.0), frames);
    let t = Instant::now();
    b.button(end, egui::PointerButton::Primary, false);
    b.frame(vec![]);
    let confirm = ms(t);
    assert!(b.app.plan.grip.is_none(), "{what}: let go");
    done(&mut b, what, start, f, confirm)
}

/// Move with Ctrl: the frames before a copy is left, the click that
/// leaves it (and the frame after, the next fondo drawn).
pub(super) fn run_ctrl(mut b: Bench, ids: &[ElementId], frames: usize, what: &str) -> Run {
    b.app.plan.snap.on = true;
    taken();
    let t = Instant::now();
    b.select(ids);
    let ctx = b.ctx.clone();
    b.app.run_command(&ctx, Command::Move, None);
    let base = egui::Pos2::new(600.0, 500.0);
    b.click(base);
    b.frame_with(vec![], egui::Modifiers::CTRL);
    b.frame_with(vec![], egui::Modifiers::default());
    let at = base + egui::vec2(40.0, 30.0);
    b.hover(at);
    let start = ms(t);
    let f = follow(&mut b, at, frames, what);
    let before = b.app.doc.confirmed().len();
    let t = Instant::now();
    b.click(round_about(at, frames));
    b.frame(vec![]);
    let confirm = ms(t);
    assert!(b.app.doc.confirmed().len() > before, "{what}: a copy left");
    assert!(b.app.plan.modal.is_some(), "{what}: Move goes on");
    let r = done(&mut b, what, start, f, confirm);
    esc_until_over(&mut b);
    r
}

/// P-7 B-2 before and after in the same program, taking turns, two
/// rounds: the whole plan at every frame (as before B-2, the switch
/// "pianta intera") and B-2. For each case: the cost of starting (up to
/// the first frame with the preview, the fondo drawn there), of a frame
/// following the pointer, and of the confirming click; and how the plans
/// were drawn. Every run is checked against the whole plan, not timed.
#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_p7_b2_turns() {
    use crate::app::diagui::BimSet;
    // read once: some helpers set CHECK_ONLY on the way
    let check = CHECK_ONLY.with(|c| c.get());
    let frames = if check { 2 } else { 30 };
    // B2_CASI: only the cases whose name holds it; B2_GIRI: rounds (2)
    let only = std::env::var("B2_CASI").unwrap_or_default();
    let rounds: usize = std::env::var("B2_GIRI")
        .ok()
        .and_then(|r| r.parse().ok())
        .unwrap_or(2);
    type Case = (String, Box<dyn Fn() -> Run>);
    let mut cases: Vec<Case> = vec![];
    let lines = |all: usize, moved: std::ops::Range<usize>, c: Command| -> Box<dyn Fn() -> Run> {
        Box::new(move || {
            let (b, ids) = house_and_lines(all, moved.clone());
            run_command(b, &ids, c, frames, &format!("{c:?}"))
        })
    };
    for (n, all) in [
        (1, 10000),
        (160, 10000),
        (640, 10000),
        (1000, 10000),
        (10000, 10000),
    ] {
        cases.push((
            format!(
                "Sposta {n} {} su {all}",
                if n == 1 { "linea" } else { "linee" }
            ),
            lines(all, 0..n, Command::Move),
        ));
    }
    for (name, c) in [
        ("Ruota", Command::Rotate),
        ("Scala", Command::Scale),
        ("Specchia", Command::Mirror),
        ("Offset", Command::Offset),
    ] {
        // drafted lines are not offset (walls, beams, slabs... are)
        if c == Command::Offset {
            continue;
        }
        cases.push((format!("{name} 1 linea su 10000"), lines(10000, 0..1, c)));
        cases.push((
            format!("{name} 1000 linee su 10000"),
            lines(10000, 0..1000, c),
        ));
    }
    cases.push((
        "Maniglia 1 linea su 10000".into(),
        Box::new(move || {
            // the 10,000 lines are short and close: a line of its own,
            // long enough to take by its middle
            let (mut b, _) = house_and_lines(10000, 0..1);
            let v = b.app.active_view.unwrap();
            let e = Element::new(
                "Grip line",
                ElementKind::Detail(creabim_core::DetailItem::new(
                    v,
                    creabim_core::DetailKind::draft(creabim_core::DraftShape::Line),
                    vec![DVec2::new(2.0, -4.0), DVec2::new(6.0, -4.0)],
                )),
            );
            let id = e.id;
            b.app
                .doc
                .commit(Transaction::new("grip line").insert(e))
                .unwrap();
            run_grip(b, id, frames, "grip")
        }),
    ));
    cases.push((
        "Sposta con Ctrl (copie) 1 linea su 10000".into(),
        Box::new(move || {
            let (b, ids) = house_and_lines(10000, 0..1);
            run_ctrl(b, &ids, frames, "Ctrl")
        }),
    ));
    let house = |set: Option<BimSet>, layered: bool| -> Box<dyn Fn() -> Run> {
        Box::new(move || {
            let mut b = Bench::new(if layered {
                creabim_core::sample::layered_house()
            } else {
                creabim_core::starter::starter_house()
            });
            let ids = match set {
                Some(s) => {
                    assert!(b.app.select_test_bim(s) > 0);
                    b.app.selection.all()
                }
                None => {
                    let w = b
                        .app
                        .doc
                        .model()
                        .iter()
                        .find(|e| e.name == "GF South")
                        .unwrap()
                        .id;
                    vec![w]
                }
            };
            run_command(b, &ids, Command::Move, frames, "house")
        })
    };
    cases.push(("Sposta 1 muro (casa)".into(), house(None, false)));
    cases.push((
        "Offset 1 muro (casa)".into(),
        Box::new(move || {
            let b = Bench::new(creabim_core::starter::starter_house());
            let w = b
                .app
                .doc
                .model()
                .iter()
                .find(|e| e.name == "GF South")
                .unwrap()
                .id;
            run_command(b, &[w], Command::Offset, frames, "Offset wall")
        }),
    ));
    cases.push((
        "Sposta muri con aperture (casa)".into(),
        house(Some(BimSet::WallsOpenings), false),
    ));
    cases.push((
        "Sposta 1 muro multistrato".into(),
        Box::new(move || {
            let mut b = Bench::new(creabim_core::sample::layered_house());
            assert!(b.app.select_test_bim(BimSet::Walls) > 0);
            let w = b.app.selection.all()[0];
            run_command(b, &[w], Command::Move, frames, "layered")
        }),
    ));
    cases.push((
        "Sposta gruppo misto (casa)".into(),
        house(Some(BimSet::Mixed), false),
    ));
    for copies in [8, 16, 24] {
        cases.push((
            format!("BIM {copies} copie: 1 linea"),
            Box::new(move || {
                let mut b = Bench::new(big_bim(copies));
                let ids = add_lines(&mut b.app, 1);
                run_command(b, &ids, Command::Move, frames, "BIM line")
            }),
        ));
        cases.push((
            format!("BIM {copies} copie: 1 muro"),
            Box::new(move || {
                let mut b = Bench::new(big_bim(copies));
                let walls = bim(&mut b, BimSet::Walls);
                run_command(b, &walls[..1], Command::Move, frames, "BIM wall")
            }),
        ));
    }
    let three: Vec<usize> = cases
        .iter()
        .enumerate()
        .filter(|(_, (n, _))| {
            n == "Sposta 1 linea su 10000"
                || n == "BIM 8 copie: 1 linea"
                || n == "BIM 8 copie: 1 muro"
        })
        .map(|(i, _)| i)
        .collect();
    let mut order: Vec<(usize, bool)> = (0..cases.len()).map(|i| (i, false)).collect();
    order.extend(three.iter().map(|i| (*i, true)));
    order.retain(|(i, _)| cases[*i].0.contains(&only));
    for round in 1..=rounds {
        for (i, with_3d) in &order {
            for whole in [true, false] {
                crate::app::TEST_WHOLE_PLANS.with(|c| c.set(Some(whole)));
                WITH_3D.with(|w| w.set(*with_3d));
                let r = (cases[*i].1)();
                println!(
                    "B2 giro {round} | {:<42} | {:<20} | {} | elementi {:6} | inizio {:8.1} ms | fotogramma mediana {:7.2} p95 {:7.2} ms | conferma {:8.1} ms | piante: dal fondo {}, intere {}",
                    cases[*i].0,
                    if *with_3d { "con vista 3D accanto" } else { "pianta sola" },
                    if whole { "prima (intera)" } else { "B-2           " },
                    r.elements,
                    r.start,
                    quantile(&r.frames, 0.5),
                    quantile(&r.frames, 0.95),
                    r.confirm,
                    r.fondo,
                    r.whole
                );
            }
        }
        if check {
            break;
        }
    }
    crate::app::TEST_WHOLE_PLANS.with(|c| c.set(None));
    WITH_3D.with(|w| w.set(false));
}
