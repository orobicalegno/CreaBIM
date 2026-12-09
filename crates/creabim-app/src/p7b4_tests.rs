//! P-7 fase B-4 (docs/prestazioni/p7-piano.md, B-4): while a command or a
//! grip changes some elements, the 3D view keeps the buffers of the
//! project as confirmed on the card and sends only the pieces of what the
//! change reaches (see `creabim_geom::scene_compose` and
//! `crate::geom3d`), drawn in their place among the others.
//!
//! The card cannot be read here (no GPU in the tests): what it is sent
//! is kept as it would keep it (`Gpu`), and what it draws, stream by
//! stream and in order, is compared with what the 3D view drew before
//! B-4 for the model shown, built from nothing: the scene built whole,
//! and the old per-item loop (`old_whole`, a copy of the code B-4
//! replaced) turning it into vertices, triangles and lines. Vertex for
//! vertex, bit for bit.

use super::b2::checking;
use super::equivalenza::{scene, up_to_last, Scene};
use super::riferimenti::{clicks_to_finish, stage_click, POINTS};
use super::*;
use crate::commands::Command;
use crate::geom3d::{flatten, Seg};
use crate::render3d::{PatchUpload, RenderMode, Vertex};
use creabim_geom::scene::SceneItem;
use glam::{DVec3, Vec3};

fn bytes(v: &[Vertex]) -> &[u8] {
    bytemuck::cast_slice(v)
}

/// What the 3D view drew before B-4 from `scene`: the vertices, the
/// opaque and see-through triangles, the items' edges and what is drawn
/// over everything. A copy of the loop of the old `rebuild_geometry`
/// (before commit "Vista 3D: solo i pezzi di ciò che cambia"), kept as
/// the reference.
struct Old {
    vertices: Vec<Vertex>,
    opaque: Vec<u32>,
    glass: Vec<u32>,
    edges: Vec<Vertex>,
    on_top: Vec<Vertex>,
}

fn old_whole(app: &CreaBimApp, model: &creabim_core::Model, scene: &[SceneItem]) -> Old {
    use crate::app::{is_framing, SELECTION_TINT, XRAY_EDGE, XRAY_OPACITY};
    use crate::geom3d::line_vertex;
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let mut see_through = Vec::new();
    let highlight = {
        let a = crate::planview::accent_selected();
        [
            a.r() as f32 / 255.0,
            a.g() as f32 / 255.0,
            a.b() as f32 / 255.0,
        ]
    };
    let tint = |c: [f32; 3]| {
        [0, 1, 2].map(|k| c[k] * (1.0 - SELECTION_TINT) + highlight[k] * SELECTION_TINT)
    };
    let mut ghost_lines: Vec<(DVec3, DVec3, [f32; 3])> = Vec::new();
    let mut on_top: Vec<(DVec3, DVec3, [f32; 3])> = Vec::new();
    let xray = app.shell.settings.xray;
    let mode = app.shell.settings.render_3d;
    let edge_colour = if mode == RenderMode::Wireframe && app.dark_3d {
        [0.72, 0.74, 0.78]
    } else if mode == RenderMode::WhiteModel {
        [0.62, 0.62, 0.63]
    } else if mode == RenderMode::Maquette {
        [0.80, 0.80, 0.80]
    } else {
        [0.10, 0.10, 0.11]
    };
    let spot = &app.plan.spotlight;
    let ghost = app.plan.spotlight_ghost && !spot.is_empty();
    let joints = (mode.is_model() && !app.shell.settings.joints_3d)
        .then(|| creabim_geom::flush::FlushIndex::new(scene));
    let maquette = mode == RenderMode::Maquette;
    for (index, item) in scene.iter().enumerate() {
        let selected = spot.contains(&item.id);
        let xrayed = !selected
            && (ghost || xray && !model.get(item.id).is_some_and(|e| is_framing(&e.kind)));
        if item.ghost {
            let c = if selected {
                highlight
            } else {
                [0.35, 0.45, 0.75]
            };
            let out = if selected {
                &mut on_top
            } else {
                &mut ghost_lines
            };
            for &(a, b) in crate::snaps::feature_edges_cached(&item.mesh).iter() {
                out.push((a, b, c));
            }
            continue;
        }
        let wire = mode == RenderMode::Wireframe;
        if (mode.edges() || selected) && (!xrayed || wire) {
            let c = if selected { highlight } else { edge_colour };
            for &(a, b) in crate::snaps::feature_edges_cached(&item.mesh).iter() {
                if !selected && joints.as_ref().is_some_and(|j| j.is_joint(index, a, b)) {
                    continue;
                }
                ghost_lines.push((a, b, c));
            }
        }
        let wood = maquette && creabim_geom::scene::is_wood(model, item);
        if mode == RenderMode::Wireframe {
            continue;
        }
        let base = vertices.len() as u32;
        let plain = match mode {
            RenderMode::HiddenLine => [0.97, 0.97, 0.96],
            RenderMode::WhiteModel if item.surface[2] < 0.999 => [0.42, 0.47, 0.52],
            RenderMode::WhiteModel => [0.93, 0.93, 0.92],
            RenderMode::Maquette if item.surface[2] < 0.999 => [0.58, 0.64, 0.68],
            RenderMode::Maquette if wood => item.color,
            RenderMode::Maquette => [0.98, 0.98, 0.975],
            _ => item.color,
        };
        let colors = vec![if selected { tint(plain) } else { plain }; item.mesh.positions.len()];
        let surface = if xrayed {
            [
                item.surface[0],
                item.surface[1],
                XRAY_OPACITY.min(item.surface[2]),
            ]
        } else {
            item.surface
        };
        let surface = if wood {
            [surface[0], -1.0, surface[2]]
        } else {
            surface
        };
        if xrayed {
            for &(a, b) in crate::snaps::feature_edges_cached(&item.mesh).iter() {
                ghost_lines.push((a, b, XRAY_EDGE));
            }
        }
        for (i, p) in item.mesh.positions.iter().enumerate() {
            vertices.push(Vertex {
                pos: *p,
                normal: item.mesh.normals[i],
                color: colors[i],
                surface,
            });
        }
        let target = if surface[2] < 0.999 {
            &mut see_through
        } else {
            &mut indices
        };
        target.extend(item.mesh.indices.iter().map(|i| i + base));
    }
    let lines = |l: &[(DVec3, DVec3, [f32; 3])]| -> Vec<Vertex> {
        l.iter()
            .flat_map(|(a, b, c)| {
                [
                    line_vertex(a.as_vec3().to_array(), *c),
                    line_vertex(b.as_vec3().to_array(), *c),
                ]
            })
            .collect()
    };
    Old {
        vertices,
        opaque: indices,
        glass: see_through,
        edges: lines(&ghost_lines),
        on_top: lines(&on_top),
    }
}

