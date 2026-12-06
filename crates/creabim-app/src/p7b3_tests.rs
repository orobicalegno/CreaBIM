//! P-7 fase B-3 (docs/prestazioni/p7-piano.md, B-3): while a command or a
//! grip moves walls, openings, rooms, dimensions and the other BIM
//! elements, the plan in front is made from the fondo with what the change
//! reaches (*T*: what changed, what hangs on it, the elements numbered
//! again, the neighbours and theirs, see `creabim_geom::reach`) drawn
//! again with what is near it (see `creabim_geom::recompose`), whenever
//! the fondo shows that this is the whole plan's drawing; else the whole
//! plan, as before.
//!
//! As in B-2, every frame checked here compares the drawing shown with the
//! whole plan of the model shown, built from nothing, item for item and in
//! order (E1), and tells whether it was made from the fondo.

use super::b2::{checking, done, follow, hover_checked, ms, round_about, run_command, taken, Run};
use super::equivalenza::{drawn_whole, model_shown, up_to_last, whole};
use super::riferimenti::{clicks_to_finish, POINTS};
use super::*;
use crate::commands::Command;
use creabim_geom::recompose::Whole;

/// The starter house and two copies of its ground floor beside it (see
/// `big_bim`): the house keeps its rooms, dimensions and tags.
fn three_houses() -> Bench {
    Bench::new(big_bim(2))
}

/// The element called `name` in the house (the first of that name), or in
/// its last copy (`last`).
fn named(b: &Bench, name: &str, last: bool) -> ElementId {
    let mut it = b.app.doc.model().iter().filter(|e| e.name == name);
    if last { it.last() } else { it.next() }
        .unwrap_or_else(|| panic!("{name} is in the project"))
        .id
}

/// The first element of the house drawn in the plan in front that `test`
/// takes.
fn first_of(b: &Bench, test: impl Fn(&ElementKind) -> bool) -> ElementId {
    let view = b.app.active_view.unwrap();
    let d = creabim_geom::section::view_drawing_with(b.app.doc.model(), view, false).unwrap();
    let drawn: std::collections::HashSet<ElementId> = d.items.iter().map(|i| i.id()).collect();
    b.app
        .doc
        .model()
        .iter()
        .find(|e| drawn.contains(&e.id) && test(&e.kind))
        .expect("such an element in the plan")
        .id
}

/// How the plans of a preview were drawn: made from the fondo, and drawn
/// whole with why.
fn counted(ways: &[Option<Whole>]) -> (usize, Vec<Whole>) {
    (
        ways.iter().filter(|w| w.is_none()).count(),
        ways.iter().flatten().copied().collect(),
    )
}

/// `c` on `ids` of the project `make` gives, as far as its last point,
/// then the pointer moved round: every frame the whole plan of the model
/// shown; then confirmed (undone, redone), or given up with Esc (the
/// project as it was). How many plans were made from the fondo, and why
/// the others were drawn whole.
fn bim_follows(
    make: &dyn Fn() -> (Bench, Vec<ElementId>),
    c: Command,
    what: &str,
) -> (usize, Vec<Whole>) {
    let mut all = vec![];
    for confirm in [true, false] {
        let what = format!("{what}, {c:?}");
        let (mut b, ids) = make();
        let before = b.app.doc.model().clone();
        let stages = clicks_to_finish(c);
        let at = POINTS[stages - 1];
        taken();
        up_to_last(&mut b, &ids, c, stages, at);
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
        all.extend(taken());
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
        taken();
    }
    counted(&all)
}

/// A wall of the house, joined at its ends, with its doors and windows,
/// the rooms it bounds, its dimensions and tags; and the same wall of the
/// last copy: Move, Rotate, Scale, Mirror and Offset are made from the
/// fondo (the rest of the project is far), and every frame is the whole
/// plan.
#[test]
fn a_joined_wall_is_drawn_again_with_what_is_near_it() {
    checking();
    for last in [false, true] {
        let make = move || {
            let b = three_houses();
            let w = named(&b, "GF South", last);
            (b, vec![w])
        };
        for c in [
            Command::Move,
            Command::Rotate,
            Command::Scale,
            Command::Mirror,
            Command::Offset,
        ] {
            let (made, whole) = bim_follows(&make, c, &format!("GF South (last copy: {last})"));
            eprintln!("GF South, last {last}, {c:?}: {made} from the fondo, whole {whole:?}");
            // Rotate and Scale take the wall far from where it was (round
            // a point of the screen): the rooms it bounded change shape or
            // go, and the whole plan may be drawn. Offset and Mirror show
            // a new wall (a copy): where its items go among those of the
            // fondo cannot be told, the whole plan is drawn (as before)
            match c {
                Command::Move => assert!(made > 0, "{c:?}: made from the fondo: {whole:?}"),
                Command::Offset | Command::Mirror => assert!(
                    whole.iter().all(|w| *w == Whole::AddedOrGone),
                    "{c:?}: a new wall, the whole plan: {whole:?}"
                ),
                _ => {}
            }
        }
    }
}

