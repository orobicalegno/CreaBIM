//! Help › Performance diagnostics: a small panel over the views with what
//! the last seconds of work cost, a 30 s recording saved as a report to
//! send, and test projects to measure with (docs/prestazioni/collaudo.md).
//! The numbers come from [`crate::diag`]; nothing here changes how a
//! command, a snap or a drawing works.

use super::*;

/// What a test project starts from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Base {
    /// The starter house (walls, layered walls, doors, windows, slabs,
    /// roof, stairs, drawings).
    Starter,
    /// The small sample house.
    Small,
    /// An empty project: two levels, as File › New project.
    Empty,
}

/// The test projects: (label, extra lines in the first plan, what they
/// start from).
pub(super) const TEST_PROJECTS: &[(&str, usize, Base)] = &[
    ("Starter house", 0, Base::Starter),
    ("Starter house + 1,000 lines", 1000, Base::Starter),
    ("Starter house + 10,000 lines", 10000, Base::Starter),
    ("Small house + 10,000 lines", 10000, Base::Small),
    ("Empty + 160 lines", 160, Base::Empty),
    ("Empty + 640 lines", 640, Base::Empty),
];

/// The test selections of BIM elements, on the level of the plan in front.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum BimSet {
    /// Its walls.
    Walls,
    /// Its walls with their doors, windows and openings.
    WallsOpenings,
    /// Everything built on it: walls with their openings, slabs, columns,
    /// beams, roofs, stairs, railings, ceilings with an outline of their
    /// own, footings, objects.
    Mixed,
}

pub(super) const BIM_SETS: &[(&str, BimSet)] = &[
    ("walls", BimSet::Walls),
    ("walls + doors + windows", BimSet::WallsOpenings),
    ("mixed", BimSet::Mixed),
];

/// The name the test lines carry, to select them.
pub(super) const TEST_LINE: &str = "Diagnostics test line";

/// The last report saved this session.
static LAST_REPORT: std::sync::Mutex<Option<std::path::PathBuf>> = std::sync::Mutex::new(None);

/// Where reports go: a "diagnostics" folder beside Volumen's settings (a
/// temporary folder in tests).
pub(super) fn reports_dir() -> Option<std::path::PathBuf> {
    if cfg!(test) {
        return Some(std::env::temp_dir().join("volumen-diagnostics-test"));
    }
    crate::files::settings_dir().map(|d| d.join("diagnostics"))
}

