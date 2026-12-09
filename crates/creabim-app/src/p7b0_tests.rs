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

/// DF-3: Save, Save as and the recovery copy write only what is
/// confirmed. During a command Save saves nothing and says so (as
/// AutoCAD); closing, the command is taken back before the project is
/// written.
mod df3_save {
    use super::*;

    /// The ways a command holds something not confirmed in the project.
    #[derive(Clone, Copy, Debug)]
    enum Pending {
        Move,
        Duplicate,
        CtrlCopies,
    }

    fn start(b: &mut Bench, wall: ElementId, how: Pending) {
        let ctx = b.ctx.clone();
        match how {
            Pending::Move => {
                moving(b, wall);
            }
            Pending::Duplicate => {
                b.select(&[wall]);
                b.app
                    .run_command(&ctx, crate::commands::Command::Duplicate, None);
                for p in path(egui::Pos2::new(600.0, 500.0), 5) {
                    b.hover(p);
                }
            }
            Pending::CtrlCopies => {
                moving(b, wall);
                let ctrl = egui::Modifiers {
                    ctrl: true,
                    command: true,
                    ..Default::default()
                };
                b.frame_with(vec![], ctrl);
                b.frame_with(vec![], Default::default());
                b.hover(egui::Pos2::new(640.0, 560.0));
            }
        }
        assert!(
            b.app.unconfirmed(),
            "{how:?}: something not confirmed shows"
        );
    }

    const ALL: [Pending; 3] = [Pending::Move, Pending::Duplicate, Pending::CtrlCopies];