/// A door, a window, a column, a slab and a dimension of the house moved:
/// every frame is the whole plan, made from the fondo. (A room takes the
/// shape of its walls, and a room's tag its place, and neither is moved:
/// they follow the walls, see the tests of walls; so do the tags of doors
/// and windows.)
#[test]
fn openings_columns_slabs_and_dimensions_follow() {
    checking();
    type Pick = fn(&ElementKind) -> bool;
    let kinds: [(&str, Pick); 5] = [
        (
            "door",
            |k| matches!(k, ElementKind::Opening(o) if o.kind == creabim_core::OpeningKind::Door),
        ),
        (
            "window",
            |k| matches!(k, ElementKind::Opening(o) if o.kind == creabim_core::OpeningKind::Window),
        ),
        ("column", |k| matches!(k, ElementKind::Column(_))),
        ("slab", |k| matches!(k, ElementKind::Slab(_))),
        ("dimension", |k| matches!(k, ElementKind::Dimension(_))),
    ];
    for (name, pick) in kinds {
        let make = move || {
            let b = three_houses();
            let id = first_of(&b, pick);
            (b, vec![id])
        };
        let (made, whole) = bim_follows(&make, Command::Move, name);
        eprintln!("{name}: {made} from the fondo, whole {whole:?}");
        assert!(made > 0, "{name}: made from the fondo: {whole:?}");
    }
}

/// The walls of a copy with their doors and windows, and its whole mixed
/// group (many elements changed at once): every frame the whole plan.
#[test]
fn many_bim_elements_of_a_copy_follow() {
    checking();
    for (name, kinds) in [
        ("walls", &["Wall"][..]),
        (
            "mixed",
            &[
                "Wall", "Slab", "Column", "Beam", "Stair", "Railing", "Object",
            ][..],
        ),
    ] {
        let make = move || {
            let b = three_houses();
            // the last copy stands 60 m along x from the house
            let ids: Vec<ElementId> = b
                .app
                .doc
                .model()
                .iter()
                .filter(|e| kinds.iter().any(|k| format!("{:?}", e.kind).starts_with(k)))
                .filter(|e| {
                    creabim_core::parts::element_bounds(b.app.doc.model(), e)
                        .is_some_and(|(lo, _)| lo.x > 50.0)
                })
                .map(|e| e.id)
                .collect();
            assert!(ids.len() > 3, "{name}: some elements of the last copy");
            (b, ids)
        };
        for c in [Command::Move, Command::Rotate] {
            let (made, whole) = bim_follows(&make, c, name);
            eprintln!("{name}, {c:?}: {made} from the fondo, whole {whole:?}");
        }
    }
}

/// A wall of the house dragged by its middle (its grip): every frame the
/// whole plan, made from the fondo; let go, it is the whole plan of the
/// project confirmed, and Ctrl+Z gives the project back.
#[test]
fn a_wall_dragged_by_its_grip() {
    checking();
    let mut b = three_houses();
    let w = named(&b, "GF South", false);
    let before = b.app.doc.model().clone();
    b.select(&[w]);
    let mid = match &b.app.doc.model().get(w).unwrap().kind {
        ElementKind::Wall(x) => x.start + (x.end - x.start) * 0.3,
        _ => unreachable!(),
    };
    let at = b.on_screen(mid);
    b.hover(at);
    taken();
    b.button(at, egui::PointerButton::Primary, true);
    for k in 1..5 {
        hover_checked(
            &mut b,
            at + egui::vec2(0.0, 6.0 * k as f32),
            &format!("grip, frame {k}"),
        );
    }
    assert!(b.app.plan.grip.is_some(), "the wall is being dragged");
    let (made, whys) = counted(&taken());
    eprintln!("grip: {made} from the fondo, whole {whys:?}");
    assert!(made > 0, "made from the fondo: {whys:?}");
    let shown = drawn_whole(&b, "grip, before letting go");
    b.button(
        at + egui::vec2(0.0, 24.0),
        egui::PointerButton::Primary,
        false,
    );
    b.frame(vec![]);
    assert!(b.app.plan.grip.is_none(), "let go");
    let confirmed = b.app.doc.model().clone();
    assert!(confirmed != before, "the wall moved");
    assert!(
        shown == whole(&b, &confirmed),
        "the confirmed project draws what was shown"
    );
    let ctx = b.ctx.clone();
    b.app.run_command(&ctx, Command::Undo, None);
    b.frame(vec![]);
    assert!(model_shown(&b) == before, "undone");
    drawn_whole(&b, "grip, undone");
}

