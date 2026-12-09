//! P-7 fase B-S (docs/prestazioni/p7-piano.md, 3.6 and 5.2): while a
//! command or a drag follows the pointer, the snaps gathered before are
//! kept; what changed in the model since and is drawn otherwise (the
//! walls that follow, the doors in them) snaps only where it did not
//! move with the pointer (D6), never where it was; what is only drawn
//! otherwise (a wall trimmed) snaps as gathered (D1). DF-4
//! (docs/difetti-prioritari.md): no snap left where a joined wall was.
//!
//! The snaps in use are compared with the same gathered afresh (see
//! [`expected`]), the same elements left out: they must hold the same
//! points and edges (S2, S3), in the plan and in the 3D view, frame by
//! frame.

use super::equivalenza::{refused, scene, up_to_last, Scene};
use super::riferimenti::{clicks_to_finish, stage_click, POINTS};
use super::*;
use crate::commands::Command;
use creabim_geom::plan::PlanItem;

/// The first few points and edges one list has and the other not.
fn difference<T: PartialEq + std::fmt::Debug>(a: &[T], b: &[T]) -> String {
    let only = |x: &[T], y: &[T]| -> Vec<String> {
        x.iter()
            .filter(|i| !y.contains(i))
            .take(4)
            .map(|i| format!("{i:?}"))
            .collect()
    };
    format!(
        "{} against {}; only in use: {:?}; only afresh: {:?}",
        a.len(),
        b.len(),
        only(a, b),
        only(b, a)
    )
}

/// What `now` should hold, `fresh` the same gathered afresh as
/// gathered, with what changed in the model since as shown now (see
/// `planview::snaps_and_fresh`): what both hold. Of what moved with the
/// pointer (D6), neither where it was nor where it is now; what changed
/// in the model and did not move, as it is; what is only drawn otherwise
/// (a wall trimmed by one moved onto it), as gathered.
#[allow(clippy::type_complexity)]
fn expected(
    now: &crate::snaps::Snapper,
    fresh: &crate::snaps::Snapper,
) -> (Vec<([i64; 3], String)>, Vec<([i64; 3], [i64; 3], String)>) {
    let ((gp, gs), _) = now.live_as_gathered();
    let (fp, fs) = fresh.live();
    (
        fp.into_iter()
            .filter(|p| gp.binary_search(p).is_ok())
            .collect(),
        fs.into_iter()
            .filter(|s| gs.binary_search(s).is_ok())
            .collect(),
    )
}

/// S2, S3 in the plan: the snaps the plan uses hold what they should
/// (see [`expected`]), no more and no less.
fn plan_snaps_as_fresh(b: &mut Bench, what: &str) {
    let view = b.app.active_view.unwrap();
    let (now, fresh) =
        crate::planview::snaps_and_fresh(&mut b.app.plan, view).expect("the plan has snaps");
    let ((p, s), (fp, fs)) = (now.live(), expected(&now, &fresh));
    if p != fp {
        for q in p.iter().filter(|q| !fp.contains(q)).take(3) {
            eprintln!("{what}: {:?} {:#?}", q, now.explain(q.0));
            eprintln!("  afresh: {:#?}", fresh.explain(q.0));
            let shown = shown_items(b);
            let near: Vec<_> = shown
                .iter()
                .filter(|i| {
                    i.bounds().is_some_and(|(lo, hi)| {
                        let (x, y) = (q.0[0] as f64 * 1e-6, q.0[1] as f64 * 1e-6);
                        lo.x - 1e-6 <= x && x <= hi.x + 1e-6 && lo.y - 1e-6 <= y && y <= hi.y + 1e-6
                    })
                })
                .map(|i| format!("{:?}", i.id()))
                .collect();
            eprintln!("  drawn there: {near:?}");
        }
    }
    if p != fp {
        let (g, _) = now.live_as_gathered();
        for q in fp.iter().filter(|q| !p.contains(q)).take(2) {
            eprintln!("{what}: only afresh {:?}", q);
            eprintln!("  afresh: {:#?}", fresh.explain(q.0));
            eprintln!("  in use: {:#?}", now.explain(q.0));
            eprintln!("  gathered has it: {}", g.0.contains(q));
        }
    }
    assert!(p == fp, "{what}: plan, points: {}", difference(&p, &fp));
    assert!(s == fs, "{what}: plan, edges: {}", difference(&s, &fs));
}