/// What the card draws, stream by stream, one vertex after the other.
struct Drawn {
    opaque: Vec<Vertex>,
    glass: Vec<Vertex>,
    lines: Vec<Vertex>,
    overlay: Vec<Vertex>,
    bounds: Option<(Vec3, Vec3)>,
}

fn bounds_of(v: &[Vertex]) -> Option<(Vec3, Vec3)> {
    let mut it = v.iter().map(|x| Vec3::from(x.pos));
    let first = it.next()?;
    Some(it.fold((first, first), |(lo, hi), p| (lo.min(p), hi.max(p))))
}

fn resolve(v: &[Vertex], ix: &[u32]) -> Vec<Vertex> {
    ix.iter().map(|i| v[*i as usize]).collect()
}

/// How a frame reached the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Nothing,
    Whole,
    Patch,
    Fondo,
}

/// The card's buffers as `render3d::Viewport` keeps them: the buffers
/// made whole, the patch drawn among them, the lines over everything.
#[derive(Default)]
struct Gpu {
    vertices: Vec<Vertex>,
    opaque: Vec<u32>,
    glass: Vec<u32>,
    lines: Vec<Vertex>,
    overlay: Vec<Vertex>,
    patch: Option<PatchUpload>,
    /// Bytes sent at the last frame.
    sent: usize,
}

impl Gpu {
    fn take(&mut self, up: Upload3d) -> Way {
        match up {
            Upload3d::Nothing => {
                self.sent = 0;
                Way::Nothing
            }
            Upload3d::Whole {
                built,
                lines,
                overlay,
                behind,
            } => {
                assert!(behind.is_empty(), "nothing hidden in its colours here");
                self.sent = bytes(&built.vertices).len()
                    + 4 * (built.opaque.len() + built.glass.len())
                    + bytes(&lines).len()
                    + bytes(&overlay).len();
                self.vertices = built.vertices;
                self.opaque = built.opaque;
                self.glass = built.glass;
                self.lines = lines;
                self.overlay = overlay;
                self.patch = None;
                Way::Whole
            }
            Upload3d::Patch(p) => {
                let b = &p.built;
                self.sent = bytes(&b.vertices).len()
                    + 4 * (b.opaque.len() + b.glass.len())
                    + bytes(&b.lines).len()
                    + bytes(&p.overlay).len();
                self.overlay = p.overlay.clone();
                self.patch = Some(p);
                Way::Patch
            }
            Upload3d::Fondo { overlay } => {
                self.sent = bytes(&overlay).len();
                self.overlay = overlay;
                self.patch = None;
                Way::Fondo
            }
        }
    }