    #[test]
    fn save_during_a_command_writes_nothing_and_says_so() {
        for how in ALL {
            let (mut b, wall) = house_and_wall();
            let dir = scratch(&format!("df3-save-{how:?}"));
            let file = dir.join("p.creabim");
            b.app.path = file.display().to_string();
            b.app.save_file().unwrap();
            let on_disk = creabim_store::open(&file).unwrap().model().clone();
            start(&mut b, wall, how);
            let ctx = b.ctx.clone();
            // (Save as asks for a name first, which the bench can't give:
            // it is refused before the file picker, as Save is)
            b.app.run_action(&ctx, "save");
            assert!(
                creabim_store::open(&file).unwrap().model() == &on_disk,
                "{how:?}: the file is as it was"
            );
            assert!(b.app.unconfirmed(), "{how:?}: the command goes on");
            assert!(
                b.app.status.contains("not saved"),
                "{how:?}: it says so ({:?})",
                b.app.status
            );
            esc_until_over(&mut b);
            let ctx = b.ctx.clone();
            b.app.run_action(&ctx, "save");
            assert!(
                creabim_store::open(&file).unwrap().model() == b.app.doc.model(),
                "{how:?}: after Esc, Save saves the project"
            );
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    #[test]
    fn the_recovery_copy_and_the_close_save_hold_only_what_was_confirmed() {
        for how in ALL {
            for close in [false, true] {
                let (mut b, wall) = house_and_wall();
                let dir = scratch(&format!("df3-exit-{how:?}-{close}"));
                let file = dir.join("p.creabim");
                b.app.path = file.display().to_string();
                b.app.save_file().unwrap();
                // a move placed: confirmed, not saved
                let ctx = b.ctx.clone();
                b.select(&[wall]);
                b.app
                    .run_command(&ctx, crate::commands::Command::Move, None);
                b.click(egui::Pos2::new(600.0, 500.0));
                b.click(egui::Pos2::new(620.0, 500.0));
                assert!(b.app.plan.modal.is_none());
                let confirmed = b.app.doc.model().clone();
                start(&mut b, wall, how);
                let written = if close {
                    // the Save the changes window, Save pressed
                    b.app.close_ask = true;
                    b.app.close_do(&ctx, "save");
                    b.app.save_file().unwrap();
                    file.clone()
                } else {
                    b.app.recovery_copy();
                    dir.join("p.recovered.creabim")
                };
                let saved = creabim_store::open(&written).unwrap();
                assert!(
                    saved.model() == &confirmed,
                    "{how:?}, close {close}: what is written is what was confirmed"
                );
                let _ = std::fs::remove_dir_all(&dir);
            }
        }
    }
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
        // the point is taken as the button goes down (DF-1): the press
        // moves the command on
        let line = |what: &str| {
            text.lines()
                .find(|l| l.contains(what))
                .unwrap_or_else(|| panic!("{what}\n{text}"))
                .to_string()
        };
        let press = line("· pressione a");
        for want in [
            "comando Move",
            "snap mostrato nel fotogramma prima: Endpoint",
            "stato del comando cambiato: sì",
        ] {
            assert!(press.contains(want), "{want}\n{text}");
        }
        assert!(line("· rilascio a").contains("clic per egui: sì"), "{text}");
        assert!(
            text.contains("Riepilogo: 1 pressioni, 1 rilasci, 1 contati come clic da egui; clic (pressione e rilascio) senza cambiamento del comando: 0"),
            "{text}"
        );
    }

    /// DF-1, fixed: a Move takes each point as the button goes down, where
    /// it went down, with the snap shown there; a hand that moves while
    /// the button is down, or frames slow enough to make the click last
    /// longer than egui allows, lose no point. Each point is the marker.
    #[test]
    fn move_takes_each_point_as_the_button_goes_down() {
        let ends = |b: &Bench, id: ElementId| match &b.app.doc.model().get(id).unwrap().kind {
            ElementKind::Wall(w) => (w.start, w.end),
            _ => unreachable!(),
        };
        for (pat, dt) in [
            (
                "mano che trema di 8 punti tra pressione e rilascio",
                1.0 / 60.0,
            ),
            ("pressione e rilascio in fotogrammi diversi", 1.0),
            ("pressione tenuta 3 fotogrammi", 0.5),
            ("pressione e rilascio nello stesso fotogramma", 1.0 / 60.0),
        ] {
            let (mut b, wall) = house_and_wall();
            let other = b
                .app
                .doc
                .model()
                .iter()
                .filter(|e| matches!(e.kind, ElementKind::Wall(_)) && e.id != wall)
                .map(|e| e.id)
                .last()
                .unwrap();
            let (a0, _) = ends(&b, wall);
            let (o0, _) = ends(&b, other);
            b.dt = dt;
            b.select(&[wall]);
            let ctx = b.ctx.clone();
            b.app
                .run_command(&ctx, crate::commands::Command::Move, None);
            let mut shown = vec![];
            for p in [a0, o0] {
                let at = b.on_screen(p) + egui::vec2(3.0, 2.0);
                b.hover(at + egui::vec2(-30.0, 0.0));
                b.hover(at);
                shown.push(
                    crate::snaps::last_mark()
                        .map(|m| b.in_model(m))
                        .expect("a marker"),
                );
                for f in patterns(at).into_iter().find(|(n, _)| *n == pat).unwrap().1 {
                    b.frame(f);
                }
            }
            assert!(
                b.app.plan.modal.is_none(),
                "{pat}, {dt} s: both points taken, placed"
            );
            let (a1, _) = ends(&b, wall);
            let err = ((a1 - a0) - (shown[1] - shown[0])).length();
            assert!(
                err < 1e-5,
                "{pat}, {dt} s: moved by the markers' difference (off by {err} m)"
            );
        }
    }

    /// DF-1: a Move armed from its button starts as the pointer comes into
    /// the plan; a press in that very frame is its base point, not lost.
    #[test]
    fn a_press_as_the_move_starts_is_its_base_point() {
        let (mut b, wall) = house_and_wall();
        b.select(&[wall]);
        let ctx = b.ctx.clone();
        b.app
            .run_command(&ctx, crate::commands::Command::Move, None);
        assert!(b.app.plan.modal.is_none(), "armed, waiting for a view");
        let p = egui::Pos2::new(600.0, 500.0);
        b.frame(vec![
            egui::Event::PointerMoved(p),
            egui::Event::PointerButton {
                pos: p,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ]);
        b.button(p, egui::PointerButton::Primary, false);
        b.hover(p + egui::vec2(30.0, 0.0));
        assert!(b.app.diag_doing().following, "the base point was taken");
        esc_until_over(&mut b);
    }

    /// DF-1: the press that places a Move is the Move's. Its release over
    /// another element selects nothing, and a hand that drags on while
    /// it is held draws no selection window.
    #[test]
    fn the_press_that_places_a_move_selects_nothing_after() {
        for drag in [false, true] {
            let (mut b, wall) = house_and_wall();
            b.select(&[wall]);
            let ctx = b.ctx.clone();
            b.app
                .run_command(&ctx, crate::commands::Command::Move, None);
            b.click(egui::Pos2::new(600.0, 500.0));
            // place it over the house, where other walls are
            let to = egui::Pos2::new(640.0, 540.0);
            b.hover(to);
            b.button(to, egui::PointerButton::Primary, true);
            assert!(b.app.plan.modal.is_none(), "placed as the button went down");
            let mut at = to;
            if drag {
                for _ in 0..6 {
                    at += egui::vec2(15.0, 12.0);
                    b.hover(at);
                }
            }
            b.button(at, egui::PointerButton::Primary, false);
            b.frame(vec![]);
            b.frame(vec![]);
            assert_eq!(
                b.app.selection.all(),
                vec![wall],
                "drag {drag}: the moved wall stays selected, nothing else"
            );
        }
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

/// B-0: today's behaviour of the commands, fixed by tests before P-7
/// phase B touches the way they show what they would do (R1-R3, S4, D2).
/// They go through the whole app in the bench, as the user does, so that
/// they hold whatever B-1 changes underneath.
mod riferimenti {
    use super::*;
    use crate::commands::Command;

    fn elements(b: &Bench) -> Vec<Element> {
        b.app.doc.model().iter().cloned().collect()
    }

    /// The points clicked, one per stage, near the wall.
    pub(super) const POINTS: [egui::Pos2; 4] = [
        egui::Pos2::new(600.0, 500.0),
        egui::Pos2::new(660.0, 520.0),
        egui::Pos2::new(630.0, 580.0),
        egui::Pos2::new(700.0, 560.0),
    ];

    pub(super) fn start(b: &mut Bench, wall: ElementId, c: Command) {
        b.select(&[wall]);
        let ctx = b.ctx.clone();
        // armed from the command, it starts as the pointer enters the plan
        b.app.run_command(&ctx, c, None);
        b.hover(egui::Pos2::new(540.0, 450.0));
    }

    /// A click at `p`, the hand coming from a little way off.
    pub(super) fn stage_click(b: &mut Bench, p: egui::Pos2) {
        b.hover(p + egui::vec2(-5.0, 3.0));
        b.click(p);
    }

    /// How many clicks the command takes to finish on the wall.
    pub(super) fn clicks_to_finish(c: Command) -> usize {
        let (mut b, wall) = house_and_wall();
        start(&mut b, wall, c);
        for (n, p) in POINTS.iter().enumerate() {
            stage_click(&mut b, *p);
            if b.app.plan.modal.is_none() {
                return n + 1;
            }
        }
        panic!("{c:?} not finished after {} clicks", POINTS.len());
    }

    /// R1: Esc in every stage of every command leaves the project as it
    /// was, with the same undo list and nothing left of the command.
    #[test]
    fn esc_in_every_stage_leaves_the_project_as_it_was() {
        esc_in_every_stage();
    }

    /// R1 with the classic preview (D5).
    #[test]
    fn esc_in_every_stage_leaves_the_project_as_it_was_classic_preview() {
        crate::modal::TEST_CLASSIC_PREVIEW.with(|c| c.set(Some(true)));
        esc_in_every_stage();
    }

    fn esc_in_every_stage() {
        for c in [
            Command::Move,
            Command::Rotate,
            Command::Scale,
            Command::Mirror,
            Command::Offset,
        ] {
            let n = clicks_to_finish(c);
            for k in 0..n {
                let (mut b, wall) = house_and_wall();
                let before = elements(&b);
                let steps = b.app.doc.undo_steps().len();
                start(&mut b, wall, c);
                for p in &POINTS[..k] {
                    stage_click(&mut b, *p);
                }
                // the pointer moved on: the command shows what it would do
                b.hover(POINTS[k] + egui::vec2(10.0, 7.0));
                esc_until_over(&mut b);
                assert!(b.app.plan.modal.is_none(), "{c:?}, stage {k}: Esc ends it");
                assert!(
                    elements(&b) == before,
                    "{c:?}, stage {k}: the project is as it was"
                );
                assert_eq!(
                    b.app.doc.undo_steps().len(),
                    steps,
                    "{c:?}, stage {k}: no step left"
                );
                assert!(
                    !b.app.unconfirmed(),
                    "{c:?}, stage {k}: nothing unconfirmed"
                );
            }
        }
    }

    /// R2: a command confirmed is one undo step; Undo takes the project
    /// back exactly, Redo forward exactly; two commands in a row are two
    /// steps.
    #[test]
    fn each_confirmed_command_is_one_step_undone_and_redone_exactly() {
        one_step_each();
    }

    /// R2 with the classic preview (D5).
    #[test]
    fn each_confirmed_command_is_one_step_undone_and_redone_exactly_classic_preview() {
        crate::modal::TEST_CLASSIC_PREVIEW.with(|c| c.set(Some(true)));
        one_step_each();
    }

    fn one_step_each() {
        for c in [
            Command::Move,
            Command::Rotate,
            Command::Scale,
            Command::Mirror,
            Command::Offset,
        ] {
            let n = clicks_to_finish(c);
            let (mut b, wall) = house_and_wall();
            let before = elements(&b);
            let steps = b.app.doc.undo_steps().len();
            let ctx = b.ctx.clone();
            start(&mut b, wall, c);
            for p in &POINTS[..n] {
                stage_click(&mut b, *p);
            }
            let once = elements(&b);
            assert!(
                once != before,
                "{c:?} changed something ({n} clicks; {:?})",
                b.app.plan.status
            );
            assert_eq!(b.app.doc.undo_steps().len(), steps + 1, "{c:?}: one step");
            // the same again, on what is selected now
            let wall_now = b.app.selection.all().first().copied().unwrap_or(wall);
            start(&mut b, wall_now, c);
            for p in &POINTS[..n] {
                stage_click(&mut b, *p);
            }
            let twice = elements(&b);
            assert_eq!(b.app.doc.undo_steps().len(), steps + 2, "{c:?}: two steps");
            b.app.run_command(&ctx, Command::Undo, None);
            assert!(
                elements(&b) == once,
                "{c:?}: Undo takes back the second only"
            );
            b.app.run_command(&ctx, Command::Undo, None);
            assert!(elements(&b) == before, "{c:?}: and then the first");
            b.app.run_command(&ctx, Command::Redo, None);
            assert!(elements(&b) == once, "{c:?}: Redo puts back the first");
            b.app.run_command(&ctx, Command::Redo, None);
            assert!(elements(&b) == twice, "{c:?}: and the second");
        }
    }

    /// R3 and D2: during Move the readout says how far the pointer takes
    /// the selection, the same figure as the move shown; a length typed
    /// goes exactly that far along the pointer's way, and Enter places it.
    #[test]
    fn move_reads_out_the_distance_and_a_typed_length_goes_exactly_that_far() {
        let (mut b, wall) = house_and_wall();
        let a0 = match &b.app.doc.model().get(wall).unwrap().kind {
            ElementKind::Wall(w) => w.start,
            _ => unreachable!(),
        };
        start(&mut b, wall, Command::Move);
        b.click(POINTS[0]);
        b.hover(POINTS[0] + egui::vec2(40.0, 0.0));
        let m = b.app.plan.modal.as_ref().unwrap();
        let d = m.delta();
        assert!(d.length() > 0.0);
        let status = b.app.plan.status.clone().unwrap_or_default();
        assert!(
            status.contains(&crate::units::len(d.length())),
            "the readout {status:?} says {}",
            crate::units::len(d.length())
        );
        let way = d.truncate().normalize();
        b.frame(vec![egui::Event::Text("2m".into())]);
        b.frame(vec![key(egui::Key::Enter)]);
        b.frame(vec![]);
        assert!(b.app.plan.modal.is_none(), "Enter places it");
        let a1 = match &b.app.doc.model().get(wall).unwrap().kind {
            ElementKind::Wall(w) => w.start,
            _ => unreachable!(),
        };
        assert!(
            ((a1 - a0) - way * 2.0).length() < 1e-9,
            "moved {:?}, wanted 2 m along {way:?}",
            a1 - a0
        );
    }

    /// R3: Ctrl during Move leaves a copy at each click (the wall with
    /// what it hosts), one undo step each.
    #[test]
    fn ctrl_during_move_leaves_a_copy_at_each_click() {
        let (mut b, wall) = house_and_wall();
        let n0 = b.app.doc.model().iter().count();
        let steps = b.app.doc.undo_steps().len();
        start(&mut b, wall, Command::Move);
        b.click(POINTS[0]);
        let ctrl = egui::Modifiers {
            ctrl: true,
            command: true,
            ..Default::default()
        };
        b.frame_with(vec![egui::Event::PointerMoved(POINTS[1])], ctrl);
        b.frame_with(vec![], ctrl);
        b.click(POINTS[1]);
        b.click(POINTS[2]);
        b.frame_with(vec![], egui::Modifiers::NONE);
        esc_until_over(&mut b);
        let n1 = b.app.doc.model().iter().count();
        // the wall copied with what it hosts, twice: one step per click
        let added = n1 - n0;
        assert!(
            added >= 2 && added % 2 == 0,
            "copies left: {added} elements"
        );
        assert_eq!(
            b.app.doc.undo_steps().len() - steps,
            2,
            "one step per click"
        );
    }

    /// The command on the wall with its clicks, the pointer leaving the
    /// plan (to another view, out of the window) after `away_after` of
    /// them and coming back; what is left in the project.
    fn with_pointer_away(c: Command, away_after: Option<usize>) -> (String, usize) {
        let n = clicks_to_finish(c);
        let (mut b, wall) = house_and_wall();
        let steps = b.app.doc.undo_steps().len();
        start(&mut b, wall, c);
        for (k, p) in POINTS[..n].iter().enumerate() {
            if away_after == Some(k) {
                b.hover(*p + egui::vec2(10.0, 7.0));
                let showing = elements(&b);
                let mode = b.app.plan.modal.as_ref().map(|m| m.mode);
                for _ in 0..3 {
                    b.frame(vec![egui::Event::PointerGone]);
                }
                assert_eq!(
                    b.app.plan.modal.as_ref().map(|m| m.mode),
                    mode,
                    "{c:?}, stage {k}: the command goes on with the pointer away"
                );
                assert!(
                    elements(&b) == showing,
                    "{c:?}, stage {k}: the pointer away changes nothing"
                );
            }
            stage_click(&mut b, *p);
        }
        assert!(b.app.plan.modal.is_none(), "{c:?}: finished");
        // each run's house has ids of its own: compared by the elements'
        // order, every coordinate as it is
        let model = b.app.doc.model();
        (
            by_order(model, &format!("{:?}", model.iter().collect::<Vec<_>>())),
            b.app.doc.undo_steps().len() - steps,
        )
    }

    /// R5 (as far as the bench goes: it draws no 3D view): the pointer
    /// leaving the plan in any stage of a command and coming back changes
    /// nothing; the command finishes as if it had not left, in one step.
    #[test]
    fn the_pointer_leaving_the_plan_and_back_changes_nothing() {
        for c in [
            Command::Move,
            Command::Rotate,
            Command::Scale,
            Command::Mirror,
            Command::Offset,
        ] {
            let (want, steps) = with_pointer_away(c, None);
            assert_eq!(steps, 1, "{c:?}: one step");
            for k in 0..clicks_to_finish(c) {
                let (got, steps) = with_pointer_away(c, Some(k));
                assert!(got == want, "{c:?}, away at stage {k}: the same result");
                assert_eq!(steps, 1, "{c:?}, away at stage {k}: one step");
            }
        }
    }

    /// S4: F3 (OSNAP off and on again) in the middle of Move: on, the
    /// pointer near a wall's end shows a marker; off, none; on again, the
    /// same marker as before.
    #[test]
    fn f3_during_move_turns_the_snaps_off_and_on() {
        let (mut b, wall) = house_and_wall();
        let end = match &b.app.doc.model().get(wall).unwrap().kind {
            ElementKind::Wall(w) => w.start,
            _ => unreachable!(),
        };
        let near = b.on_screen(end) + egui::vec2(3.0, 2.0);
        assert!(b.app.plan.snap.on, "OSNAP starts on");
        start(&mut b, wall, Command::Move);
        let ctx = b.ctx.clone();
        let settle = |b: &mut Bench| {
            b.hover(near + egui::vec2(-20.0, 0.0));
            b.hover(near + egui::vec2(-0.5, 0.0));
            b.hover(near);
            crate::snaps::last_mark().map(|m| b.in_model(m))
        };
        let shown = settle(&mut b);
        let at = shown.expect("OSNAP on: a marker near the wall's end");
        assert!(
            at.distance(end) < 0.5,
            "the marker {at:?} is by the end {end:?}"
        );
        b.app.run_action(&ctx, "snap.on");
        assert!(!b.app.plan.snap.on);
        let off = settle(&mut b);
        assert!(off.is_none(), "OSNAP off: no marker ({off:?})");
        b.app.run_action(&ctx, "snap.on");
        assert!(b.app.plan.snap.on);
        let back = settle(&mut b);
        assert!(
            back.is_some_and(|p| p.distance(at) < 1e-6),
            "OSNAP on again: the same marker ({back:?}, before {at:?})"
        );
        esc_until_over(&mut b);
    }
}

/// D6, exploration (printed): during Move of a wall, the walls joined to
/// it follow. Near the end of a following wall where it is now, and where
/// it was before the move: is there a snap marker, and where?
#[test]
#[ignore = "exploration for D6: run with --ignored --nocapture"]
fn esplora_snap_dei_muri_che_seguono() {
    use crate::commands::Command;
    let wall_of = |b: &Bench, id: ElementId| match &b.app.doc.model().get(id).unwrap().kind {
        ElementKind::Wall(w) => (w.start, w.end),
        _ => unreachable!(),
    };
    let (mut b, wall) = house_and_wall();
    let (a0, e0) = wall_of(&b, wall);
    // a wall joined at one of its ends, and which of its ends
    let (other, at_start, joint) = b
        .app
        .doc
        .model()
        .iter()
        .filter(|e| e.id != wall)
        .find_map(|e| match &e.kind {
            ElementKind::Wall(w) => [a0, e0].into_iter().find_map(|p| {
                if w.start.distance(p) < 1e-6 {
                    Some((e.id, true, p))
                } else if w.end.distance(p) < 1e-6 {
                    Some((e.id, false, p))
                } else {
                    None
                }
            }),
            _ => None,
        })
        .expect("a wall joined at an end");
    let ctx = b.ctx.clone();
    b.select(&[wall]);
    b.app.run_command(&ctx, Command::Move, None);
    let base = b.on_screen(joint) + egui::vec2(40.0, 40.0);
    b.hover(base + egui::vec2(-10.0, 0.0));
    b.click(base);
    // the wall moved across its own length's direction, by 60 points
    let way = (e0 - a0).perp().normalize();
    let target = base + egui::vec2(way.x as f32, -way.y as f32) * 60.0;
    b.hover(target + egui::vec2(-3.0, 0.0));
    b.hover(target);
    let (s1, t1) = wall_of(&b, other);
    let walls: Vec<_> = b
        .app
        .doc
        .model()
        .iter()
        .filter_map(|e| match &e.kind {
            ElementKind::Wall(w) => Some((w.start, w.end, w.thickness)),
            _ => None,
        })
        .collect();
    eprintln!("D6 muri: {walls:?}");
    let now = if at_start { s1 } else { t1 };
    eprintln!(
        "D6 muro che segue: estremo prima {joint:?}, adesso {now:?} (spostato di {:.3} m)",
        now.distance(joint)
    );
    for (name, p) in [("posizione attuale", now), ("posizione iniziale", joint)] {
        let at = b.on_screen(p) + egui::vec2(3.0, 2.0);
        b.hover(at + egui::vec2(-12.0, 0.0));
        b.hover(at);
        let _one = crate::diag::ONE.lock().unwrap_or_else(|e| e.into_inner());
        crate::diag::set_enabled(true);
        b.hover(at);
        let kind = crate::diag::recent(1e9)
            .last()
            .and_then(|f| f.snap_shown)
            .map(|s| s.1);
        crate::diag::set_enabled(false);
        let mark = crate::snaps::last_mark().map(|m| b.in_model(m));
        eprintln!(
            "D6 cursore vicino alla {name}: tipo {kind:?}, marcatore {}",
            mark.map_or("nessuno".into(), |m| format!(
                "a {m:?}, a {:.3} m dalla posizione attuale e {:.3} m da quella iniziale",
                m.distance(now),
                m.distance(joint)
            ))
        );
    }
    // the same move placed: the command over, near the same two places
    b.click(target);
    assert!(b.app.plan.modal.is_none(), "placed");
    // another Move, of a wall far away, to see the snaps of the plan now
    let far = b
        .app
        .doc
        .model()
        .iter()
        .filter(|e| matches!(e.kind, ElementKind::Wall(_)) && e.id != wall && e.id != other)
        .last()
        .unwrap()
        .id;
    b.select(&[far]);
    b.app.run_command(&ctx, Command::Move, None);
    for (name, p) in [("posizione attuale", now), ("posizione iniziale", joint)] {
        let at = b.on_screen(p) + egui::vec2(3.0, 2.0);
        b.hover(at + egui::vec2(-12.0, 0.0));
        let _one = crate::diag::ONE.lock().unwrap_or_else(|e| e.into_inner());
        crate::diag::set_enabled(true);
        b.hover(at);
        let kind = crate::diag::recent(1e9)
            .last()
            .and_then(|f| f.snap_shown)
            .map(|s| s.1);
        crate::diag::set_enabled(false);
        let mark = crate::snaps::last_mark().map(|m| b.in_model(m));
        eprintln!(
            "D6 comando finito, nuovo Sposta di un altro muro, cursore vicino alla {name}: tipo {kind:?}, marcatore {mark:?}"
        );
    }
}

/// DF-3, probe (printed): Save during Move, as the user gives it (the
/// Save command). Before the fix it wrote the wall where the preview
/// showed it and marked the project saved, and the recovery copy at exit
/// wrote it there too; since the fix, Save writes nothing during the
/// command and the recovery copy holds only what was confirmed.
#[test]
#[ignore = "probe of DF-3: run with --ignored --nocapture"]
fn sonda_df3_salva_durante_sposta() {
    let (mut b, wall) = house_and_wall();
    let dir = scratch("df3");
    b.app.path = dir.join("p.creabim").display().to_string();
    b.app.save_file().unwrap();
    let original = b.app.doc.model().get(wall).cloned().unwrap();
    moving(&mut b, wall);
    let shown = b.app.doc.model().get(wall).cloned().unwrap();
    assert!(shown != original, "the preview moved the wall");
    let ctx = b.ctx.clone();
    b.app.run_action(&ctx, "save");
    let saved = b.app.status.clone();
    let file = wall_in(&dir.join("p.creabim"), wall).unwrap();
    eprintln!(
        "DF3 salva durante Sposta: messaggio {saved:?}; nel file il muro è {}; progetto segnato da salvare: {}",
        if file == shown {
            "nella posizione provvisoria"
        } else if file == original {
            "nella posizione originale"
        } else {
            "altrove"
        },
        b.app.unsaved()
    );
    esc_until_over(&mut b);
    eprintln!(
        "DF3 dopo Esc: muro nel progetto = originale {}; progetto segnato da salvare: {}",
        b.app.doc.model().get(wall) == Some(&original),
        b.app.unsaved()
    );
    // the recovery copy at exit, while a Move shows its preview
    moving(&mut b, wall);
    b.app.recovery_copy();
    let rec = wall_in(&dir.join("p.recovered.creabim"), wall);
    eprintln!(
        "DF3 copia di recupero durante Sposta: {}",
        match rec {
            None => "non scritta".to_string(),
            Some(w) if w == original => "muro nella posizione originale".into(),
            Some(_) => "muro in una posizione non confermata".into(),
        }
    );
    esc_until_over(&mut b);
    let _ = std::fs::remove_dir_all(&dir);
}

/// P-7 E1 and E2 (docs/prestazioni/p7-piano.md, 5.1): what a command
/// shows while it follows the pointer is what it confirms there. Checked
/// on the drawing the plan was really drawn from ([`super::SHOWN_PLAN`]),
/// in its canonical form ([`plan_canon`]), exactly: no tolerance.
///
/// Two checks, frame by frame:
/// - the drawing shown is the whole plan of the model shown, built again
///   from nothing (B-1 will draw from a model of the preview: this is
///   where it is checked to be drawn whole and up to date);
/// - clicked where the pointer is, the confirmed project draws exactly
///   what was shown, and is the model that was shown, element by element.
mod equivalenza {
    use super::riferimenti::{clicks_to_finish, stage_click, POINTS};
    use super::*;
    use crate::commands::Command;
    use creabim_geom::plan::PlanItem;

    /// The model the plan is drawn from now: the document's model, which
    /// is the preview while a command shows one (B-1), or (classic
    /// preview) the project with the preview written in it.
    pub(super) fn model_shown(b: &Bench) -> creabim_core::Model {
        b.app.doc.model().clone()
    }

    /// The drawing the plan in front was drawn from at the last frame.
    pub(super) fn drawn(b: &Bench) -> Vec<PlanItem> {
        let (view, d) = crate::app::SHOWN_PLAN
            .with(|s| s.borrow().clone())
            .expect("the plan was drawn");
        assert_eq!(Some(view), b.app.active_view, "the plan in front");
        plan_canon(&d)
    }

    /// The whole plan in front of `model`, built from nothing.
    pub(super) fn whole(b: &Bench, model: &creabim_core::Model) -> Vec<PlanItem> {
        let view = b.app.active_view.unwrap();
        plan_canon(
            &creabim_geom::section::view_drawing_with(model, view, false).expect("the plan draws"),
        )
    }

    /// The first difference between two drawings, to say what it is.
    pub(super) fn first_difference(a: &[PlanItem], b: &[PlanItem]) -> String {
        if a.len() != b.len() {
            return format!("{} items against {}", a.len(), b.len());
        }
        a.iter()
            .zip(b)
            .position(|(x, y)| x != y)
            .map(|k| format!("item {k}: {:?}\n  against {:?}", a[k], b[k]))
            .unwrap_or_default()
    }

    /// The drawing of the last frame is the whole plan of the model shown.
    pub(super) fn drawn_whole(b: &Bench, what: &str) -> Vec<PlanItem> {
        let shown = drawn(b);
        let full = whole(b, &model_shown(b));
        assert!(
            shown == full,
            "{what}: the drawing shown is not the whole plan of the model shown: {}",
            first_difference(&shown, &full)
        );
        shown
    }

    #[derive(Clone, Copy, Debug)]
    pub(super) enum Scene {
        /// A wall of the starter house: the walls joined to it follow.
        HouseWall,
        /// A wall of the house of layered walls.
        LayeredWall,
        /// Everything built on the ground floor of the starter house.
        HouseMixed,
        /// A drafted line beside the starter house.
        Line,
    }

    pub(super) fn scene(s: Scene) -> (Bench, Vec<ElementId>) {
        use crate::app::diagui::BimSet;
        CHECK_ONLY.with(|c| c.set(true));
        match s {
            Scene::HouseWall => {
                let (b, wall) = house_and_wall();
                (b, vec![wall])
            }
            Scene::LayeredWall => {
                let mut b = Bench::new(creabim_core::sample::layered_house());
                assert!(b.app.select_test_bim(BimSet::Walls) > 0);
                let wall = b.app.selection.all()[0];
                (b, vec![wall])
            }
            Scene::HouseMixed => {
                let mut b = Bench::new(creabim_core::starter::starter_house());
                assert!(b.app.select_test_bim(BimSet::Mixed) > 1);
                let all = b.app.selection.all();
                (b, all)
            }
            Scene::Line => {
                let mut b = Bench::new(creabim_core::starter::starter_house());
                let ids = add_lines(&mut b.app, 3);
                (b, ids[1..2].to_vec())
            }
        }
    }

    /// The command started on `ids` and its points but the last clicked,
    /// each frame checked; then the pointer brought to `at`.
    pub(super) fn up_to_last(
        b: &mut Bench,
        ids: &[ElementId],
        c: Command,
        stages: usize,
        at: egui::Pos2,
    ) {
        b.select(ids);
        let ctx = b.ctx.clone();
        b.app.run_command(&ctx, c, None);
        b.hover(egui::Pos2::new(540.0, 450.0));
        drawn_whole(b, &format!("{c:?}, started"));
        for (k, p) in POINTS[..stages - 1].iter().enumerate() {
            stage_click(b, *p);
            drawn_whole(b, &format!("{c:?}, point {}", k + 1));
        }
        b.hover(at + egui::vec2(-9.0, 4.0));
        b.hover(at);
        // the plan shows the preview a frame late (see
        // the_plan_follows_the_preview_one_frame_late): the mouse still, it
        // has caught up
        b.frame(vec![]);
        assert!(
            b.app.plan.modal.is_some(),
            "{c:?} on {} elements: still running ({:?})",
            ids.len(),
            b.app.plan.status
        );
    }

    /// E1 and E2 for `c` on `scene`: for each of a few last points, what
    /// is shown before the click is what is confirmed by it.
    fn shown_is_confirmed(s: Scene, c: Command, stages: usize) {
        let lasts = [
            POINTS[stages - 1],
            POINTS[stages - 1] + egui::vec2(83.0, -41.0),
            POINTS[stages - 1] + egui::vec2(-57.0, 66.0),
        ];
        for at in lasts {
            let what = format!("{s:?}, {c:?}, last point at {at:?}");
            let (mut b, ids) = scene(s);
            let before = b.app.doc.model().clone();
            up_to_last(&mut b, &ids, c, stages, at);
            let shown = drawn_whole(&b, &what);
            let model = model_shown(&b);
            assert!(
                shown != whole(&b, &before),
                "{what}: the command shows a change"
            );
            b.click(at);
            assert!(b.app.plan.modal.is_none(), "{what}: the click confirms it");
            let confirmed = b.app.doc.model().clone();
            let after = whole(&b, &confirmed);
            assert!(
                shown == after,
                "{what}: the confirmed project does not draw what was shown: {}",
                first_difference(&shown, &after)
            );
            let a: Vec<&Element> = model.iter().collect();
            let z: Vec<&Element> = confirmed.iter().collect();
            assert!(a == z, "{what}: the model confirmed is the model shown");
            drawn_whole(&b, &format!("{what}, after the click"));
        }
    }

    /// Mirror refuses the whole mixed group of the starter house today
    /// ("references missing element"), though Move, Rotate and Scale take
    /// it: noted in docs/difetti-prioritari.md (OS-1), not changed here.
    pub(super) fn refused(s: Scene, c: Command) -> bool {
        matches!(s, Scene::HouseMixed) && c == Command::Mirror
    }

    /// The items of `d` drawn for `id`, in their order.
    fn items_of(d: &[PlanItem], id: ElementId) -> Vec<&PlanItem> {
        d.iter().filter(|i| i.id() == id).collect()
    }

    /// B-0 point 4: every element outside *T* ([`creabim_geom::reach`])
    /// draws exactly as before the command; *T* is not the whole plan.
    fn outside_t_draws_the_same(s: Scene, c: Command) {
        let stages = clicks_to_finish(c);
        let at = POINTS[stages - 1] + egui::vec2(83.0, -41.0);
        let what = format!("{s:?}, {c:?}");
        let (mut b, ids) = scene(s);
        let before = b.app.doc.model().clone();
        let view = b.app.active_view.unwrap();
        let fondo = creabim_geom::section::view_drawing_with(&before, view, false).unwrap();
        up_to_last(&mut b, &ids, c, stages, at);
        b.click(at);
        assert!(b.app.plan.modal.is_none(), "{what}: confirmed");
        let after = b.app.doc.model().clone();
        let t = creabim_geom::reach::reach(&before, &after, &fondo);
        let (d0, d1) = (plan_canon(&fondo), whole(&b, &after));
        let drawn: std::collections::BTreeSet<ElementId> =
            d0.iter().chain(&d1).map(|i| i.id()).collect();
        for id in drawn.iter().filter(|id| !t.contains(id)) {
            let (a, z) = (items_of(&d0, *id), items_of(&d1, *id));
            assert!(
                a == z,
                "{what}: {:?} is outside T and draws differently: {a:?}\n  against {z:?}",
                b.app.doc.model().get(*id).map(|e| &e.name)
            );
        }
        let inside = drawn.iter().filter(|id| t.contains(id)).count();
        assert!(
            inside < drawn.len(),
            "{what}: T holds every element drawn ({inside})"
        );
        eprintln!("{what}: T {inside} of {} elements drawn", drawn.len());
    }

    #[test]
    fn every_element_outside_t_draws_as_before() {
        for s in [
            Scene::HouseWall,
            Scene::LayeredWall,
            Scene::HouseMixed,
            Scene::Line,
        ] {
            for c in [
                Command::Move,
                Command::Rotate,
                Command::Scale,
                Command::Mirror,
                Command::Offset,
            ] {
                if refused(s, c)
                    || (matches!(s, Scene::Line | Scene::HouseMixed) && c == Command::Offset)
                {
                    continue;
                }
                outside_t_draws_the_same(s, c);
            }
        }
    }

    /// Today, as found in B-0: while the pointer moves, the plan shows
    /// the preview of the frame before (the drawing is taken before the
    /// command follows the pointer in the same frame); a frame later, the
    /// mouse still, it shows the preview of now. Pinned as it is ("attuale"
    /// in docs/regressioni.md terms): B-1 must not change what is drawn.
    /// P-6 corrects it (OS-2); this stays as the behaviour with P-6's
    /// switch off (see `p6::the_plan_shows_the_preview_of_the_frame_the_pointer_moved_in`).
    #[test]
    fn the_plan_follows_the_preview_one_frame_late() {
        crate::planview::TEST_SAME_FRAME.with(|t| t.set(Some(false)));
        let (mut b, wall) = house_and_wall();
        b.select(&[wall]);
        let ctx = b.ctx.clone();
        b.app.run_command(&ctx, Command::Move, None);
        b.hover(egui::Pos2::new(540.0, 450.0));
        b.click(POINTS[0]);
        let mut prev = model_shown(&b);
        for p in [egui::Pos2::new(651.0, 524.0), POINTS[1]] {
            b.hover(p);
            let now = model_shown(&b);
            assert!(now.revision() != prev.revision(), "the preview moved");
            let shown = drawn(&b);
            assert!(
                shown == whole(&b, &prev),
                "the frame shows the preview before"
            );
            assert!(shown != whole(&b, &now), "not yet the one of now");
            prev = now;
        }
        b.frame(vec![]);
        assert!(
            drawn(&b) == whole(&b, &prev),
            "a frame later, the one of now"
        );
        crate::planview::TEST_SAME_FRAME.with(|t| t.set(None));
    }

    #[test]
    fn what_move_rotate_scale_mirror_show_is_what_they_confirm() {
        for s in [
            Scene::HouseWall,
            Scene::LayeredWall,
            Scene::HouseMixed,
            Scene::Line,
        ] {
            for c in [
                Command::Move,
                Command::Rotate,
                Command::Scale,
                Command::Mirror,
            ] {
                if refused(s, c) {
                    continue;
                }
                shown_is_confirmed(s, c, clicks_to_finish(c));
            }
        }
    }

    /// E1 and E2 with the classic preview (D5), on the wall of the house.
    #[test]
    fn what_the_classic_preview_shows_is_what_it_confirms() {
        crate::modal::TEST_CLASSIC_PREVIEW.with(|c| c.set(Some(true)));
        for c in [
            Command::Move,
            Command::Rotate,
            Command::Scale,
            Command::Mirror,
            Command::Offset,
        ] {
            shown_is_confirmed(Scene::HouseWall, c, clicks_to_finish(c));
        }
    }

    #[test]
    fn what_offset_shows_is_what_it_confirms() {
        // drafted lines are not offset in a plan (the command says so)
        for s in [Scene::HouseWall, Scene::LayeredWall] {
            shown_is_confirmed(s, Command::Offset, clicks_to_finish(Command::Offset));
        }
    }
}

/// P-7 B-1 (docs/prestazioni/p7-piano.md): the preview is no longer
/// written in the project. R6: while a command follows the pointer, the
/// project as confirmed, its revision and its history do not change, and
/// a copy saved holds the project as it was; confirmed, it is one step
/// and the project is exactly what was shown (E2).
mod b1 {
    use super::riferimenti::{clicks_to_finish, stage_click, start, POINTS};
    use super::*;
    use crate::commands::Command;

    /// The confirmed project, its revision and the number of undo steps.
    fn confirmed(b: &Bench) -> (Vec<Element>, u64, usize) {
        (
            b.app.doc.confirmed().iter().cloned().collect(),
            b.app.doc.confirmed().revision(),
            b.app.doc.undo_steps().len(),
        )
    }

    #[track_caller]
    fn untouched(b: &Bench, was: &(Vec<Element>, u64, usize), what: &str) {
        let now = confirmed(b);
        assert!(now.0 == was.0, "{what}: the project as confirmed changed");
        assert_eq!(now.1, was.1, "{what}: its revision changed");
        assert_eq!(now.2, was.2, "{what}: its history changed");
    }

    /// R6 and E2 for the commands of the reference tests, in every stage.
    #[test]
    fn r6_the_project_does_not_change_before_the_click_that_confirms() {
        for c in [
            Command::Move,
            Command::Rotate,
            Command::Scale,
            Command::Mirror,
            Command::Offset,
        ] {
            let n = clicks_to_finish(c);
            let (mut b, wall) = house_and_wall();
            let was = confirmed(&b);
            start(&mut b, wall, c);
            for (k, p) in POINTS[..n - 1].iter().enumerate() {
                stage_click(&mut b, *p);
                untouched(&b, &was, &format!("{c:?}, point {}", k + 1));
            }
            let last = POINTS[n - 1];
            for (k, p) in path(last + egui::vec2(-40.0, -20.0), 12).iter().enumerate() {
                b.hover(*p);
                untouched(&b, &was, &format!("{c:?}, following, frame {k}"));
            }
            b.hover(last + egui::vec2(-5.0, 3.0));
            b.hover(last);
            b.frame(vec![]);
            assert!(b.app.doc.preview_id().is_some(), "{c:?}: a preview shown");
            assert!(
                b.app.doc.model().iter().ne(b.app.doc.confirmed().iter()),
                "{c:?}: the views show the change"
            );
            untouched(&b, &was, &format!("{c:?}, still"));
            // a copy saved now holds the project as confirmed
            let dir = scratch(&format!("b1-r6-{c:?}"));
            let file = dir.join("p.creabim");
            creabim_store::save(&file, &b.app.doc).unwrap();
            let saved: Vec<Element> = creabim_store::open(&file)
                .unwrap()
                .model()
                .iter()
                .cloned()
                .collect();
            assert!(
                saved == was.0,
                "{c:?}: the copy saved is the project as it was"
            );
            let _ = std::fs::remove_dir_all(&dir);
            let shown: Vec<Element> = b.app.doc.model().iter().cloned().collect();
            b.click(last);
            assert!(b.app.plan.modal.is_none(), "{c:?}: confirmed");
            assert!(b.app.doc.preview_id().is_none(), "{c:?}: no preview left");
            let now = confirmed(&b);
            assert_eq!(now.2, was.2 + 1, "{c:?}: one step");
            assert!(now.0 == shown, "{c:?}: the project is what was shown");
        }
    }

    /// R6 for the copies that follow the pointer with Ctrl during Move:
    /// none is in the project until its click, one step each.
    #[test]
    fn r6_copies_following_the_pointer_are_not_in_the_project() {
        let (mut b, wall) = house_and_wall();
        let was = confirmed(&b);
        start(&mut b, wall, Command::Move);
        b.click(POINTS[0]);
        let ctrl = egui::Modifiers {
            ctrl: true,
            command: true,
            ..Default::default()
        };
        for p in path(POINTS[1], 6) {
            b.frame_with(vec![egui::Event::PointerMoved(p)], ctrl);
            untouched(&b, &was, "a copy following");
        }
        assert!(
            b.app.doc.model().len() > b.app.doc.confirmed().len(),
            "the copy is shown"
        );
        b.frame_with(vec![egui::Event::PointerMoved(POINTS[1])], ctrl);
        b.click(POINTS[1]);
        let one = confirmed(&b);
        assert_eq!(one.2, was.2 + 1, "the click leaves one copy: one step");
        assert!(one.0.len() > was.0.len());
        b.frame_with(vec![egui::Event::PointerMoved(POINTS[2])], ctrl);
        b.frame_with(vec![], ctrl);
        untouched(&b, &one, "the next copy following");
        b.frame_with(vec![], egui::Modifiers::NONE);
        esc_until_over(&mut b);
        untouched(&b, &one, "Esc: the copy left stays, nothing else");
        assert!(b.app.doc.preview_id().is_none());
    }

    /// R6 for a wall dragged by its grip in the plan: the project changes
    /// at the release, one step, to what was shown.
    #[test]
    fn r6_a_grip_drag_changes_the_project_at_the_release() {
        let (mut b, wall) = house_and_wall();
        b.select(&[wall]);
        let mid = match &b.app.doc.model().get(wall).unwrap().kind {
            ElementKind::Wall(x) => x.start + (x.end - x.start) * 0.3,
            _ => unreachable!(),
        };
        let at = b.on_screen(mid);
        let was = confirmed(&b);
        b.hover(at);
        b.button(at, egui::PointerButton::Primary, true);
        for i in 1..10 {
            b.hover(at + egui::vec2(i as f32 * 4.0, i as f32 * 2.0));
            untouched(&b, &was, &format!("dragging, frame {i}"));
        }
        assert!(b.app.plan.grip.is_some(), "the wall is being dragged");
        assert!(b.app.doc.preview_id().is_some(), "a preview shown");
        let shown: Vec<Element> = b.app.doc.model().iter().cloned().collect();
        let end = at + egui::vec2(36.0, 18.0);
        b.button(end, egui::PointerButton::Primary, false);
        b.frame(vec![]);
        assert!(b.app.plan.grip.is_none(), "released");
        let now = confirmed(&b);
        assert_eq!(now.2, was.2 + 1, "one step");
        assert!(now.0 == shown, "the project is what was shown");
        assert!(b.app.doc.preview_id().is_none());
        // Undo and Redo, exactly
        let ctx = b.ctx.clone();
        b.app.run_command(&ctx, Command::Undo, None);
        assert!(confirmed(&b).0 == was.0, "Undo: as it was");
        b.app.run_command(&ctx, Command::Redo, None);
        assert!(confirmed(&b).0 == shown, "Redo: as placed");
    }

    /// A preview no command shows any more (a command dropped without
    /// being ended, as after an internal error) is taken back at the next
    /// frame; one a command shows is left alone.
    #[test]
    fn a_preview_no_command_shows_is_taken_back() {
        let (mut b, wall) = house_and_wall();
        let was = confirmed(&b);
        moving(&mut b, wall);
        assert!(b.app.doc.preview_id().is_some());
        b.app.drop_orphan_preview();
        assert!(b.app.doc.preview_id().is_some(), "the command's own stays");
        // the command dropped as the recovery from an internal error does
        b.app.plan.modal = None;
        b.app.drop_orphan_preview();
        assert!(b.app.doc.preview_id().is_none(), "taken back");
        assert!(
            b.app.doc.model().iter().eq(b.app.doc.confirmed().iter()),
            "the views show the project as confirmed"
        );
        untouched(&b, &was, "nothing confirmed");
    }

    /// D5: the classic preview (as before B-1) still works and gives the
    /// same results: the reference tests R1 and R2 and the equivalence
    /// tests run with it in the tests that follow; here, that it really
    /// is the classic one (a step while following).
    #[test]
    fn the_classic_preview_is_a_step_while_following() {
        crate::modal::TEST_CLASSIC_PREVIEW.with(|c| c.set(Some(true)));
        let (mut b, wall) = house_and_wall();
        let was = confirmed(&b);
        moving(&mut b, wall);
        assert!(b.app.doc.preview_id().is_none(), "no preview of B-1");
        assert_eq!(confirmed(&b).2, was.2 + 1, "a step while following");
        esc_until_over(&mut b);
        // Esc takes the step back: the same elements and history (the
        // revision, as before B-1, is a new one)
        let now = confirmed(&b);
        assert!(now.0 == was.0, "Esc: the project as it was");
        assert_eq!(now.2, was.2, "Esc: the history as it was");
    }
}

/// P-7 fase B-S: snaps kept and snaps that move, DF-4.
#[path = "p7bs_tests.rs"]
mod bs;

/// P-7 fase B-2: the plan of a preview made from the fondo.
#[path = "p7b2_tests.rs"]
mod b2;

/// P-7 fase B-3: the BIM elements drawn again with what is near them.
#[path = "p7b3_tests.rs"]
mod b3;

/// P-7 fase B-4: the 3D view drawn again only where the change reaches.
#[path = "p7b4_tests.rs"]
mod b4;

/// P-7 fase B-5: the plan drawn by the graphics card, the same in motion
/// as at rest (DF-5).
#[path = "p7b5_tests.rs"]
mod b5;

/// P-6: how far behind the pointer the plan and the 3D view are.
#[path = "p6_tests.rs"]
mod p6;