/// What the app leaves out of the 3D view's snaps during a command in a
/// plan: as in the frame (`App::frame_body`).
fn exclude_3d(b: &Bench) -> Vec<ElementId> {
    b.app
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
        })
}

/// The 3D view beside the plan, brought up to date as the app does at
/// each frame: the scene of what is shown (as the worker gives it), then
/// its snaps.
fn frame_3d(b: &mut Bench) {
    b.app.scene = (*creabim_geom::shared_scene(b.app.doc.model())).clone();
    b.app.geometry_gen += 1;
    let exclude = exclude_3d(b);
    b.app.refresh_snaps_3d(&exclude);
}

/// S2, S3 in the 3D view: as [`plan_snaps_as_fresh`].
fn snaps_3d_as_fresh(b: &mut Bench, what: &str) {
    let (now, fresh) = b.app.snaps_3d_and_fresh().expect("the 3D view has snaps");
    let ((p, s), (fp, fs)) = (now.live(), expected(&now, &fresh));
    assert!(p == fp, "{what}: 3D, points: {}", difference(&p, &fp));
    assert!(s == fs, "{what}: 3D, edges: {}", difference(&s, &fs));
}

/// A frame of the plan with the 3D view beside it, both checked.
fn hover_both(b: &mut Bench, at: egui::Pos2, what: &str) {
    hover_checked(b, at, what, true);
}

/// A frame of the plan, checked, and of the 3D view beside it when
/// `with_3d` (each frame builds the 3D scene: long in a test build).
fn hover_checked(b: &mut Bench, at: egui::Pos2, what: &str, with_3d: bool) {
    b.hover(at);
    still_checked(b, what, with_3d);
}

/// The frame after, the pointer still: checked as [`hover_checked`].
fn still_checked(b: &mut Bench, what: &str, with_3d: bool) {
    if with_3d {
        frame_3d(b);
        snaps_3d_as_fresh(b, what);
    }
    plan_snaps_as_fresh(b, what);
}

/// The drawing the plan was last drawn from.
fn shown_items(b: &Bench) -> Vec<PlanItem> {
    let (view, d) = crate::app::SHOWN_PLAN
        .with(|s| s.borrow().clone())
        .expect("the plan was drawn");
    assert_eq!(Some(view), b.app.active_view, "the plan in front");
    d.items.clone()
}

/// The corners and ends `items` draws, of `id` only when given.
fn corners(items: &[PlanItem], id: Option<ElementId>) -> Vec<DVec2> {
    let mut out = vec![];
    for it in items.iter().filter(|i| id.is_none_or(|id| i.id() == id)) {
        match it {
            PlanItem::Polygon { points, .. } => out.extend(points.iter().copied()),
            PlanItem::Line { a, b, .. } => out.extend([*a, *b]),
            _ => {}
        }
    }
    out
}