/// The plan of the level nearest the ground (elevation 0: the ground
/// floor, not the foundations below it), the first one made.
pub(super) fn first_plan(model: &creabim_core::Model) -> Option<ElementId> {
    model
        .iter()
        .filter_map(|e| match &e.kind {
            ElementKind::View(v) => match v.kind {
                ViewKind::Plan { level, .. } => {
                    let z = model.level(level).map_or(0.0, |l| l.elevation);
                    Some((z.abs(), e.id))
                }
                _ => None,
            },
            _ => None,
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|p| p.1)
}

/// Something the panel asked for, done once the panel is drawn.
type PanelAction = Box<dyn FnOnce(&mut CreaBimApp, &egui::Context)>;

/// Seconds of work the panel sums up.
const PANEL_SECONDS: f64 = 5.0;

impl CreaBimApp {
    /// Help › Performance diagnostics: on or off. Off drops what was kept.
    pub(super) fn toggle_diagnostics(&mut self) {
        let on = !crate::diag::enabled();
        crate::diag::set_enabled(on);
        if on {
            crate::diag::find_machine();
        }
        self.status = if on {
            "Performance diagnostics on: the panel shows what the last seconds of work cost. Help › Performance diagnostics again turns it off.".into()
        } else {
            "Performance diagnostics off.".into()
        };
    }

    /// Open test project `i` of [`TEST_PROJECTS`], as a new project.
    pub(super) fn open_test_project(&mut self, i: usize) {
        let Some(&(label, lines, base)) = TEST_PROJECTS.get(i) else {
            return;
        };
        let model = match base {
            Base::Small => creabim_core::sample::sample_house(),
            Base::Starter => creabim_core::starter::starter_house(),
            Base::Empty => {
                // as File › New project: two levels, in metres
                let mut d = Document::new();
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
                let _ = d.commit(tx);
                d.model().clone()
            }
        };
        self.load_model(model);
        self.path.clear();
        let plan = first_plan(self.doc.model());
        if let (Some(v), true) = (plan, lines > 0) {
            let mut tx = Transaction::new("Diagnostics: test lines");
            for k in 0..lines {
                let x = (k % 100) as f64 * 0.15;
                let y = (k / 100) as f64 * 0.15 - 3.0;
                tx = tx.insert(Element::new(
                    TEST_LINE,
                    ElementKind::Detail(creabim_core::DetailItem::new(
                        v,
                        creabim_core::DetailKind::draft(creabim_core::DraftShape::Line),
                        vec![DVec2::new(x, y), DVec2::new(x + 0.1, y + 0.05)],
                    )),
                ));
            }
            let r = self.doc.commit(tx);
            self.report(r, format!("Test project: {label}."));
        } else {
            self.status = format!("Test project: {label}.");
        }
        self.active_view = plan.or(self.active_view);
        self.frame_all();
    }

    /// Select the first `n` test lines; how many there were.
    pub(super) fn select_test_lines(&mut self, n: usize) -> usize {
        let ids: Vec<ElementId> = self
            .doc
            .model()
            .iter()
            .filter(|e| e.name == TEST_LINE)
            .take(n)
            .map(|e| e.id)
            .collect();
        self.selection.clear();
        self.selection.extend(ids.iter().copied(), false);
        self.face = None;
        self.status = format!(
            "{} test lines selected. Move them with Move (M) or by dragging.",
            self.selection.len()
        );
        ids.len()
    }

    /// Select test set `set` on the level of the plan in front (the
    /// lowest level's plan otherwise); how many were selected.
    pub(super) fn select_test_bim(&mut self, set: BimSet) -> usize {
        let model = self.doc.model();
        let level_of = |v: ElementId| match model.get(v).map(|e| &e.kind) {
            Some(ElementKind::View(View {
                kind: ViewKind::Plan { level, .. },
                ..
            })) => Some(*level),
            _ => None,
        };
        let Some(level) = self
            .active_view
            .and_then(level_of)
            .or_else(|| first_plan(model).and_then(level_of))
        else {
            return 0;
        };
        let built = |k: &ElementKind| match set {
            BimSet::Walls | BimSet::WallsOpenings => matches!(k, ElementKind::Wall(_)),
            BimSet::Mixed => matches!(
                k,
                ElementKind::Wall(_)
                    | ElementKind::Slab(_)
                    | ElementKind::Column(_)
                    | ElementKind::Beam(_)
                    | ElementKind::Roof(_)
                    | ElementKind::Stair(_)
                    | ElementKind::Railing(_)
                    | ElementKind::Ceiling(_)
                    | ElementKind::Footing(_)
                    | ElementKind::Object(_)
            ),
        };
        // a ceiling with no outline of its own follows its room: it is not
        // moved by itself
        let own_shape = |k: &ElementKind| !matches!(k, ElementKind::Ceiling(c) if c.boundary.is_empty() && c.room.is_some());
        let mut ids: Vec<ElementId> = model
            .iter()
            .filter(|e| built(&e.kind) && own_shape(&e.kind) && e.references().contains(&level))
            .map(|e| e.id)
            .collect();
        if set != BimSet::Walls {
            let hosts: Vec<ElementId> = ids.clone();
            ids.extend(
                model
                    .iter()
                    .filter(
                        |e| matches!(&e.kind, ElementKind::Opening(o) if hosts.contains(&o.host)),
                    )
                    .map(|e| e.id),
            );
        }
        self.selection.clear();
        self.selection.extend(ids.iter().copied(), false);
        self.face = None;
        self.status = format!(
            "{} elements selected for the test. Move them with Move (M).",
            self.selection.len()
        );
        ids.len()
    }

    /// What is at work now, in a word, for the panel and the report.
    pub(super) fn diag_command(&self) -> String {
        if let Some(m) = &self.plan.modal {
            return format!("{:?}", m.mode);
        }
        if let Some((m, _)) = &self.plan.armed {
            return format!("{m:?}");
        }
        if self.plan.grip.is_some() || self.handle_drag.is_some() {
            return "Drag".into();
        }
        if let Some(r) = &self.cmd.running {
            return r.name.to_string();
        }
        format!("{:?}", self.plan.tool)
    }

    /// Is a tool at work (something follows or waits for the pointer)?
    pub(super) fn diag_working(&self) -> bool {
        self.plan.modal.is_some()
            || self.plan.grip.is_some()
            || self.handle_drag.is_some()
            || self.plan.has_input()
            || self.pending_3d.is_some()
    }

    /// What the app is doing now, for the frame's record.
    pub(super) fn diag_doing(&self) -> crate::diag::Doing {
        // a move armed from a button only waits for a view to start in: it
        // is waiting, not following (it was counted as following in
        // format 2)
        let following = self.plan.modal.as_ref().is_some_and(|m| m.freezes_snaps())
            || self.plan.grip.is_some()
            || self.handle_drag.is_some()
            || self.plan.follows_input();
        crate::diag::Doing {
            command: self.diag_command(),
            active: following
                || self.plan.armed.is_some()
                || self.plan.modal.is_some()
                || self.cmd.running.is_some()
                || self.plan.tool != Tool::Select
                || self.pending_3d.is_some(),
            following,
            osnap: self.plan.snap.on,
            selected: self.selection.len(),
            progress: self.diag_progress(),
        }
    }

    /// A fingerprint of how far the command has got (format 6, DF-1): the
    /// steps done, the edit's stage and points, the points a tool holds,
    /// the selection. A click taken changes it; one lost leaves it.
    fn diag_progress(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        let p = &self.plan;
        let bits = |v: glam::DVec2| v.to_array().map(f64::to_bits);
        self.doc.undo_steps().len().hash(&mut h);
        p.modal.as_ref().map(|m| m.diag_key()).hash(&mut h);
        p.pending.map(bits).hash(&mut h);
        p.last_point
            .map(|(id, v)| (format!("{id:?}"), bits(v)))
            .hash(&mut h);
        p.sketch.is_some().hash(&mut h);
        p.outline.is_some().hash(&mut h);
        p.cmd_pick.as_ref().map(|(_, v)| v.len()).hash(&mut h);
        p.grip.is_some().hash(&mut h);
        self.handle_drag.is_some().hash(&mut h);
        self.selection.len().hash(&mut h);
        h.finish()
    }

    /// The report's context: no names, no paths.
    pub(super) fn diag_context(&self, ctx: &egui::Context) -> crate::diag::Context {
        let s = &self.shell.settings;
        let (window, monitor) = ctx.input(|i| {
            let v = i.viewport();
            let ppp = v.native_pixels_per_point.unwrap_or(1.0);
            let w = i.content_rect();
            (
                format!(
                    "{:.0} x {:.0} pixel, scala {ppp}",
                    w.width() * ppp,
                    w.height() * ppp
                ),
                v.monitor_size
                    .map(|m| format!("{:.0} x {:.0} pixel", m.x * ppp, m.y * ppp)),
            )
        });
        crate::diag::Context {
            gpu: crate::app::reportui::gpu(),
            os: crate::app::reportui::os_version(),
            window: match monitor {
                Some(m) => format!("{window}; schermo {m}"),
                None => window,
            },
            settings: vec![
                ("Stile 3D".into(), format!("{:?}", s.render_3d)),
                ("Ombre 3D".into(), s.shadows_3d.to_string()),
                ("Occlusione 3D".into(), s.occlusion_3d.to_string()),
                ("Una sola vista".into(), s.single_view.to_string()),
                ("Mirino".into(), s.crosshair.to_string()),
                ("Linee degli assi".into(), s.axis_lines.to_string()),
                ("Snap attivi".into(), self.plan.snap.on.to_string()),
                (
                    "Anteprima classica".into(),
                    crate::modal::classic_preview().to_string(),
                ),
                (
                    "Pianta intera durante i comandi".into(),
                    crate::app::whole_plans().to_string(),
                ),
                (
                    "Ricostruzione locale BIM (B-3)".into(),
                    creabim_geom::recompose::local().to_string(),
                ),
                (
                    "Trasformazione 3D locale (B-4)".into(),
                    creabim_geom::scene_compose::local().to_string(),
                ),
                (
                    "Pianta su scheda grafica (B-5)".into(),
                    format!(
                        "{} (disponibile: {})",
                        crate::plangpu::SWITCH.load(std::sync::atomic::Ordering::Relaxed),
                        crate::plangpu::AVAILABLE.load(std::sync::atomic::Ordering::Relaxed)
                    ),
                ),
                (
                    "Anteprima allineata al cursore (P-6)".into(),
                    crate::planview::SAME_FRAME
                        .load(std::sync::atomic::Ordering::Relaxed)
                        .to_string(),
                ),
                ("Tema".into(), s.theme.clone()),
            ],
            elements: crate::diag::kinds(self.doc.model()),
            selected: self.selection.len(),
            command: self.diag_command(),
        }
    }

    /// Save a recording as a report, where the user says.
    /// Save a recording as a report, at once, in the diagnostics folder
    /// (no dialog to answer): the panel then names the file and opens its
    /// folder.
    fn save_diag_report(&mut self, ctx: &egui::Context, frames: &[crate::diag::Frame]) {
        let text = crate::diag::report(&self.diag_context(ctx), frames);
        let saved = reports_dir()
            .ok_or_else(|| "no folder for it on this computer".to_string())
            .and_then(|dir| {
                std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                let path = dir.join(crate::diag::report_name());
                std::fs::write(&path, text).map_err(|e| e.to_string())?;
                Ok(path)
            });
        self.status = match &saved {
            Ok(p) => format!(
                "Diagnostics report saved: {}. Diagnostics panel › Open the folder shows it.",
                p.display()
            ),
            Err(e) => format!("Couldn't save the diagnostics report: {e}"),
        };
        crate::actlog::line(format!(
            "diagnostics report: {}",
            saved
                .as_ref()
                .map_or("not saved".into(), |p| p.display().to_string())
        ));
        *LAST_REPORT.lock().unwrap_or_else(|e| e.into_inner()) = saved.ok();
    }

    /// The diagnostics panel, while diagnostics are on.
    pub(super) fn diagnostics_window(&mut self, ctx: &egui::Context) {
        if !crate::diag::enabled() {
            return;
        }
        if let Some(frames) = crate::diag::take_recording(false) {
            self.save_diag_report(ctx, &frames);
        }
        let s = crate::diag::summarize(&crate::diag::recent(PANEL_SECONDS));
        let mut open = true;
        let mut action: Option<PanelAction> = None;
        let ms = |v: Option<crate::diag::Spread>| match v {
            Some(v) => format!("{:.1} / {:.1} / {:.1} / {:.1}", v.p50, v.p95, v.p99, v.max),
            None => "-".into(),
        };
        egui::Window::new("Performance diagnostics")
            .id(egui::Id::new("diagnostics"))
            .open(&mut open)
            .default_pos(ctx.content_rect().right_top() + egui::vec2(-390.0, 40.0))
            .default_width(360.0)
            .resizable(false)
            .collapsible(true)
            .show(ctx, |ui| {
                let state = if s.interactive == 0 {
                    "Idle: no frames needed (normal)"
                } else {
                    "Working"
                };
                ui.label(format!(
                    "{state}. Last {PANEL_SECONDS:.0} s: {} frames, {} while working.",
                    s.frames, s.interactive
                ));
                let now = self.diag_doing();
                ui.label(format!(
                    "Command: {} · selected: {} · OSNAP {}",
                    now.command,
                    now.selected,
                    if now.osnap { "on" } else { "off" }
                ));
                ui.horizontal(|ui| match crate::diag::recording_left() {
                    Some(left) => {
                        ui.label(format!("Recording… {left:.0} s left"));
                        if ui.button("Stop and save").clicked() {
                            action = Some(Box::new(|app: &mut Self, ctx: &egui::Context| {
                                if let Some(f) = crate::diag::take_recording(true) {
                                    app.save_diag_report(ctx, &f);
                                }
                            }));
                        }
                    }
                    None => {
                        if ui
                            .button("Record 30 s")
                            .on_hover_text("Work as usual for 30 seconds; then save the report and send it.")
                            .clicked()
                        {
                            crate::diag::start_recording();
                        }
                    }
                });
                let last = LAST_REPORT.lock().unwrap_or_else(|e| e.into_inner()).clone();
                if let Some(p) = last {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!(
                            "Saved: {}",
                            p.file_name().map_or(String::new(), |n| n.to_string_lossy().into())
                        ));
                        if ui.small_button("Open the folder").clicked() {
                            if let Some(dir) = p.parent() {
                                let _ = crate::files::open_folder(dir);
                            }
                        }
                    });
                }
                // P-7 B-1, decision D5: the preview of before, to compare
                // (not kept: the program starts with the new one)
                let mut classic = crate::modal::classic_preview();
                if ui
                    .checkbox(&mut classic, "Anteprima classica (com'era prima di B-1)")
                    .on_hover_text(
                        "Durante Sposta e gli altri comandi, l'anteprima scritta nel progetto \
                         come passo provvisorio, com'era prima. Per confronto; vale fino alla \
                         chiusura del programma.",
                    )
                    .changed()
                {
                    crate::modal::set_classic_preview(classic);
                }
                // P-7 B-2: the plans drawn whole at every frame, as before
                let mut whole = crate::app::whole_plans();
                if ui
                    .checkbox(&mut whole, "Pianta intera durante i comandi (com'era prima di B-2)")
                    .on_hover_text(
                        "Durante Sposta e gli altri comandi, la pianta ridisegnata tutta a ogni \
                         movimento, com'era prima. Per confronto; vale fino alla chiusura del \
                         programma.",
                    )
                    .changed()
                {
                    crate::app::set_whole_plans(whole);
                }
                // P-7 B-3: BIM elements drawn again with what is near them
                let mut local = creabim_geom::recompose::local();
                if ui
                    .checkbox(&mut local, "Ricostruzione locale BIM (B-3)")
                    .on_hover_text(
                        "Durante Sposta e gli altri comandi, muri, aperture, stanze, quote e gli \
                         altri elementi BIM ridisegnati con ciò che sta loro vicino, invece della \
                         pianta intera. Spento: com'era prima di B-3. Per confronto; vale fino \
                         alla chiusura del programma.",
                    )
                    .changed()
                {
                    creabim_geom::recompose::set_local(local);
                }
                // P-7 B-4: the 3D view sends only the pieces of what changes
                let mut local3 = creabim_geom::scene_compose::local();
                if ui
                    .checkbox(&mut local3, "Trasformazione 3D locale (B-4)")
                    .on_hover_text(
                        "Durante Sposta e gli altri comandi, la vista 3D rifà e invia alla \
                         scheda grafica solo gli elementi toccati dalla modifica e quelli \
                         vicini, tenendo il resto com'era. Spento: com'era prima di B-4, la \
                         scena intera a ogni movimento. Per confronto; vale fino alla chiusura \
                         del programma.",
                    )
                    .changed()
                {
                    creabim_geom::scene_compose::set_local(local3);
                }
                // P-7 B-5: the plan's linework and fills drawn by the card
                let mut card = crate::plangpu::SWITCH.load(std::sync::atomic::Ordering::Relaxed);
                if ui
                    .checkbox(&mut card, "Pianta su scheda grafica (B-5)")
                    .on_hover_text(
                        "Linee e campiture delle piante preparate una volta e disegnate dalla \
                         scheda grafica a ogni zoom e pan con la stessa qualità che da ferme; \
                         durante i comandi si rifà solo ciò che cambia. Spento: com'era prima \
                         di B-5 (disegno riusato e stirato durante zoom e pan). Per confronto; \
                         vale fino alla chiusura del programma.",
                    )
                    .changed()
                {
                    crate::plangpu::SWITCH.store(card, std::sync::atomic::Ordering::Relaxed);
                }
                // P-6: the plan shows the preview of the frame the pointer
                // moved in, and the 3D pieces start in that frame
                let mut same = crate::planview::SAME_FRAME.load(std::sync::atomic::Ordering::Relaxed);
                if ui
                    .checkbox(&mut same, "Anteprima allineata al cursore (P-6)")
                    .on_hover_text(
                        "Durante i comandi e le maniglie, la pianta mostra l'anteprima della \
                         posizione del cursore letta nello stesso fotogramma, e la vista 3D \
                         comincia a rifare i pezzi in quel fotogramma. Spento: com'era prima \
                         di P-6 (la pianta un fotogramma indietro). Per confronto; vale fino \
                         alla chiusura del programma.",
                    )
                    .changed()
                {
                    crate::planview::SAME_FRAME.store(same, std::sync::atomic::Ordering::Relaxed);
                }
                ui.label("Test project (opens as a new project):");
                ui.horizontal_wrapped(|ui| {
                    for (i, (label, _, _)) in TEST_PROJECTS.iter().enumerate() {
                        if ui.small_button(*label).clicked() {
                            action = Some(Box::new(move |app: &mut Self, _: &egui::Context| {
                                app.open_test_project(i)
                            }));
                        }
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Select test lines:");
                    for n in [1usize, 10, 100, 160, 640, 1000, 10000] {
                        if ui.small_button(format!("{n}")).clicked() {
                            action = Some(Box::new(move |app: &mut Self, _: &egui::Context| {
                                app.select_test_lines(n);
                            }));
                        }
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Select BIM:");
                    for &(label, set) in BIM_SETS {
                        if ui.small_button(label).clicked() {
                            action = Some(Box::new(move |app: &mut Self, _: &egui::Context| {
                                app.select_test_bim(set);
                            }));
                        }
                    }
                });
                ui.separator();
                let drag = s
                    .phases
                    .iter()
                    .find(|p| p.phase == crate::diag::Phase::Dragging);
                egui::Grid::new("diag-grid").num_columns(2).show(ui, |ui| {
                    ui.label("Drag: FPS (frames / time)")
                        .on_hover_text("While something follows the pointer (Move after its base point, a grip, a wall being drawn): frames over the time they took.");
                    ui.label(
                        drag.and_then(|d| d.fps)
                            .map_or("-".into(), |f| format!("{f:.1}")),
                    );
                    ui.end_row();
                    ui.label("Drag: internal latency, mouse moving")
                        .on_hover_text("From the frame's start, when its input is read, to its rendering handed to the graphics card. Not the time to the light on the monitor.");
                    ui.label(ms(drag.and_then(|d| d.cpu_moving)));
                    ui.end_row();
                    ui.label("All work: ms between frames");
                    ui.label(ms(s.interval));
                    ui.end_row();
                    ui.label("All work: internal latency");
                    ui.label(ms(s.cpu));
                    ui.end_row();
                    ui.label("ms waiting for the screen (estimate)")
                        .on_hover_text("Time between frames less CPU time: VSync and frames queued.");
                    ui.label(ms(s.wait));
                    ui.end_row();
                    ui.label("GPU time");
                    ui.label("not available");
                    ui.end_row();
                    ui.label("Model updates with nothing moving");
                    ui.label(s.idle_updates.to_string());
                    ui.end_row();
                });
                ui.small("Times: median / p95 / p99 / max. Frames by phase:");
                ui.small(
                    s.phases
                        .iter()
                        .map(|p| format!("{} {}", p.phase.english(), p.frames))
                        .collect::<Vec<_>>()
                        .join(" · "),
                );
                ui.separator();
                // the drag's own sections when there was one, else all work
                let (title, stats) = if drag.is_some() {
                    ("Section, while dragging", &s.drag_sections)
                } else {
                    ("Section, all work", &s.sections)
                };
                egui::Grid::new("diag-sections").num_columns(3).show(ui, |ui| {
                    ui.small(title);
                    ui.small("ms per frame (median / max)");
                    ui.small("times");
                    ui.end_row();
                    for (name, _what, frames, sp, times) in stats {
                        if *frames == 0 {
                            continue;
                        }
                        ui.small(*name);
                        ui.small(match sp {
                            Some(v) if !crate::diag::is_count(name) => {
                                format!("{:.2} / {:.2}", v.p50, v.max)
                            }
                            _ => "-".into(),
                        });
                        ui.small(times.to_string());
                        ui.end_row();
                    }
                });
                ui.separator();
            });
        if let Some(a) = action {
            a(self, ctx);
        }
        if !open {
            crate::diag::set_enabled(false);
            self.status = "Performance diagnostics off.".into();
        }
        // the panel follows the work: it is drawn again while frames come
        // anyway; when idle it waits like the rest of the app
        if crate::diag::recording_left().is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }
    }
}