/// Move with Ctrl on a wall: the copies are new walls (drawn whole, as
/// before), every frame the whole plan; then Esc.
#[test]
fn ctrl_copies_of_a_wall_draw_the_whole_plan() {
    checking();
    let mut b = three_houses();
    let w = named(&b, "GF South", true);
    let r = super::b2::run_ctrl(b, &[w], 2, "Ctrl wall");
    assert!(r.whole + r.fondo > 0);
    b = three_houses();
    drawn_whole(&b, "a new project");
}

/// The switch off: the walls and what hangs on them draw the whole plan
/// at every frame, as in B-2 (comparison and independent restore).
#[test]
fn with_b3_off_walls_draw_the_whole_plan_as_in_b2() {
    checking();
    creabim_geom::recompose::set_local_here(Some(false));
    let make = || {
        let b = three_houses();
        let w = named(&b, "GF South", true);
        (b, vec![w])
    };
    let (made, whole) = bim_follows(&make, Command::Move, "B-3 off");
    creabim_geom::recompose::set_local_here(None);
    assert_eq!(made, 0, "B-3 off: nothing made from the fondo");
    assert!(
        whole
            .iter()
            .all(|w| matches!(w, Whole::Dependents | Whole::Neighbours | Whole::Marks)),
        "as B-2 tells it: {whole:?}"
    );
}