/// DF-4: during Move of a wall of the house, a wall joined to it follows
/// (it grows or shrinks to stay joined). No snap is left where its
/// corners were before the move; what moves with the pointer is left out
/// (D6); the snaps in use are those expected.
#[test]
fn df4_no_snap_is_left_where_the_walls_that_follow_were() {
    let wall_of = |b: &Bench, id: ElementId| match &b.app.doc.model().get(id).unwrap().kind {
        ElementKind::Wall(w) => (w.start, w.end),
        _ => unreachable!(),
    };
    let (mut b, wall) = house_and_wall();
    let view = b.app.active_view.unwrap();
    let (a0, e0) = wall_of(&b, wall);
    // a wall joined at one of its ends, and which end
    let (other, at_start) = b
        .app
        .doc
        .model()
        .iter()
        .filter(|e| e.id != wall)
        .find_map(|e| match &e.kind {
            ElementKind::Wall(w) => [a0, e0].into_iter().find_map(|p| {
                if w.start.distance(p) < 1e-6 {
                    Some((e.id, true))
                } else if w.end.distance(p) < 1e-6 {
                    Some((e.id, false))
                } else {
                    None
                }
            }),
            _ => None,
        })
        .expect("a wall joined at an end");
    b.hover(egui::Pos2::new(540.0, 450.0));
    let before = shown_items(&b);
    let ctx = b.ctx.clone();
    b.select(&[wall]);
    b.app.run_command(&ctx, Command::Move, None);
    let base = b.on_screen(a0) + egui::vec2(40.0, 40.0);
    b.hover(base + egui::vec2(-10.0, 0.0));
    b.click(base);
    // the wall moved across its length, by 60 points: the joined wall
    // grows or shrinks
    let way = (e0 - a0).perp().normalize();
    let target = base + egui::vec2(way.x as f32, -way.y as f32) * 60.0;
    b.hover(target + egui::vec2(-3.0, 0.0));
    b.hover(target);
    b.frame(vec![]);
    assert!(b.app.diag_doing().following, "the wall follows the pointer");
    let (s1, t1) = wall_of(&b, other);
    let now_end = if at_start { s1 } else { t1 };
    let was_end = if at_start { a0 } else { e0 };
    let was_end = [a0, e0]
        .into_iter()
        .min_by(|p, q| p.distance(was_end).total_cmp(&q.distance(was_end)))
        .unwrap();
    assert!(
        now_end.distance(was_end) > 0.5,
        "the joined wall followed ({was_end:?} → {now_end:?})"
    );
    let shown = shown_items(&b);
    // its corners before that are no corner of anything drawn now
    let everything_now = corners(&shown, None);
    let gone: Vec<DVec2> = corners(&before, Some(other))
        .into_iter()
        .filter(|p| everything_now.iter().all(|q| q.distance(*p) > 1e-6))
        .collect();
    assert!(!gone.is_empty(), "some corner of the joined wall moved");
    let (points, _) = b.app.plan.snaps_of(view).expect("snaps").live();
    let at = |p: DVec2| [(p.x * 1e6).round() as i64, (p.y * 1e6).round() as i64];
    for p in &gone {
        assert!(
            !points
                .iter()
                .any(|(q, _)| (q[0] - at(*p)[0]).abs() <= 1 && (q[1] - at(*p)[1]).abs() <= 1),
            "a snap is left where the joined wall was drawn: {p:?}"
        );
    }
    // what the user sees: the pointer brought onto where a corner was (the
    // wall moves with it, and the joined wall with it), no marker there
    let old = gone
        .iter()
        .copied()
        .min_by(|p, q| p.distance(was_end).total_cmp(&q.distance(was_end)))
        .unwrap();
    let on = b.on_screen(old);
    b.hover(on + egui::vec2(-12.0, 0.0));
    b.hover(on + egui::vec2(1.0, 1.0));
    let mark = crate::snaps::last_mark();
    assert!(
        mark.is_none_or(|m| m.distance(on) > 0.5),
        "a marker where the joined wall's corner was: at {:?}, the corner was at {old:?}",
        mark.map(|m| b.in_model(m))
    );
    plan_snaps_as_fresh(&mut b, "DF-4");
    esc_until_over(&mut b);
    plan_snaps_as_fresh(&mut b, "DF-4, after Esc");
}