    fn drawn(&self) -> Drawn {
        match &self.patch {
            None => {
                let opaque = resolve(&self.vertices, &self.opaque);
                Drawn {
                    bounds: bounds_of(&opaque),
                    opaque,
                    glass: resolve(&self.vertices, &self.glass),
                    lines: self.lines.clone(),
                    overlay: self.overlay.clone(),
                }
            }
            Some(p) => {
                let b = &p.built;
                let tri = |segs: &[Seg], whole: &[u32], patch: &[u32]| {
                    flatten(
                        segs,
                        (&self.vertices, Some(whole)),
                        (&b.vertices, Some(patch)),
                    )
                };
                Drawn {
                    opaque: tri(&p.opaque, &self.opaque, &b.opaque),
                    glass: tri(&p.glass, &self.glass, &b.glass),
                    lines: flatten(&p.lines, (&self.lines, None), (&b.lines, None)),
                    overlay: self.overlay.clone(),
                    bounds: p.bounds,
                }
            }
        }
    }
}

/// The scene shown of `model`, built from nothing.
fn scene_shown(b: &CreaBimApp, model: &creabim_core::Model) -> Vec<SceneItem> {
    let mut s = creabim_geom::scene::build_scene(model);
    let left_out = b.hidden_in_3d();
    s.retain(|i| !b.hidden.contains(&i.id) && !left_out.contains(&i.id));
    s
}

/// What the 3D view drew before B-4 for `model`.
fn expected(b: &mut Bench, model: &creabim_core::Model) -> (Drawn, Vec<SceneItem>) {
    let scene = scene_shown(&b.app, model);
    let old = old_whole(&b.app, model, &scene);
    let left_out = b.app.hidden_in_3d();
    let mut lines = old.edges.clone();
    lines.extend(b.app.extra_lines_3d());
    let mut overlay = b.app.plan_overlay_3d(&left_out);
    overlay.extend_from_slice(&old.on_top);
    let opaque = resolve(&old.vertices, &old.opaque);
    (
        Drawn {
            bounds: bounds_of(&opaque),
            opaque,
            glass: resolve(&old.vertices, &old.glass),
            lines,
            overlay,
        },
        scene,
    )
}

fn first_difference(a: &[Vertex], b: &[Vertex]) -> String {
    if a.len() != b.len() {
        return format!("{} vertices against {}", a.len(), b.len());
    }
    a.iter()
        .zip(b)
        .position(|(x, y)| bytes(&[*x]) != bytes(&[*y]))
        .map(|k| format!("vertex {k}: {:?}\n  against {:?}", a[k], b[k]))
        .unwrap_or_default()
}

/// E1 for the 3D view: what the card draws after this frame's upload is,
/// stream by stream and bit for bit, what the 3D view drew before B-4 for
/// the model shown; and the scene the 3D snaps look at is its scene.
fn check(b: &mut Bench, gpu: &mut Gpu, what: &str) -> Way {
    let up = b.app.geometry_3d();
    let way = gpu.take(up);
    let model = b.app.doc.model().clone();
    verify(b, gpu, &model, way, what);
    way
}

/// What the card draws is what the 3D view drew before B-4 for `model`,
/// and the scene the 3D snaps look at is its scene.
fn verify(b: &mut Bench, gpu: &Gpu, model: &creabim_core::Model, way: Way, what: &str) {
    let (want, scene) = expected(b, model);
    let got = gpu.drawn();
    for (name, g, w) in [
        ("opaque", &got.opaque, &want.opaque),
        ("see-through", &got.glass, &want.glass),
        ("lines", &got.lines, &want.lines),
        ("over everything", &got.overlay, &want.overlay),
    ] {
        assert!(
            bytes(g) == bytes(w),
            "{what} ({way:?}): the {name} triangles or lines drawn are not those of the model shown: {}",
            first_difference(g, w)
        );
    }
    assert_eq!(
        got.bounds, want.bounds,
        "{what} ({way:?}): the box of the model"
    );
    assert_eq!(b.app.scene.len(), scene.len(), "{what}: the scene shown");
    for (k, (x, y)) in b.app.scene.iter().zip(&scene).enumerate() {
        assert!(
            creabim_geom::scene_compose::same_item(x, y),
            "{what} ({way:?}): item {k} of the scene shown (of {:?}) is not the model's",
            x.id
        );
    }
}