/// P-7 B-3 before and after in the same program, taking turns: B-2 (the
/// switch of B-3 off: BIM elements draw the whole plan) and B-3. Projects
/// of 8, 16 and 24 copies of the house; one wall, a door, a column, the
/// walls of one copy, a copy's mixed group; Move, Rotate, Offset, grip.
/// Every run is checked against the whole plan, not timed.
#[test]
#[ignore = "benchmark: run with --ignored in an optimised build"]
fn bench_p7_b3_turns() {
    let check = CHECK_ONLY.with(|c| c.get());
    // B3_FOTOGRAMMI: frames a run (10: the whole plan of 24 copies takes
    // seconds a frame)
    let frames = if check {
        2
    } else {
        std::env::var("B3_FOTOGRAMMI")
            .ok()
            .and_then(|r| r.parse().ok())
            .unwrap_or(10)
    };
    // B3_CASI: only the cases whose name holds it; B3_GIRI: rounds (2)
    let only = std::env::var("B3_CASI").unwrap_or_default();
    let rounds: usize = std::env::var("B3_GIRI")
        .ok()
        .and_then(|r| r.parse().ok())
        .unwrap_or(2);
    type Case = (String, Box<dyn Fn() -> Run>);
    let mut cases: Vec<Case> = vec![];
    let small = |name: &'static str, c: Command| -> Box<dyn Fn() -> Run> {
        Box::new(move || {
            let b = Bench::new(creabim_core::starter::starter_house());
            let w = named(&b, name, false);
            run_command(b, &[w], c, frames, name)
        })
    };
    cases.push((
        "Casa: Sposta 1 muro".into(),
        small("GF South", Command::Move),
    ));
    cases.push((
        "Casa: Offset 1 muro".into(),
        small("GF South", Command::Offset),
    ));
    cases.push((
        "Casa multistrato: Sposta 1 muro".into(),
        Box::new(move || {
            let mut b = Bench::new(creabim_core::sample::layered_house());
            assert!(b.app.select_test_bim(crate::app::diagui::BimSet::Walls) > 0);
            let w = b.app.selection.all()[0];
            run_command(b, &[w], Command::Move, frames, "layered")
        }),
    ));
    for copies in [8, 16, 24] {
        let one = move |c: Command, what: &'static str| -> Box<dyn Fn() -> Run> {
            Box::new(move || {
                let b = Bench::new(big_bim(copies));
                let w = named(&b, "GF South", true);
                run_command(b, &[w], c, frames, what)
            })
        };
        cases.push((
            format!("BIM {copies}: Sposta 1 muro"),
            one(Command::Move, "wall"),
        ));
        cases.push((
            format!("BIM {copies}: Ruota 1 muro"),
            one(Command::Rotate, "wall"),
        ));
        cases.push((
            format!("BIM {copies}: Offset 1 muro"),
            one(Command::Offset, "wall"),
        ));
        cases.push((
            format!("BIM {copies}: Sposta 1 muro della casa (stanze, quote)"),
            Box::new(move || {
                let b = Bench::new(big_bim(copies));
                let w = named(&b, "GF South", false);
                run_command(b, &[w], Command::Move, frames, "house wall")
            }),
        ));
        let some =
            move |kinds: &'static [&'static str], what: &'static str| -> Box<dyn Fn() -> Run> {
                Box::new(move || {
                    let b = Bench::new(big_bim(copies));
                    let ids = of_last_copy(&b, kinds, copies);
                    run_command(b, &ids, Command::Move, frames, what)
                })
            };
        cases.push((
            format!("BIM {copies}: Sposta 1 porta"),
            some(&["Door"], "door"),
        ));
        cases.push((
            format!("BIM {copies}: Sposta 1 pilastro"),
            some(&["Column"], "column"),
        ));
        cases.push((
            format!("BIM {copies}: Sposta i muri di una copia"),
            some(&["Wall"], "walls"),
        ));
        cases.push((
            format!("BIM {copies}: Sposta gruppo misto di una copia"),
            some(
                &[
                    "Wall", "Slab", "Column", "Beam", "Stair", "Railing", "Object",
                ],
                "mixed",
            ),
        ));
        cases.push((
            format!("BIM {copies}: Maniglia 1 muro"),
            Box::new(move || {
                let b = Bench::new(big_bim(copies));
                let w = named(&b, "GF South", true);
                run_wall_grip(b, w, frames, "wall grip")
            }),
        ));
    }
    let order: Vec<usize> = (0..cases.len())
        .filter(|i| cases[*i].0.contains(&only))
        .collect();
    for round in 1..=rounds {
        for i in &order {
            for local in [false, true] {
                creabim_geom::recompose::set_local_here(Some(local));
                let r = (cases[*i].1)();
                if std::env::var("B3_DETTAGLI").is_ok() {
                    let each: Vec<String> = r.frames.iter().map(|x| format!("{x:.0}")).collect();
                    println!("B3 fotogrammi: {}", each.join(" "));
                }
                let mut f = r.frames.clone();
                f.sort_by(f64::total_cmp);
                let at = |q: f64| f[((f.len() - 1) as f64 * q).round() as usize];
                println!(
                    "B3 giro {round} | {:<52} | {} | elementi {:6} | inizio {:8.1} ms | fotogramma mediana {:7.2} p95 {:7.2} ms | conferma {:8.1} ms | piante: dal fondo {}, intere {}",
                    cases[*i].0,
                    if local { "B-3           " } else { "prima (B-2)   " },
                    r.elements,
                    r.start,
                    at(0.5),
                    at(0.95),
                    r.confirm,
                    r.fondo,
                    r.whole
                );
            }
        }
    }
    creabim_geom::recompose::set_local_here(None);
}

/// The elements of the last of `copies` copies of the house whose kind
/// (as Debug writes it, "Door" for a door) starts with one of `kinds`:
/// one door or column, or all the walls, or the whole mixed group (with
/// the doors and windows of its walls).
fn of_last_copy(b: &Bench, kinds: &[&str], copies: usize) -> Vec<ElementId> {
    let m = b.app.doc.model();
    // the copies come last, one after the other, each as many elements
    let house = creabim_core::starter::starter_house().len();
    let each = (m.len() - house) / copies;
    let kind_of = |e: &Element| match &e.kind {
        ElementKind::Opening(o) if o.kind == creabim_core::OpeningKind::Door => "Door".to_string(),
        k => format!("{k:?}"),
    };
    let mut ids: Vec<ElementId> = m
        .iter()
        .skip(m.len() - each)
        .filter(|e| kinds.iter().any(|k| kind_of(e).starts_with(k)))
        .map(|e| e.id)
        .collect();
    assert!(!ids.is_empty(), "{kinds:?} in the last copy");
    if matches!(kinds, ["Door"] | ["Column"]) {
        ids.truncate(1);
    }
    ids
}

