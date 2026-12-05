//! P-7 fase B-0 (docs/prestazioni/p7-piano.md) and DF-2
//! (docs/difetti-prioritari.md): what a command that follows the pointer
//! does today, pinned before the preview leaves the document, and what
//! a save sees meanwhile.

use super::*;

/// A wall of the starter house, its plan open, nothing else going on.
fn house_and_wall() -> (Bench, ElementId) {
    CHECK_ONLY.with(|c| c.set(true));
    let b = Bench::new(creabim_core::starter::starter_house());
    let wall = b
        .app
        .doc
        .model()
        .iter()
        .find(|e| matches!(e.kind, ElementKind::Wall(_)))
        .map(|e| e.id)
        .unwrap();
    (b, wall)
}

/// A folder of its own for one test's files.
fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("volumen-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Move `wall` with the Move command: base point clicked, the pointer
/// moved on, the wall following it (not yet placed).
fn moving(b: &mut Bench, wall: ElementId) -> egui::Pos2 {
    b.select(&[wall]);
    let ctx = b.ctx.clone();
    b.app
        .run_command(&ctx, crate::commands::Command::Move, None);
    let base = egui::Pos2::new(600.0, 500.0);
    b.click(base);
    let mut last = base;
    for p in path(base + egui::vec2(0.0, 40.0), 5) {
        b.hover(p);
        last = p;
    }
    assert!(b.app.diag_doing().following, "the wall follows the pointer");
    last
}

/// Esc, as often as it takes to end the command (the first goes back to
/// the base point).
fn esc_until_over(b: &mut Bench) {
    for _ in 0..4 {
        if b.app.plan.modal.is_none() {
            break;
        }
        b.frame(vec![key(egui::Key::Escape)]);
        b.frame(vec![]);
    }
    assert!(b.app.plan.modal.is_none(), "the command is over");
}

/// The autosave's interval run out, then the autosave as the app runs it
/// at the start of every frame (the bench's frames draw the plan only).
fn autosave_now(b: &mut Bench) {
    b.app.shell.settings.autosave_minutes = 1;
    b.app.autosaved = (
        std::time::Instant::now() - std::time::Duration::from_secs(120),
        None,
    );
    let ctx = b.ctx.clone();
    b.app.autosave(&ctx);
}

/// `wall` as the copy at `file` holds it, when there is one.
fn wall_in(file: &std::path::Path, wall: ElementId) -> Option<Element> {
    file.exists().then(|| {
        creabim_store::open(file)
            .expect("the copy opens")
            .model()
            .get(wall)
            .cloned()
            .expect("the wall is in the copy")
    })
}

mod df2_autosave {
    use super::*;

    /// DF-2: an autosave due while a Move shows its preview saves nothing
    /// of the preview. The copy, when written, holds only what was
    /// confirmed; it is written once the command ends (cancelled: the
    /// project as it was; placed: as placed), and it opens so.
    #[test]
    fn the_autosave_holds_only_what_was_confirmed() {
        let (mut b, wall) = house_and_wall();
        let dir = scratch("df2");
        b.app.path = dir.join("p.creabim").display().to_string();
        let copy = dir.join("p.autosave.creabim");
        let original = b.app.doc.model().get(wall).cloned().unwrap();
        // 1. during the move: the model shows the preview
        moving(&mut b, wall);
        assert_ne!(
            b.app.doc.model().get(wall),
            Some(&original),
            "the preview is in the model today (what B-1 takes away)"
        );
        autosave_now(&mut b);
        if let Some(w) = wall_in(&copy, wall) {
            assert_eq!(
                w, original,
                "a copy written during the move holds only what was confirmed"
            );
        }
        // 2. Esc: the copy, written now, is the project as it was
        esc_until_over(&mut b);
        autosave_now(&mut b);
        assert_eq!(
            wall_in(&copy, wall),
            Some(original.clone()),
            "after Esc the copy holds the wall where it was"
        );
        // 3. placed: the copy holds it placed, as the model does
        let _ = std::fs::remove_file(&copy);
        let at = moving(&mut b, wall);
        autosave_now(&mut b);
        if let Some(w) = wall_in(&copy, wall) {
            assert_eq!(w, original, "during the move: only what was confirmed");
        }
        b.click(at);
        assert!(b.app.plan.modal.is_none(), "placed");
        let placed = b.app.doc.model().get(wall).cloned().unwrap();
        assert_ne!(placed, original, "the wall moved");
        autosave_now(&mut b);
        assert_eq!(
            wall_in(&copy, wall),
            Some(placed),
            "after placing, the copy holds the wall placed"
        );
        // and Undo: the next copy follows it back
        let ctx = b.ctx.clone();
        b.app
            .run_command(&ctx, crate::commands::Command::Undo, None);
        assert_eq!(b.app.doc.model().get(wall), Some(&original), "undone");
        autosave_now(&mut b);
        assert_eq!(wall_in(&copy, wall), Some(original));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The copies a command makes before they are placed: Duplicate
    /// (Shift+D), whose copy follows the pointer, and Ctrl in Move, which
    /// leaves copies behind. None of them is in a copy saved meanwhile;
    /// Esc takes them away and the copy saved then has none.
    #[test]
    fn the_autosave_holds_no_copy_not_yet_placed() {
        for ctrl in [false, true] {
            let (mut b, wall) = house_and_wall();
            let dir = scratch(if ctrl { "df2-ctrl" } else { "df2-dup" });
            b.app.path = dir.join("p.creabim").display().to_string();
            let copy = dir.join("p.autosave.creabim");
            let before = b.app.doc.model().clone();
            let count = |m: &creabim_core::Model| m.iter().count();
            b.select(&[wall]);
            let ctx = b.ctx.clone();
            if ctrl {
                moving(&mut b, wall);
                let ctrl_down = egui::Modifiers {
                    ctrl: true,
                    command: true,
                    ..Default::default()
                };
                b.frame_with(vec![], ctrl_down);
                b.frame_with(vec![], Default::default());
                b.hover(egui::Pos2::new(640.0, 560.0));
            } else {
                b.app
                    .run_command(&ctx, crate::commands::Command::Duplicate, None);
                // the pointer onto the plan once: the copy is made, on its
                // original, and nothing has followed it yet
                b.hover(egui::Pos2::new(600.0, 500.0));
                assert!(
                    count(b.app.doc.model()) > count(&before),
                    "the copy is made"
                );
                autosave_now(&mut b);
                if copy.exists() {
                    let saved = creabim_store::open(&copy).unwrap();
                    assert_eq!(saved.model(), &before, "the copy not placed is not saved");
                }
                for p in path(egui::Pos2::new(600.0, 500.0), 5) {
                    b.hover(p);
                }
                assert!(
                    b.app.plan.modal.as_ref().is_some_and(|m| m.duplicated),
                    "a duplicate follows the pointer"
                );
            }
            assert!(
                count(b.app.doc.model()) > count(&before),
                "the copy is shown (ctrl {ctrl})"
            );
            autosave_now(&mut b);
            if copy.exists() {
                let saved = creabim_store::open(&copy).unwrap();
                assert_eq!(
                    saved.model(),
                    &before,
                    "a copy saved meanwhile is the project as confirmed (ctrl {ctrl})"
                );
            }
            esc_until_over(&mut b);
            assert_eq!(b.app.doc.model(), &before, "Esc: as it was (ctrl {ctrl})");
            autosave_now(&mut b);
            let saved = creabim_store::open(&copy).expect("saved after Esc");
            assert_eq!(saved.model(), &before, "ctrl {ctrl}");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}
