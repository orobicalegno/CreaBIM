//! The reference index (`creabim_core::Model::dependents`, P-1 in
//! docs/prestazioni) where the app uses it: saving, opening and switching
//! projects, a Move followed and cancelled with Esc, copies left behind,
//! Undo and Redo, and the drawings, 3D, schedules and IFC that read it.
//!
//! Every lookup in these tests is also checked against a search of the
//! whole model, order included, and the index against one built from
//! scratch after every change (the `verify-index` checks the tests turn
//! on): a stale index fails where it goes stale.

use super::*;
use creabim_core::Model;

/// The index is the one built from scratch, and every element's
/// dependents through it are those a search of the model finds, in order.
#[track_caller]
fn agrees(m: &Model, when: &str) {
    m.check_index().unwrap_or_else(|e| panic!("{when}: {e}"));
    for e in m.iter() {
        assert_eq!(
            m.dependents(e.id),
            m.dependents_by_search(e.id),
            "{when}: the dependents of {}",
            e.name
        );
    }
}

fn first_wall(m: &Model) -> ElementId {
    m.iter()
        .find(|e| matches!(e.kind, ElementKind::Wall(_)) && !m.dependents(e.id).is_empty())
        .unwrap()
        .id
}

#[test]
fn saving_opening_and_switching_projects_keep_the_index_right() {
    let dir = std::env::temp_dir().join(format!("volumen-index-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("house.creabim");
    let mut app = CreaBimApp::blank(None);
    app.multi = true;
    app.load_model(creabim_core::starter::starter_house());
    let wall = first_wall(app.doc.model());
    app.doc
        .edit(wall, "Move", |e| {
            if let ElementKind::Wall(w) = &mut e.kind {
                w.start.y += 0.25;
                w.end.y += 0.25;
            }
        })
        .unwrap();
    agrees(app.doc.model(), "after a change");
    creabim_store::save(&path, &app.doc).unwrap();
    let saved = app.doc.model().clone();
    // opened again, the app's own way
    app.open_path(path.to_str().unwrap());
    assert!(app.doc.model() == &saved, "the project reopens the same");
    agrees(app.doc.model(), "after opening");
    app.mark_saved();
    // another project open beside it, then back
    app.load_model(creabim_core::sample::sample_house());
    app.path = "other.creabim".into();
    agrees(app.doc.model(), "the second project");
    let other_wall = first_wall(app.doc.model());
    app.doc
        .commit(
            creabim_core::Transaction::new("delete").remove_cascade(app.doc.model(), other_wall),
        )
        .unwrap();
    agrees(app.doc.model(), "the second project, a wall deleted");
    // (the test app opens with an empty project of its own: by path)
    let first = app.open_index(path.to_str().unwrap()).expect("still open");
    app.switch_project(first);
    assert!(app.doc.model() == &saved, "back to the first, as it was");
    agrees(app.doc.model(), "back to the first project");
    let second = app.open_index("other.creabim").expect("still open");
    app.switch_project(second);
    assert!(app.doc.model().get(other_wall).is_none());
    agrees(app.doc.model(), "the second again");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A frame of the plan with `events`.
fn frame(app: &mut CreaBimApp, ctx: &egui::Context, t: &mut f64, events: Vec<egui::Event>) {
    *t += 1.0 / 60.0;
    let rect = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 900.0));
    let raw = egui::RawInput {
        screen_rect: Some(rect),
        events,
        time: Some(*t),
        max_texture_side: Some(8192),
        ..Default::default()
    };
    let mut out = ctx.run_ui(raw, |ui| app.show_plan(ui, rect, Color32::WHITE));
    out.textures_delta.clear();
}

fn click(app: &mut CreaBimApp, ctx: &egui::Context, t: &mut f64, at: egui::Pos2) {
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    frame(app, ctx, t, vec![egui::Event::PointerMoved(at)]);
    frame(app, ctx, t, vec![button(true)]);
    frame(app, ctx, t, vec![button(false)]);
    frame(app, ctx, t, vec![]);
}

fn key(app: &mut CreaBimApp, ctx: &egui::Context, t: &mut f64, k: egui::Key, ctrl: bool) {
    let modifiers = if ctrl {
        egui::Modifiers::CTRL
    } else {
        Default::default()
    };
    let e = egui::Event::Key {
        key: k,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    };
    frame(app, ctx, t, vec![e]);
    frame(app, ctx, t, vec![]);
}

/// The ground floor plan of the starter house in front, `ids` selected.
fn house_with(select: impl Fn(&Model) -> Vec<ElementId>) -> (CreaBimApp, egui::Context, f64) {
    let mut app = test_app();
    app.load_model(creabim_core::starter::starter_house());
    crate::units::set(creabim_core::Units::metric());
    app.active_view = app
        .doc
        .model()
        .iter()
        .find(|e| e.name == "Ground Floor plan")
        .map(|e| e.id);
    let ids = select(app.doc.model());
    app.selection.extend(ids, false);
    let ctx = egui::Context::default();
    let mut t = 0.0;
    for _ in 0..3 {
        frame(&mut app, &ctx, &mut t, vec![]);
    }
    (app, ctx, t)
}

#[test]
fn a_move_followed_cancelled_placed_undone_and_redone_keeps_the_index_right() {
    // the walls of the ground floor with their doors and windows: the
    // doors hang on the walls (they are their dependents)
    let (mut app, ctx, mut t) = house_with(|m| {
        let walls: Vec<ElementId> = m
            .iter()
            .filter(|e| e.name.starts_with("GF ") && matches!(e.kind, ElementKind::Wall(_)))
            .map(|e| e.id)
            .collect();
        creabim_core::transform::copy_set(m, &walls)
    });
    let before = app.doc.model().clone();
    let base = egui::Pos2::new(500.0, 400.0);
    let start = |app: &mut CreaBimApp, t: &mut f64| {
        app.run_command(&ctx, crate::commands::Command::Move, None);
        click(app, &ctx, t, base);
        for k in 0..5 {
            frame(
                app,
                &ctx,
                t,
                vec![egui::Event::PointerMoved(
                    base + egui::vec2(10.0 * k as f32, 6.0),
                )],
            );
        }
    };
    start(&mut app, &mut t);
    assert!(app.plan.modal.is_some(), "the move follows the pointer");
    assert!(app.doc.model() != &before, "the walls moved");
    agrees(app.doc.model(), "while following");
    // Esc back to the base point, then out: as it was
    key(&mut app, &ctx, &mut t, egui::Key::Escape, false);
    key(&mut app, &ctx, &mut t, egui::Key::Escape, false);
    assert!(app.plan.modal.is_none());
    assert!(app.doc.model() == &before, "Esc gives the project back");
    agrees(app.doc.model(), "after Esc");
    // placed this time
    start(&mut app, &mut t);
    click(&mut app, &ctx, &mut t, base + egui::vec2(80.0, 40.0));
    let mut guard = 0;
    while app.plan.modal.is_some() && guard < 4 {
        key(&mut app, &ctx, &mut t, egui::Key::Escape, false);
        guard += 1;
    }
    let placed = app.doc.model().clone();
    assert!(placed != before, "placed elsewhere");
    agrees(&placed, "placed");
    while app.doc.model() != &before && app.doc.can_undo() {
        app.run_command(&ctx, crate::commands::Command::Undo, None);
        agrees(app.doc.model(), "after an undo");
    }
    assert!(app.doc.model() == &before, "undone back to the start");
    while app.doc.model() != &placed && app.doc.can_redo() {
        app.run_command(&ctx, crate::commands::Command::Redo, None);
        agrees(app.doc.model(), "after a redo");
    }
    assert!(app.doc.model() == &placed, "redone to what was placed");
}

#[test]
fn copies_following_the_pointer_cancelled_placed_undone_and_redone_keep_the_index_right() {
    // Duplicate: copies of the ground floor walls with their doors and
    // windows go in at once and follow the pointer
    let (mut app, ctx, mut t) = house_with(|m| {
        m.iter()
            .filter(|e| e.name.starts_with("GF ") && matches!(e.kind, ElementKind::Wall(_)))
            .map(|e| e.id)
            .collect()
    });
    let before = app.doc.model().clone();
    let base = egui::Pos2::new(500.0, 400.0);
    let follow = |app: &mut CreaBimApp, t: &mut f64| {
        app.run_command(&ctx, crate::commands::Command::Duplicate, None);
        for k in 0..4 {
            frame(
                app,
                &ctx,
                t,
                vec![egui::Event::PointerMoved(
                    base + egui::vec2(60.0 + 5.0 * k as f32, 30.0),
                )],
            );
        }
    };
    follow(&mut app, &mut t);
    assert!(app.doc.model().len() > before.len(), "the copies are in");
    agrees(app.doc.model(), "with copies following");
    let mut guard = 0;
    while app.plan.modal.is_some() && guard < 4 {
        key(&mut app, &ctx, &mut t, egui::Key::Escape, false);
        guard += 1;
    }
    assert!(app.doc.model() == &before, "Esc takes the copies away");
    agrees(app.doc.model(), "after Esc");
    // (Esc leaves the copies taken away selected, as before the index; the
    // app drops them from the selection on its next frame: the walls again)
    let walls: Vec<ElementId> = before
        .iter()
        .filter(|e| e.name.starts_with("GF ") && matches!(e.kind, ElementKind::Wall(_)))
        .map(|e| e.id)
        .collect();
    app.selection.clear();
    app.selection.extend(walls, false);
    follow(&mut app, &mut t);
    click(&mut app, &ctx, &mut t, base + egui::vec2(90.0, 45.0));
    let placed = app.doc.model().clone();
    assert!(placed.len() > before.len(), "the copies placed");
    agrees(&placed, "copies placed");
    while app.doc.model().len() != before.len() && app.doc.can_undo() {
        app.run_command(&ctx, crate::commands::Command::Undo, None);
        agrees(app.doc.model(), "after an undo");
    }
    assert!(app.doc.model() == &before, "undone back to the start");
    while app.doc.model() != &placed && app.doc.can_redo() {
        app.run_command(&ctx, crate::commands::Command::Redo, None);
        agrees(app.doc.model(), "after a redo");
    }
    assert!(app.doc.model() == &placed, "redone to the copies placed");
}

#[test]
fn drawings_3d_schedules_and_ifc_go_through_the_checked_index() {
    use creabim_core::ScheduleCategory as C;
    let mut totals = (0usize, 0usize);
    for (name, model) in [
        ("sample", creabim_core::sample::sample_house()),
        ("layered", creabim_core::sample::layered_house()),
        ("typed", creabim_core::sample::typed_house()),
        ("furnished", creabim_core::sample::furnished_house()),
        ("starter", creabim_core::starter::starter_house()),
        ("garden", creabim_core::garden::garden_house()),
    ] {
        let model = with_plan_views(model);
        agrees(&model, name);
        let lookups = creabim_core::model::checked_lookups;
        // plans, sections, elevations, 3D views, schedules: every view
        let a = lookups();
        let views: Vec<ElementId> = model
            .iter()
            .filter(|e| matches!(e.kind, ElementKind::View(_)))
            .map(|e| e.id)
            .collect();
        for v in &views {
            std::hint::black_box(creabim_geom::section::view_drawing(&model, *v));
        }
        let drawings = lookups() - a;
        let a = lookups();
        std::hint::black_box(creabim_geom::scene::build_scene(&model));
        let scene = lookups() - a;
        let a = lookups();
        for c in [
            C::Doors,
            C::Windows,
            C::Walls,
            C::Slabs,
            C::Structure,
            C::Furniture,
            C::Fixtures,
            C::Rooms,
            C::Materials,
        ] {
            std::hint::black_box(creabim_geom::schedule::schedule(&model, c));
        }
        let schedules = lookups() - a;
        let a = lookups();
        std::hint::black_box(creabim_ifc::export_ifc4(&model, &Default::default()));
        let ifc = lookups() - a;
        // the houses with walls and doors read the index in their
        // drawings and 3D; the IFC export and the schedules in some houses
        if model
            .iter()
            .any(|e| matches!(e.kind, ElementKind::Opening(_)))
        {
            assert!(drawings > 0, "{name}: the drawings read the index");
            assert!(scene > 0, "{name}: the 3D scene reads the index");
        }
        totals.0 += schedules;
        totals.1 += ifc;
    }
    assert!(totals.0 > 0, "the schedules read the index");
    assert!(totals.1 > 0, "the IFC export reads the index");
}