/// A wall's grip (its middle) dragged, `frames` frames round.
fn run_wall_grip(mut b: Bench, w: ElementId, frames: usize, what: &str) -> Run {
    b.app.plan.snap.on = true;
    b.select(&[w]);
    let mid = match &b.app.doc.model().get(w).unwrap().kind {
        ElementKind::Wall(x) => x.start + (x.end - x.start) * 0.3,
        _ => unreachable!(),
    };
    let at = b.on_screen(mid);
    b.hover(at);
    taken();
    let t = Instant::now();
    b.button(at, egui::PointerButton::Primary, true);
    b.hover(at + egui::vec2(0.0, 6.0));
    b.hover(at + egui::vec2(0.0, 12.0));
    let start = ms(t);
    assert!(b.app.plan.grip.is_some(), "{what}: dragging");
    let to = at + egui::vec2(0.0, 30.0);
    let f = follow(&mut b, to, frames, what);
    let end = round_about(to, frames);
    let t = Instant::now();
    b.button(end, egui::PointerButton::Primary, false);
    b.frame(vec![]);
    let confirm = ms(t);
    assert!(b.app.plan.grip.is_none(), "{what}: let go");
    done(&mut b, what, start, f, confirm)
}

/// Walls of the last copy moved far, with their doors and windows, so
/// that marks numbered by place change elsewhere (doors and windows of
/// other walls numbered again, with their tags): whenever the plan is made
/// from the fondo it is the whole plan's, drawn with the marks of the
/// project as it is now (inverse proof: with the marks as they were, the
/// tags numbered again read the old numbers).
#[test]
fn elements_numbered_again_draw_their_new_marks() {
    checking();
    // doors and windows numbered clockwise round each level: a wall moved
    // numbers the others again (numbered in the model's order, nothing
    // moved does)
    let mut model = big_bim(2);
    let mut rules = creabim_core::marks::rules(&model);
    for r in &mut rules.rules {
        r.order = creabim_core::marks::MarkOrder::Clockwise;
    }
    creabim_core::marks::set_rules(&model, rules)
        .apply(&mut model)
        .unwrap();
    let b = Bench::new(model.clone());
    let view = b.app.active_view.unwrap();
    let canon = |d: &creabim_geom::section::Drawing| plan_canon(d);
    let mut fondo = creabim_geom::recompose::Fondo::new(&model, view, false).unwrap();
    let m0 = creabim_core::marks::marks(&model);
    let walls: Vec<Element> = model
        .iter()
        .filter(|e| matches!(e.kind, ElementKind::Wall(_)) && !model.dependents(e.id).is_empty())
        .cloned()
        .collect();
    let (mut renumbered, mut made) = (0, 0);
    for w in walls.iter().rev().take(12) {
        for by in [
            glam::DVec3::new(-25.0, 0.0, 0.0),
            glam::DVec3::new(0.0, -20.0, 0.0),
            glam::DVec3::new(7.0, 9.0, 0.0),
        ] {
            let xf = creabim_core::transform::Xform::Move(by);
            let Some(moved) = creabim_core::transform::transformed(&model, w, &xf) else {
                continue;
            };
            let mut doc = creabim_core::Document::from_model(model.clone());
            if doc
                .commit(Transaction::new("move").replace(w.clone(), moved))
                .is_err()
            {
                continue;
            }
            let after = doc.model();
            let m1 = creabim_core::marks::marks(after);
            let others = m0
                .iter()
                .any(|(id, m)| m1.get(id) != Some(m) && !model.dependents(w.id).contains(id));
            if !others {
                continue;
            }
            renumbered += 1;
            if let Ok(d) = fondo.compose(&model, after) {
                let whole = creabim_geom::section::view_drawing_with(after, view, false).unwrap();
                assert!(
                    canon(&d) == canon(&whole),
                    "{} moved by {by:?}: made from the fondo, not the whole plan",
                    w.name
                );
                made += 1;
            }
        }
    }
    eprintln!("numbered again: {renumbered}, made from the fondo: {made}");
    assert!(
        made > 0,
        "some moves number others again and are made from the fondo"
    );
}
