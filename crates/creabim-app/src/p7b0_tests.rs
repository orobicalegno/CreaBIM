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

/// DF-1: a click on a point, made as a hand makes it, at the app's pace.
mod df1_clicks {
    use super::*;

    fn press(p: egui::Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos: p,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        }
    }

    /// How the click's events fall into frames: each inner list is one
    /// frame's events (the pointer already rests at `p`).
    pub(super) fn patterns(p: egui::Pos2) -> Vec<(&'static str, Vec<Vec<egui::Event>>)> {
        let j = |dx: f32, dy: f32| egui::Event::PointerMoved(p + egui::vec2(dx, dy));
        vec![
            (
                "pressione e rilascio in fotogrammi diversi",
                vec![vec![press(p, true)], vec![press(p, false)], vec![]],
            ),
            (
                "pressione e rilascio nello stesso fotogramma",
                vec![vec![press(p, true), press(p, false)], vec![]],
            ),
            (
                "mano che trema di 2-3 punti, stesso fotogramma",
                vec![
                    vec![
                        j(1.0, 1.0),
                        press(p + egui::vec2(1.0, 1.0), true),
                        j(3.0, 2.0),
                    ],
                    vec![press(p + egui::vec2(3.0, 2.0), false)],
                    vec![],
                ],
            ),
            (
                "mouse ancora in arrivo: movimento, pressione, rilascio insieme",
                vec![
                    vec![
                        j(-12.0, 0.0),
                        j(-6.0, 0.0),
                        egui::Event::PointerMoved(p),
                        press(p, true),
                        press(p, false),
                    ],
                    vec![],
                ],
            ),
            (
                "mano che trema di 5 punti tra pressione e rilascio",
                vec![
                    vec![press(p, true)],
                    vec![j(3.0, 4.0), press(p + egui::vec2(3.0, 4.0), false)],
                    vec![],
                ],
            ),
            (
                "mano che trema di 8 punti tra pressione e rilascio",
                vec![
                    vec![press(p, true)],
                    vec![j(8.0, 0.0), press(p + egui::vec2(8.0, 0.0), false)],
                    vec![],
                ],
            ),
            (
                "pressione tenuta 3 fotogrammi",
                vec![
                    vec![press(p, true)],
                    vec![],
                    vec![],
                    vec![press(p, false)],
                    vec![],
                ],
            ),
        ]
    }

    /// Format 6 (DF-1): the diagnostics record, in the running app, each
    /// press and release, the snap marker shown before, and whether the
    /// command took the click. A Move's base point clicked on a wall's
    /// end is listed as taken, with the snap the user saw.
    #[test]
    fn the_diagnostics_list_each_click_with_the_snap_shown() {
        let _one = crate::diag::ONE.lock().unwrap_or_else(|e| e.into_inner());
        let (mut b, wall) = house_and_wall();
        let end = match &b.app.doc.model().get(wall).unwrap().kind {
            ElementKind::Wall(w) => w.start,
            _ => unreachable!(),
        };
        b.select(&[wall]);
        let ctx = b.ctx.clone();
        b.app
            .run_command(&ctx, crate::commands::Command::Move, None);
        crate::diag::set_enabled(true);
        let at = b.on_screen(end) + egui::vec2(2.0, 1.0);
        b.hover(at + egui::vec2(-20.0, 0.0));
        b.hover(at);
        b.click(at);
        let frames = crate::diag::recent(1e9);
        crate::diag::set_enabled(false);
        assert!(b.app.diag_doing().following, "the base point was taken");
        let text = crate::diag::click_report(&frames).join("\n");
        let release = text
            .lines()
            .find(|l| l.contains("· rilascio a"))
            .unwrap_or_else(|| panic!("{text}"));
        for want in [
            "comando Move",
            "snap mostrato nel fotogramma prima: Endpoint",
            "clic per egui: sì",
            "stato del comando cambiato: sì",
        ] {
            assert!(release.contains(want), "{want}\n{text}");
        }
        assert!(
            text.contains("Riepilogo: 1 pressioni, 1 rilasci, 1 contati come clic da egui; rilasci senza cambiamento del comando: 0"),
            "{text}"
        );
    }

    /// Exploration, printed: whether each click was taken, at each pace.
    #[test]
    #[ignore = "exploration of DF-1: run with --ignored --nocapture"]
    fn esplora_clic_a_fotogrammi_lenti() {
        let only = std::env::var("DF1_ONLY").unwrap_or_default();
        for (name, large) in [("casa", false), ("casa + 10.000 linee", true)] {
            for dt in [1.0 / 60.0, 0.2, 0.5, 1.0] {
                for (pat, frames) in patterns(egui::Pos2::new(640.0, 540.0)) {
                    // Move: base point, then placed
                    if !only.is_empty() && !name.contains(only.as_str()) {
                        continue;
                    }
                    let (mut b, wall) = house_and_wall();
                    creabim_core::model::set_verify_index(false);
                    let mut sel = vec![wall];
                    if large {
                        sel.extend(add_lines(&mut b.app, 10_000));
                        for _ in 0..3 {
                            b.frame(vec![]);
                        }
                    }
                    b.dt = dt;
                    b.select(&sel);
                    let ctx = b.ctx.clone();
                    b.app
                        .run_command(&ctx, crate::commands::Command::Move, None);
                    let base = egui::Pos2::new(600.0, 500.0);
                    b.hover(base);
                    let mut base_frames = patterns(base)
                        .into_iter()
                        .find(|(n, _)| *n == pat)
                        .unwrap()
                        .1;
                    for f in base_frames.drain(..) {
                        b.frame(f);
                    }
                    let following = b.app.diag_doing().following;
                    let mut placed = false;
                    if following {
                        b.hover(egui::Pos2::new(630.0, 530.0));
                        b.hover(egui::Pos2::new(640.0, 540.0));
                        for f in frames.clone() {
                            b.frame(f);
                        }
                        placed = b.app.plan.modal.is_none();
                    }
                    // a wall's first point
                    let (mut w, _) = house_and_wall();
                    if large {
                        add_lines(&mut w.app, 10_000);
                        for _ in 0..3 {
                            w.frame(vec![]);
                        }
                    }
                    w.dt = dt;
                    let i = crate::planview::Tool::ALL
                        .iter()
                        .position(|x| *x == crate::planview::Tool::Wall)
                        .unwrap();
                    let ctx = w.ctx.clone();
                    w.app.run_action(&ctx, &format!("tool:{i}"));
                    w.hover(egui::Pos2::new(640.0, 540.0));
                    for f in frames {
                        w.frame(f);
                    }
                    let wall_first = w.app.plan.pending.is_some();
                    eprintln!(
                        "DF1 {name} | fotogramma {:.0} ms | {pat} | Sposta: punto base {} posato {} | muro: primo punto {}",
                        dt * 1000.0,
                        following,
                        placed,
                        wall_first
                    );
                }
            }
        }
    }

    /// Exploration, printed: where a click near a snap lands, compared
    /// with the snap point (D1: the point shown is the point taken).
    /// The wall moved by Move, its base on one of its ends and its target
    /// near another wall's end, must move by exactly the ends' difference;
    /// a wall drawn from near an end must start exactly there.
    #[test]
    #[ignore = "exploration of DF-1: run with --ignored --nocapture"]
    fn esplora_punto_snap_preso() {
        let only = std::env::var("DF1_ONLY").unwrap_or_default();
        let ends = |b: &Bench, id: ElementId| match &b.app.doc.model().get(id).unwrap().kind {
            ElementKind::Wall(w) => (w.start, w.end),
            _ => unreachable!(),
        };
        for (name, large) in [("casa", false), ("casa + 10.000 linee", true)] {
            if !only.is_empty() && !name.contains(only.as_str()) {
                continue;
            }
            for dt in [1.0 / 60.0, 0.2, 0.5, 1.0] {
                for (pat, _) in patterns(egui::Pos2::ZERO) {
                    let setup = || {
                        let (mut b, wall) = house_and_wall();
                        creabim_core::model::set_verify_index(false);
                        let other = b
                            .app
                            .doc
                            .model()
                            .iter()
                            .filter(|e| matches!(e.kind, ElementKind::Wall(_)) && e.id != wall)
                            .map(|e| e.id)
                            .last()
                            .unwrap();
                        if large {
                            add_lines(&mut b.app, 10_000);
                            for _ in 0..3 {
                                b.frame(vec![]);
                            }
                        }
                        b.dt = dt;
                        (b, wall, other)
                    };
                    let near = |b: &Bench, p: glam::DVec2| b.on_screen(p) + egui::vec2(3.0, 2.0);
                    // the snap marker shown before the click, in the model
                    let clicks = |b: &mut Bench, at: egui::Pos2| -> Option<glam::DVec2> {
                        // come from 30 points away, as a hand does
                        b.hover(at + egui::vec2(-30.0, 0.0));
                        b.hover(at + egui::vec2(-10.0, 0.0));
                        b.hover(at);
                        let shown = crate::snaps::last_mark().map(|m| b.in_model(m));
                        for f in patterns(at).into_iter().find(|(n, _)| *n == pat).unwrap().1 {
                            b.frame(f);
                        }
                        shown
                    };
                    let gap = |a: Option<glam::DVec2>, b: glam::DVec2| {
                        a.map_or("nessun marcatore".into(), |a| {
                            format!("{:.6} m", a.distance(b))
                        })
                    };
                    // Move
                    let (mut b, wall, other) = setup();
                    let (a0, _) = ends(&b, wall);
                    let (o0, _) = ends(&b, other);
                    b.select(&[wall]);
                    let ctx = b.ctx.clone();
                    b.app
                        .run_command(&ctx, crate::commands::Command::Move, None);
                    let base = near(&b, a0);
                    let shown_base = clicks(&mut b, base);
                    let based = b.app.diag_doing().following;
                    let target = near(&b, o0);
                    let shown_target = clicks(&mut b, target);
                    let placed = b.app.plan.modal.is_none();
                    let (a1, _) = ends(&b, wall);
                    // the move taken against the one between the markers
                    let err = match (shown_base, shown_target) {
                        (Some(m0), Some(m1)) => {
                            format!("{:.6} m", ((a1 - a0) - (m1 - m0)).length())
                        }
                        _ => "nessun marcatore".into(),
                    };
                    // a wall's first point
                    let (mut w, _, other) = setup();
                    let (o0, _) = ends(&w, other);
                    let i = crate::planview::Tool::ALL
                        .iter()
                        .position(|x| *x == crate::planview::Tool::Wall)
                        .unwrap();
                    let ctx = w.ctx.clone();
                    w.app.run_action(&ctx, &format!("tool:{i}"));
                    let at = near(&w, o0);
                    let shown = clicks(&mut w, at);
                    let first = w.app.plan.pending;
                    eprintln!(
                        "DF1S {name} | fotogramma {:.0} ms | {pat} | Sposta: base {based} posato {placed} scarto dai marcatori {} | muro: primo punto {}",
                        dt * 1000.0,
                        if placed { err } else { "-".into() },
                        first.map_or("non preso".into(), |p| format!("scarto dal marcatore {}", gap(shown, p)))
                    );
                }
            }
        }
    }
}