/// The B-4 switch for this test's thread, put back when dropped; the
/// frames made from the fondo even when the change reaches most of the
/// scene (as it does in the small houses), so that it is what is checked.
struct Local;
impl Local {
    fn on(on: bool) -> Self {
        creabim_geom::scene_compose::set_local_here(Some(on));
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

/// `c` on `ids` to its last point, the pointer moved round, every frame
/// checked; then confirmed, undone and redone, or given up with Esc.
/// How each frame reached the card.
fn follows(
    make: &dyn Fn() -> (Bench, Vec<ElementId>),
    set: &dyn Fn(&mut Bench),
    c: Command,
    confirm: bool,
    what: &str,
) -> Vec<Way> {
    let what = format!(
        "{what}, {c:?}, {}",
        if confirm { "confirmed" } else { "Esc" }
    );
    let (mut b, ids) = make();
    set(&mut b);
    let mut gpu = Gpu::default();
    let mut ways = vec![check(&mut b, &mut gpu, &format!("{what}, before"))];
    let stages = clicks_to_finish(c);
    let at = POINTS[stages - 1];
    b.select(&ids);
    let ctx = b.ctx.clone();
    b.app.run_command(&ctx, c, None);
    b.hover(egui::Pos2::new(540.0, 450.0));
    ways.push(check(&mut b, &mut gpu, &format!("{what}, started")));
    for (k, p) in POINTS[..stages - 1].iter().enumerate() {
        stage_click(&mut b, *p);
        ways.push(check(&mut b, &mut gpu, &format!("{what}, point {}", k + 1)));
    }
    for (k, d) in [(0.0, 0.0), (23.0, -17.0), (-41.0, 35.0), (66.0, 12.0)]
        .iter()
        .enumerate()
    {
        b.hover(at + egui::vec2(d.0, d.1));
        ways.push(check(&mut b, &mut gpu, &format!("{what}, frame {k}")));
        // the mouse still: nothing sent again
        b.frame(vec![]);
        let w = check(&mut b, &mut gpu, &format!("{what}, frame {k}, still"));
        assert!(
            w == Way::Nothing || b.app.plan.modal.is_none(),
            "{what}: a still frame sends nothing ({w:?})"
        );
        ways.push(w);
    }
    if confirm {
        b.click(at + egui::vec2(66.0, 12.0));
        assert!(b.app.plan.modal.is_none(), "{what}: confirmed");
        ways.push(check(&mut b, &mut gpu, &format!("{what}, confirmed")));
        for u in [Command::Undo, Command::Redo, Command::Undo] {
            b.app.run_command(&ctx, u, None);
            b.frame(vec![]);
            ways.push(check(&mut b, &mut gpu, &format!("{what}, {u:?}")));
        }
    } else {
        let before = b.app.doc.confirmed().clone();
        for _ in 0..4 {
            if b.app.plan.modal.is_none() {
                break;
            }
            b.frame(vec![key(egui::Key::Escape)]);
            ways.push(check(&mut b, &mut gpu, &format!("{what}, Esc")));
        }
        assert!(b.app.plan.modal.is_none(), "{what}: given up");
        let now: Vec<&Element> = b.app.doc.model().iter().collect();
        let was: Vec<&Element> = before.iter().collect();
        assert!(now == was, "{what}: Esc leaves the project as it was");
    }
    // a command after: the fondo of the project as it is now
    b.hover(egui::Pos2::new(560.0, 470.0));
    ways.push(check(&mut b, &mut gpu, &format!("{what}, after")));
    ways
}

fn patches(ways: &[Way]) -> usize {
    ways.iter().filter(|w| **w == Way::Patch).count()
}

fn plain(_: &mut Bench) {}

/// Why the frames made whole since the last call were.
fn whys() -> Vec<&'static str> {
    crate::app::WHOLE_3D.with(|w| std::mem::take(&mut *w.borrow_mut()))
}

/// The 3D view made before B-4 and the one made by `geom3d::assemble`
/// are the same, in every style, with X-ray, with a type in the
/// spotlight, with and without the joints between like faces.
#[test]
fn assemble_draws_what_the_old_loop_drew() {
    // a test: the reference index's checks stay on for all (see checking)
    checking();
    let models = [
        ("house", creabim_core::starter::starter_house()),
        ("layered house", creabim_core::sample::layered_house()),
    ];
    for (name, model) in models {
        let mut b = Bench::new(model);
        let some: Vec<ElementId> = b.app.doc.model().iter().take(9).map(|e| e.id).collect();
        for mode in RenderMode::ALL {
            for (xray, spot, joints) in [
                (false, false, false),
                (true, false, false),
                (false, true, false),
                (false, true, true),
                (false, false, true),
            ] {
                let what = format!("{name}, {mode:?}, xray {xray}, spot {spot}, joints {joints}");
                b.app.shell.settings.render_3d = mode;
                b.app.shell.settings.xray = xray;
                b.app.shell.settings.joints_3d = joints;
                b.app.plan.spotlight = if spot { some.clone() } else { vec![] };
                b.app.plan.spotlight_ghost = spot;
                let model = b.app.doc.model().clone();
                let scene = scene_shown(&b.app, &model);
                let old = old_whole(&b.app, &model, &scene);
                let look = b.app.look_3d();
                let index = (mode.is_model() && !joints)
                    .then(|| creabim_geom::flush::FlushIndex::new(&scene));
                let new = crate::geom3d::assemble(&look, &scene, index.as_ref());
                assert!(
                    bytes(&new.vertices) == bytes(&old.vertices),
                    "{what}: vertices"
                );
                assert_eq!(new.opaque, old.opaque, "{what}: opaque");
                assert_eq!(new.glass, old.glass, "{what}: see-through");
                assert!(bytes(&new.lines) == bytes(&old.edges), "{what}: edges");
                assert!(
                    bytes(&new.top) == bytes(&old.on_top),
                    "{what}: over everything"
                );
            }
        }
    }
}

/// E1 in 3D: Move, Rotate, Scale, Mirror and Offset on a wall of the
/// starter house, on one of the layered house, on the mixed group of the
/// starter house and on a line: every frame, the confirmation, Undo,
/// Redo and Esc draw what the 3D view drew before B-4; the walls' frames
/// are made from the buffers of the project as confirmed.
#[test]
fn every_frame_draws_the_model_shown() {
    // a test: the reference index's checks stay on for all (see checking)
    checking();
    let _local = Local::on(true);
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
            if super::equivalenza::refused(s, c)
                || matches!(s, Scene::HouseMixed) && c == Command::Offset
            {
                continue;
            }
            for confirm in [true, false] {
                whys();
                let ways = follows(&|| scene(s), &plain, c, confirm, &format!("{s:?}"));
                let what = format!("{s:?}, {c:?}, confirm {confirm}: {ways:?}");
                match s {
                    // the walls' frames made from the fondo
                    // (Mirror and Offset leave a copy: an element added,
                    // made whole)
                    Scene::HouseWall | Scene::LayeredWall
                        if !matches!(c, Command::Mirror | Command::Offset) =>
                    {
                        assert!(patches(&ways) >= 4, "{what}, {:?}", whys())
                    }
                    // a drafted line has no 3D items: the buffers made
                    // whole drawn again as they are, the lines over
                    // everything sent
                    Scene::Line if !matches!(c, Command::Mirror | Command::Offset) => {
                        let fondo = ways.iter().filter(|w| **w == Way::Fondo).count();
                        assert!(fondo >= 4 && patches(&ways) == 0, "{what}, {:?}", whys())
                    }
                    _ => {}
                }
            }
        }
    }
}