/// S2, S3: Move, Rotate, Scale, Mirror and Offset on walls (single and
/// layered, with what is joined to them), a mixed group (walls, doors,
/// windows, lines) and a line: at every frame while following, the snaps
/// of the plan and of the 3D view beside it are those of what is shown;
/// so after the click that confirms, and after Esc.
#[test]
fn while_following_the_snaps_are_those_of_what_is_shown() {
    let commands = [
        Command::Move,
        Command::Rotate,
        Command::Scale,
        Command::Mirror,
        Command::Offset,
    ];
    for s in [
        Scene::HouseWall,
        Scene::LayeredWall,
        Scene::HouseMixed,
        Scene::Line,
    ] {
        for c in commands {
            if refused(s, c) || (c == Command::Offset && !matches!(s, Scene::HouseWall)) {
                continue;
            }
            let stages = clicks_to_finish(c);
            // the 3D view checked with Move and Rotate (the same snaps,
            // what moves told apart the same way, for every command)
            let three = matches!(c, Command::Move | Command::Rotate);
            for confirm in [true, false] {
                let what = format!("{s:?}, {c:?}");
                let (mut b, ids) = scene(s);
                if three {
                    frame_3d(&mut b);
                }
                let at = POINTS[stages - 1];
                up_to_last(&mut b, &ids, c, stages, at);
                still_checked(&mut b, &format!("{what}, following"), three);
                for (k, d) in [(31.0, -17.0), (-44.0, 29.0), (12.0, 52.0)]
                    .into_iter()
                    .enumerate()
                {
                    let p = at + egui::vec2(d.0, d.1);
                    hover_checked(&mut b, p, &format!("{what}, frame {k}"), three);
                    b.frame(vec![]);
                    still_checked(&mut b, &format!("{what}, frame {k}, still"), three);
                }
                if confirm {
                    stage_click(&mut b, at);
                    if c == Command::Offset {
                        // Offset leaves a copy and goes on: Esc ends it
                        esc_until_over(&mut b);
                    }
                    assert!(b.app.plan.modal.is_none(), "{what}: over");
                    hover_checked(&mut b, at, &format!("{what}, confirmed"), three);
                    let ctx = b.ctx.clone();
                    b.app.run_command(&ctx, Command::Undo, None);
                    hover_checked(&mut b, at, &format!("{what}, undone"), three);
                    b.app.run_command(&ctx, Command::Redo, None);
                    hover_checked(&mut b, at, &format!("{what}, redone"), three);
                } else {
                    esc_until_over(&mut b);
                    hover_checked(&mut b, at, &format!("{what}, Esc"), three);
                }
            }
        }
    }
}

/// S2, S3 for a grip dragged in the plan (a wall's middle: the walls
/// joined to it follow), and the copies Ctrl leaves during Move.
#[test]
fn a_grip_drag_and_ctrl_copies_snap_to_what_is_shown() {
    let (mut b, wall) = house_and_wall();
    frame_3d(&mut b);
    b.select(&[wall]);
    let mid = match &b.app.doc.model().get(wall).unwrap().kind {
        ElementKind::Wall(x) => x.start + (x.end - x.start) * 0.3,
        _ => unreachable!(),
    };
    let at = b.on_screen(mid);
    b.hover(at);
    b.button(at, egui::PointerButton::Primary, true);
    for i in 1..8 {
        hover_both(
            &mut b,
            at + egui::vec2(i as f32 * 4.0, i as f32 * 2.0),
            &format!("grip, frame {i}"),
        );
    }
    assert!(b.app.plan.grip.is_some(), "the wall is being dragged");
    let end = at + egui::vec2(28.0, 14.0);
    b.button(end, egui::PointerButton::Primary, false);
    b.frame(vec![]);
    assert!(b.app.plan.grip.is_none(), "released");
    hover_both(&mut b, end, "grip released");

    // Ctrl during Move: a copy left at each click
    let (mut b, wall) = house_and_wall();
    frame_3d(&mut b);
    b.select(&[wall]);
    let ctx = b.ctx.clone();
    b.app.run_command(&ctx, Command::Move, None);
    let base = egui::Pos2::new(600.0, 500.0);
    b.click(base);
    b.frame(vec![key(egui::Key::Escape)]);
    b.app.run_command(&ctx, Command::Move, None);
    b.click(base);
    let ctrl = |b: &mut Bench, p: egui::Pos2| {
        let e = |pressed| egui::Event::PointerButton {
            pos: p,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::CTRL,
        };
        b.frame(vec![egui::Event::PointerMoved(p), e(true)]);
        b.frame(vec![e(false)]);
        b.frame(vec![]);
    };
    for (k, d) in [(30.0, 40.0), (70.0, 10.0)].into_iter().enumerate() {
        let p = base + egui::vec2(d.0, d.1);
        hover_both(&mut b, p, &format!("Ctrl copies, before copy {k}"));
        ctrl(&mut b, p);
        hover_both(
            &mut b,
            p + egui::vec2(9.0, -7.0),
            &format!("Ctrl copies, after copy {k}"),
        );
    }
    esc_until_over(&mut b);
    hover_both(&mut b, base, "Ctrl copies, Esc");
}