/// The frame's primary button presses and releases, whether egui counted
/// a click, and where the pointer is, for the diagnostics (format 6, DF-1).
pub(crate) fn frame_clicks(ctx: &egui::Context) {
    let (buttons, clicked, pointer) = ctx.input(|i| {
        let buttons = i
            .events
            .iter()
            .filter_map(|e| match e {
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    ..
                } => Some(crate::diag::Button {
                    pressed: *pressed,
                    at: [pos.x, pos.y],
                }),
                _ => None,
            })
            .collect();
        (
            buttons,
            i.pointer.primary_clicked(),
            i.pointer.latest_pos().map(|p| [p.x, p.y]),
        )
    });
    crate::diag::frame_input(buttons, clicked, pointer);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_test_project_has_its_lines_in_the_ground_floor_plan_and_they_select() {
        let mut app = crate::app::test_app();
        app.open_test_project(1);
        let lines: Vec<_> = app
            .doc
            .model()
            .iter()
            .filter(|e| e.name == TEST_LINE)
            .collect();
        assert_eq!(lines.len(), 1000);
        let plan = app
            .doc
            .model()
            .iter()
            .find(|e| e.name == "Ground Floor plan")
            .unwrap()
            .id;
        assert!(lines
            .iter()
            .all(|e| matches!(&e.kind, ElementKind::Detail(d) if d.view == plan)));
        assert!(app.path.is_empty(), "a new project, not saved over a file");
        for n in [1usize, 10, 100, 1000] {
            assert_eq!(app.select_test_lines(n), n);
            assert_eq!(app.selection.len(), n, "{n} selected");
        }
        assert_eq!(
            app.select_test_lines(10000),
            1000,
            "only as many as there are"
        );
    }

    #[test]
    fn the_empty_test_projects_hold_only_their_lines_and_select_them() {
        for (i, n) in [(4usize, 160usize), (5, 640)] {
            let mut app = crate::app::test_app();
            app.open_test_project(i);
            let model = app.doc.model();
            let lines = model.iter().filter(|e| e.name == TEST_LINE).count();
            assert_eq!(lines, n);
            assert!(
                !model
                    .iter()
                    .any(|e| matches!(e.kind, ElementKind::Wall(_) | ElementKind::Slab(_))),
                "an empty project, as the user's"
            );
            let plan = app.active_view.expect("its plan in front");
            assert!(model
                .iter()
                .filter(|e| e.name == TEST_LINE)
                .all(|e| matches!(&e.kind, ElementKind::Detail(d) if d.view == plan)));
            assert_eq!(app.select_test_lines(n), n);
            assert_eq!(app.selection.len(), n);
        }
    }

    #[test]
    fn the_bim_test_sets_select_what_they_say_on_the_plan_in_front() {
        let mut app = crate::app::test_app();
        app.open_test_project(0);
        let walls = app.select_test_bim(BimSet::Walls);
        assert!(walls > 0);
        let model = app.doc.model();
        let level = |id: ElementId| {
            model.get(id).and_then(|e| match &e.kind {
                ElementKind::Wall(w) => Some(w.level),
                _ => None,
            })
        };
        let first = level(app.selection.all()[0]).unwrap();
        assert!(app
            .selection
            .all()
            .iter()
            .all(|id| level(*id) == Some(first)));
        let with_openings = app.select_test_bim(BimSet::WallsOpenings);
        let model = app.doc.model();
        let openings = app
            .selection
            .all()
            .iter()
            .filter(|id| {
                matches!(
                    model.get(**id).map(|e| &e.kind),
                    Some(ElementKind::Opening(_))
                )
            })
            .count();
        assert!(openings > 0, "the ground floor's doors and windows");
        assert_eq!(with_openings, walls + openings);
        let mixed = app.select_test_bim(BimSet::Mixed);
        let model = app.doc.model();
        let kinds: std::collections::BTreeSet<&str> = app
            .selection
            .all()
            .iter()
            .filter_map(|id| model.get(*id))
            .map(|e| crate::app::kind_word(&e.kind))
            .collect();
        assert!(
            mixed > with_openings,
            "more than walls and openings: {kinds:?}"
        );
        assert!(
            kinds.contains("wall") && kinds.contains("slab"),
            "{kinds:?}"
        );
    }

    #[test]
    fn the_panel_draws_while_on_and_not_while_off() {
        let _one = crate::diag::ONE.lock().unwrap_or_else(|e| e.into_inner());
        let mut app = crate::app::test_app();
        let ctx = egui::Context::default();
        let draw = |app: &mut CreaBimApp, events: Vec<egui::Event>| {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1600.0, 1000.0),
                )),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| app.diagnostics_window(ui.ctx()));
            out.textures_delta.clear();
            out.shapes.len()
        };
        crate::diag::set_enabled(false);
        assert_eq!(draw(&mut app, vec![]), 0, "off: no panel");
        crate::diag::set_enabled(true);
        for _ in 0..5 {
            crate::diag::frame_begin(1, true, false, Some(0.01));
            crate::diag::section("snap exclusion", 1.0);
            crate::diag::frame_end(true, false, Default::default());
        }
        assert!(draw(&mut app, vec![]) > 0, "on: the panel shows");
        assert!(crate::diag::enabled());
        crate::diag::set_enabled(false);
    }

    #[test]
    fn the_help_menu_turns_diagnostics_on_and_off() {
        let _one = crate::diag::ONE.lock().unwrap_or_else(|e| e.into_inner());
        let mut app = crate::app::test_app();
        let ctx = egui::Context::default();
        assert!(app.help_menu().iter().any(
            |i| matches!(i, crate::ui_model::Item::Action { id, .. } if id == "app.diagnostics")
        ));
        let was = crate::diag::enabled();
        app.run_action(&ctx, "app.diagnostics");
        assert_ne!(crate::diag::enabled(), was);
        app.run_action(&ctx, "app.diagnostics");
        assert_eq!(crate::diag::enabled(), was);
    }

    #[test]
    fn a_recording_is_saved_at_once_without_a_dialog() {
        let _one = crate::diag::ONE.lock().unwrap_or_else(|e| e.into_inner());
        let mut app = crate::app::test_app();
        app.open_test_project(1);
        let ctx = egui::Context::default();
        crate::diag::set_enabled(true);
        let mut frames = Vec::new();
        for _ in 0..3 {
            crate::diag::frame_begin(1, true, false, Some(0.01));
            crate::diag::frame_end(true, false, Default::default());
            frames = crate::diag::recent(60.0);
        }
        crate::diag::set_enabled(false);
        app.save_diag_report(&ctx, &frames);
        let path = LAST_REPORT.lock().unwrap().clone().expect("saved");
        assert!(path.starts_with(reports_dir().unwrap()));
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        assert!(
            name.starts_with("Volumen-diagnostica-20") && name.ends_with(".txt"),
            "{name}"
        );
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("1000"), "the project's size is in it");
        assert!(!text.contains(TEST_LINE), "no element names");
        assert!(app.status.contains("saved"), "{}", app.status);
        let _ = std::fs::remove_file(path);
    }
}