/// Every style of the 3D view, X-ray, the joints, a type in the
/// spotlight, the plan shown in 3D and something hidden: a wall moved
/// draws what it drew before B-4, frame after frame.
#[test]
fn every_style_draws_the_model_shown() {
    // a test: the reference index's checks stay on for all (see checking)
    checking();
    let _local = Local::on(true);
    for mode in RenderMode::ALL {
        for variant in 0..4 {
            let set = move |b: &mut Bench| {
                b.app.shell.settings.render_3d = mode;
                match variant {
                    1 => b.app.shell.settings.xray = true,
                    2 => {
                        b.app.shell.settings.joints_3d = true;
                        b.app.plan_in_3d = true;
                    }
                    3 => {
                        let some: Vec<ElementId> = b
                            .app
                            .doc
                            .model()
                            .iter()
                            .skip(3)
                            .take(6)
                            .map(|e| e.id)
                            .collect();
                        b.app.plan.spotlight = some.clone();
                        b.app.plan.spotlight_ghost = true;
                        b.app.hidden.extend(some.iter().skip(4));
                        b.app.hidden_rev += 1;
                    }
                    _ => {}
                }
            };
            let what = format!("{mode:?}, variant {variant}");
            let ways = follows(
                &|| scene(Scene::HouseWall),
                &set,
                Command::Move,
                variant % 2 == 0,
                &what,
            );
            assert!(
                patches(&ways) >= 4,
                "{what}: frames made from the fondo: {ways:?}, {:?}",
                whys()
            );
        }
    }
}