/// While a command follows the pointer, nothing is gathered whole again
/// at each move, in the plan or in the 3D view beside it (they were in
/// 3D: 50-350 ms a frame); once confirmed, they are gathered once.
#[test]
fn while_following_the_snaps_are_not_gathered_again_whole() {
    for (s, c) in [
        (Scene::HouseWall, Command::Move),
        (Scene::LayeredWall, Command::Rotate),
        (Scene::HouseMixed, Command::Move),
    ] {
        let (mut b, ids) = scene(s);
        frame_3d(&mut b);
        let stages = clicks_to_finish(c);
        let at = POINTS[stages - 1];
        up_to_last(&mut b, &ids, c, stages, at);
        frame_3d(&mut b);
        let builds = || {
            (
                crate::planview::SNAP_BUILDS.with(|n| n.get()),
                crate::app::SNAP_BUILDS_3D.with(|n| n.get()),
            )
        };
        let was = builds();
        for k in 0..8 {
            b.hover(at + egui::vec2(k as f32 * 7.0, k as f32 * -5.0));
            frame_3d(&mut b);
        }
        assert_eq!(
            builds(),
            was,
            "{s:?}, {c:?}: gathered whole while following (plan, 3D)"
        );
        snaps_3d_as_fresh(&mut b, &format!("{s:?}, {c:?}, after 8 frames"));
        stage_click(&mut b, at + egui::vec2(49.0, -35.0));
        assert!(b.app.plan.modal.is_none(), "{s:?}, {c:?}: confirmed");
        b.hover(at);
        frame_3d(&mut b);
        let after = builds();
        assert!(
            after.0 > was.0 && after.1 > was.1,
            "{s:?}, {c:?}: gathered once confirmed ({was:?} → {after:?})"
        );
        plan_snaps_as_fresh(&mut b, &format!("{s:?}, {c:?}, confirmed"));
        snaps_3d_as_fresh(&mut b, &format!("{s:?}, {c:?}, confirmed"));
    }
}

/// S4: F3 during Move with the 3D view beside the plan: off, no snap in
/// either; on again, at once those of what is shown.
#[test]
fn f3_during_move_with_the_3d_view() {
    let (mut b, wall) = house_and_wall();
    frame_3d(&mut b);
    let last = moving(&mut b, wall);
    frame_3d(&mut b);
    snaps_3d_as_fresh(&mut b, "F3, before");
    let ctx = b.ctx.clone();
    b.app.run_action(&ctx, "snap.on");
    assert!(!b.app.plan.snap.on);
    b.hover(last + egui::vec2(6.0, 3.0));
    frame_3d(&mut b);
    let (now, _) = b.app.snaps_3d_and_fresh().unwrap();
    assert!(now.live().0.is_empty(), "OSNAP off: no 3D snap gathered");
    b.app.run_action(&ctx, "snap.on");
    assert!(b.app.plan.snap.on);
    hover_both(&mut b, last + egui::vec2(-8.0, 5.0), "F3, on again");
    hover_both(&mut b, last + egui::vec2(15.0, -9.0), "F3, on again, moved");
    esc_until_over(&mut b);
}

/// S3 in a larger project (two copies of the BIM test project): Move of
/// a wall and of a mixed group, the plan's snaps those of what is shown.
#[test]
fn in_a_larger_project_the_plan_snaps_are_those_of_what_is_shown() {
    use crate::app::diagui::BimSet;
    CHECK_ONLY.with(|c| c.set(true));
    for set in [BimSet::Walls, BimSet::Mixed] {
        let mut b = Bench::new(super::super::big_bim(2));
        let ids = super::super::bim(&mut b, set);
        let ids = if set == BimSet::Walls {
            ids[..1].to_vec()
        } else {
            ids
        };
        let stages = clicks_to_finish(Command::Move);
        let at = POINTS[stages - 1];
        up_to_last(&mut b, &ids, Command::Move, stages, at);
        for k in 0..3 {
            b.hover(at + egui::vec2(k as f32 * 21.0, k as f32 * 13.0));
            b.frame(vec![]);
            plan_snaps_as_fresh(&mut b, &format!("BIM 2 {set:?}, frame {k}"));
        }
        esc_until_over(&mut b);
        plan_snaps_as_fresh(&mut b, &format!("BIM 2 {set:?}, Esc"));
    }
}