/// A wall dragged by its grip, and copies left with Ctrl during Move:
/// every frame draws the model shown.
#[test]
fn a_grip_drag_and_ctrl_copies() {
    // a test: the reference index's checks stay on for all (see checking)
    checking();
    let _local = Local::on(true);
    let (mut b, ids) = scene(Scene::HouseWall);
    let wall = ids[0];
    let mut gpu = Gpu::default();
    check(&mut b, &mut gpu, "grip, before");
    b.select(&[wall]);
    let mid = match &b.app.doc.model().get(wall).unwrap().kind {
        ElementKind::Wall(x) => x.start + (x.end - x.start) * 0.3,
        _ => unreachable!(),
    };
    let at = b.on_screen(mid);
    b.hover(at);
    check(&mut b, &mut gpu, "grip, on the wall");
    b.button(at, egui::PointerButton::Primary, true);
    let mut ways = vec![];
    for i in 1..8 {
        b.hover(at + egui::vec2(i as f32 * 4.0, i as f32 * 2.0));
        ways.push(check(&mut b, &mut gpu, &format!("grip, frame {i}")));
    }
    assert!(b.app.plan.grip.is_some(), "the wall is being dragged");
    assert!(
        patches(&ways) >= 3,
        "grip: frames made from the fondo: {ways:?}, {:?}",
        whys()
    );
    b.button(
        at + egui::vec2(32.0, 16.0),
        egui::PointerButton::Primary,
        false,
    );
    b.frame(vec![]);
    assert!(b.app.plan.grip.is_none(), "released");
    check(&mut b, &mut gpu, "grip, released");
    let ctx = b.ctx.clone();
    b.app.run_command(&ctx, Command::Undo, None);
    check(&mut b, &mut gpu, "grip, undone");

    // copies with Ctrl
    b.select(&[wall]);
    b.app.run_command(&ctx, Command::Move, None);
    b.hover(egui::Pos2::new(540.0, 450.0));
    check(&mut b, &mut gpu, "Ctrl, started");
    b.click(POINTS[0]);
    check(&mut b, &mut gpu, "Ctrl, base point");
    let ctrl = egui::Modifiers {
        ctrl: true,
        command: true,
        ..Default::default()
    };
    b.frame_with(vec![egui::Event::PointerMoved(POINTS[1])], ctrl);
    check(&mut b, &mut gpu, "Ctrl, following");
    b.frame_with(vec![], ctrl);
    b.click(POINTS[1]);
    check(&mut b, &mut gpu, "Ctrl, a copy left");
    b.hover(POINTS[2] + egui::vec2(-7.0, 5.0));
    check(&mut b, &mut gpu, "Ctrl, following again");
    b.click(POINTS[2]);
    check(&mut b, &mut gpu, "Ctrl, another copy");
    b.frame_with(vec![], egui::Modifiers::NONE);
    check(&mut b, &mut gpu, "Ctrl, let go");
    for _ in 0..4 {
        if b.app.plan.modal.is_none() {
            break;
        }
        b.frame(vec![key(egui::Key::Escape)]);
        check(&mut b, &mut gpu, "Ctrl, Esc");
    }
    b.app.run_command(&ctx, Command::Undo, None);
    check(&mut b, &mut gpu, "Ctrl, undone");
}

/// The starter house and two copies of its ground floor (the BIM bench's
/// project): a wall and a door moved, every frame checked, made from the
/// buffers of the project as confirmed; what is sent each frame is a
/// small part of what is sent made whole.
#[test]
fn the_bim_project_follows() {
    // a test: the reference index's checks stay on for all (see checking)
    checking();
    let _local = Local::on(true);
    // as the program runs: made whole when the change reaches most of
    // the scene
    crate::app::NEVER_MOST_3D.with(|c| c.set(false));
    let make = || {
        let mut b = Bench::new(big_bim(2));
        let wall = b
            .app
            .doc
            .model()
            .iter()
            .find(|e| e.name == "GF South")
            .expect("the south wall")
            .id;
        b.select(&[wall]);
        (b, vec![wall])
    };
    for c in [Command::Move, Command::Rotate] {
        let ways = follows(&make, &plain, c, true, "BIM");
        assert!(
            patches(&ways) >= 4,
            "BIM, {c:?}: frames made from the fondo: {ways:?}, {:?}",
            whys()
        );
    }
}

/// With B-4 off, every frame of a command is made whole, as before.
#[test]
fn off_every_frame_is_made_whole() {
    // a test: the reference index's checks stay on for all (see checking)
    checking();
    let _local = Local::on(false);
    let ways = follows(
        &|| scene(Scene::HouseWall),
        &plain,
        Command::Move,
        true,
        "B-4 off",
    );
    assert_eq!(patches(&ways), 0, "B-4 off: {ways:?}");
    assert!(!ways.contains(&Way::Fondo), "B-4 off: {ways:?}");
}

/// The 3D view while a wall is moved, as the program runs (the scene,
/// or with B-4 the elements the change reaches, built on a worker), B-4
/// off and on: the time each frame takes on the thread that draws the
/// window (CPU), how often the 3D view changes while the pointer moves at
/// 60 frames a second, how long it takes to show the model shown once the
/// pointer stops, and the bytes sent to the card. What the card then does
/// with them (GPU) is not measured here: there is no card.
#[test]
#[ignore = "measure"]
fn misura_b4_fotogrammi_3d() {
    let median = |mut v: Vec<f64>| {
        if v.is_empty() {
            return 0.0;
        }
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        v[v.len() / 2]
    };
    let max = |v: &[f64]| v.iter().copied().fold(0.0, f64::max);
    for n in [0usize, 8, 16, 24] {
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
        for on in [false, true] {
            let _local = Local::on(on);
            crate::app::NEVER_MOST_3D.with(|c| c.set(false));
            let mut b = Bench::new(model.clone());
            b.app.builds.set_context(b.ctx.clone());
            let id = b
                .app
                .doc
                .model()
                .iter()
                .find(|e| e.name == "GF South")
                .expect("in the project")
                .id;
            let mut gpu = Gpu::default();
            let shown = |b: &Bench| b.app.geometry_key.as_ref().map(|k| k.0 .0);
            let settle = |b: &mut Bench, gpu: &mut Gpu| {
                let t = std::time::Instant::now();
                while shown(b) != Some(b.app.doc.model().revision()) {
                    b.app.builds.poll();
                    gpu.take(b.app.geometry_3d());
                    std::thread::sleep(std::time::Duration::from_millis(1));
                    assert!(t.elapsed().as_secs() < 60, "caught up");
                }
                t.elapsed().as_secs_f64() * 1e3
            };
            settle(&mut b, &mut gpu);
            let whole = gpu.sent;
            up_to_last(&mut b, &[id], Command::Move, 2, POINTS[1]);
            settle(&mut b, &mut gpu);
            whys();
            let (mut ui, mut sent, mut changes) = (vec![], vec![], 0);
            let frames = 30;
            for k in 1..=frames {
                b.hover(POINTS[1] + egui::vec2(k as f32 * 3.0, k as f32 * -1.5));
                b.app.builds.poll();
                let t = std::time::Instant::now();
                let w = gpu.take(b.app.geometry_3d());
                ui.push(t.elapsed().as_secs_f64() * 1e3);
                if w != Way::Nothing {
                    changes += 1;
                    sent.push(gpu.sent as f64);
                }
                std::thread::sleep(std::time::Duration::from_millis(16));
            }
            let late = settle(&mut b, &mut gpu);
            eprintln!(
                "{name}, B-4 {}: vista intera {:.1} MB; {frames} fotogrammi a 60 al secondo: \
                 filo della finestra mediana {:.1} ms, massimo {:.1} ms; la vista 3D cambia \
                 {changes} volte, {:.2} MB inviati ogni volta (mediana); fermo il mouse, \
                 mostra il modello in {late:.0} ms {:?}",
                if on { "acceso" } else { "spento" },
                whole as f64 / 1e6,
                median(ui.clone()),
                max(&ui),
                median(sent) / 1e6,
                whys()
            );
        }
    }
}

/// As the program runs: the elements the change reaches built again on
/// a worker. While it builds, the card keeps what it drew; whatever it
/// draws at any frame is, bit for bit, what the 3D view drew before B-4
/// for a model the command showed (never a mixture), and once the pointer
/// stops, for the model shown.
#[test]
fn on_a_worker_each_frame_draws_a_model_shown() {
    // a test: the reference index's checks stay on for all (see checking)
    checking();
    let _local = Local::on(true);
    for (what, make) in [
        (
            "house wall",
            &(|| scene(Scene::HouseWall)) as &dyn Fn() -> (Bench, Vec<ElementId>),
        ),
        ("BIM", &|| {
            let mut b = Bench::new(big_bim(2));
            let wall = b
                .app
                .doc
                .model()
                .iter()
                .find(|e| e.name == "GF South")
                .expect("the south wall")
                .id;
            b.select(&[wall]);
            (b, vec![wall])
        }),
    ] {
        let (mut b, ids) = make();
        let ctx = b.ctx.clone();
        b.app.builds.set_context(ctx.clone());
        let mut gpu = Gpu::default();
        // the first view: the scene built on the spot
        let mut models = std::collections::HashMap::new();
        let shown_rev = |b: &Bench| b.app.geometry_key.as_ref().map(|k| k.0 .0);
        let ways = std::cell::RefCell::new(vec![]);
        let step = |b: &mut Bench,
                    gpu: &mut Gpu,
                    models: &mut std::collections::HashMap<u64, creabim_core::Model>,
                    label: &str,
                    settle: bool| {
            let m = b.app.doc.model().clone();
            models.insert(m.revision(), m);
            // waiting by the clock, not by turns: on a slow machine (the
            // Windows runner, a debug build, sleeps of 15 ms) 2000 turns
            // were too few for the BIM model; a worker that never catches
            // up still fails, after ten minutes
            let start = std::time::Instant::now();
            loop {
                let w = gpu.take(b.app.geometry_3d());
                if w != Way::Nothing {
                    ways.borrow_mut().push(w);
                    let r = shown_rev(b).expect("something shown");
                    let model = models.get(&r).expect("a model the command showed").clone();
                    verify(b, gpu, &model, w, &format!("{what}, {label}, revision {r}"));
                }
                if !settle
                    || shown_rev(b) == Some(b.app.doc.model().revision())
                    || start.elapsed() > std::time::Duration::from_secs(600)
                {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            if settle {
                assert_eq!(
                    shown_rev(b),
                    Some(b.app.doc.model().revision()),
                    "{what}, {label}: caught up"
                );
            }
        };
        step(&mut b, &mut gpu, &mut models, "before", true);
        b.select(&ids);
        b.app.run_command(&ctx, Command::Move, None);
        b.hover(egui::Pos2::new(540.0, 450.0));
        step(&mut b, &mut gpu, &mut models, "started", true);
        b.click(POINTS[0]);
        step(&mut b, &mut gpu, &mut models, "base point", true);
        // the pointer moving faster than the worker builds
        for k in 0..12 {
            b.hover(POINTS[1] + egui::vec2(k as f32 * 5.0, k as f32 * -2.0));
            step(&mut b, &mut gpu, &mut models, &format!("frame {k}"), false);
        }
        // still: it catches up with the model shown
        step(&mut b, &mut gpu, &mut models, "still", true);
        let seen = ways.borrow().clone();
        assert!(
            patches(&seen) >= 1,
            "{what}: made from the fondo: {seen:?} {:?}",
            whys()
        );
        // Esc as the worker builds: the project as it was, and nothing
        // the worker was building for the preview given up shown, now or
        // in the next command
        b.hover(POINTS[1] + egui::vec2(-20.0, 9.0));
        step(&mut b, &mut gpu, &mut models, "moved again", false);
        b.frame(vec![key(egui::Key::Escape)]);
        b.frame(vec![key(egui::Key::Escape)]);
        assert!(b.app.plan.modal.is_none());
        step(&mut b, &mut gpu, &mut models, "Esc", true);
        for _ in 0..20 {
            std::thread::sleep(std::time::Duration::from_millis(5));
            step(&mut b, &mut gpu, &mut models, "Esc, later", false);
        }
        models.retain(|r, _| *r == b.app.doc.model().revision());
        // again, confirmed this time
        b.select(&ids);
        b.app.run_command(&ctx, Command::Move, None);
        b.hover(egui::Pos2::new(540.0, 450.0));
        b.click(POINTS[0]);
        for k in 0..6 {
            b.hover(POINTS[2] + egui::vec2(k as f32 * 5.0, 0.0));
            step(
                &mut b,
                &mut gpu,
                &mut models,
                &format!("again, frame {k}"),
                false,
            );
        }
        b.click(POINTS[2] + egui::vec2(30.0, 0.0));
        assert!(b.app.plan.modal.is_none());
        step(&mut b, &mut gpu, &mut models, "confirmed", true);
        b.app.run_command(&ctx, Command::Undo, None);
        step(&mut b, &mut gpu, &mut models, "undone", true);
    }
}
