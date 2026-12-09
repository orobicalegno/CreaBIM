//! P-7 B-5: the graphics card's plan against egui's, corner by corner and
//! pixel by pixel (see `docs/prestazioni/p7-b5-risultati.md`).

use super::*;
use creabim_geom::PlanItem;
use eframe::egui::{Color32, Pos2, Rect, Stroke};
use glam::DVec2;

/// A view of the drawing: the pane, its middle in the drawing, the scale,
/// the turn.
fn xf(rect: Rect, center: DVec2, scale: f32, rot: f64) -> Xf {
    Xf {
        rect,
        center,
        scale,
        rot,
    }
}

/// egui's triangles for what `draw` paints through [`ScreenInk`] at `ppp`.
fn egui_mesh(xf: &Xf, ppp: f32, screen: Rect, draw: &dyn Fn(&mut dyn Ink)) -> egui::Mesh {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(ppp);
    ctx.tessellation_options_mut(|o| o.coarse_tessellation_culling = false);
    let mut shapes = vec![];
    let raw = egui::RawInput {
        screen_rect: Some(screen),
        ..Default::default()
    };
    let mut out = ctx.run_ui(raw, |ui| {
        let painter = ui
            .ctx()
            .layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("t"),
            ))
            .with_clip_rect(screen);
        let mut ink = ScreenInk {
            painter: painter.clone(),
            xf,
        };
        draw(&mut ink);
        painter.for_each_shape(|s| shapes.push(s.clone()));
    });
    // (the font atlas egui made: not wanted here)
    out.textures_delta.clear();
    let mut out = egui::Mesh::default();
    for p in ctx.tessellate(shapes, ppp) {
        if let egui::epaint::Primitive::Mesh(m) = p.primitive {
            out.append(m);
        }
    }
    out
}

/// The card's triangles for the same, placed by the shader's steps: the
/// corners and their colours, and each corner's distance along a dashed
/// line with its pattern; the triangles left out at this scale dropped.
struct Placed {
    mesh: egui::Mesh,
    along: Vec<(f32, u32)>,
}

fn gpu_mesh(xf: &Xf, ppp: f32, screen: Rect, dark: bool, draw: &dyn Fn(&mut dyn Ink)) -> Placed {
    let mut g = Geometry::new(ppp, dark);
    g.begin();
    draw(&mut g);
    g.finish();
    place_all(&g, &View::new(xf, screen.size(), ppp))
}

fn place_all(g: &Geometry, view: &View) -> Placed {
    let at: Vec<Option<Pos2>> = g.vertices.iter().map(|v| place(v, view)).collect();
    // the triangles kept, their corners in their own order
    let kept: Vec<&[u32]> = g
        .indices
        .chunks(3)
        .filter(|t| t.iter().all(|i| at[*i as usize].is_some()))
        .collect();
    let mut used = vec![false; g.vertices.len()];
    for t in &kept {
        for i in *t {
            used[*i as usize] = true;
        }
    }
    let mut mesh = egui::Mesh::default();
    let mut along = vec![];
    let mut new_index = vec![u32::MAX; g.vertices.len()];
    for (i, v) in g.vertices.iter().enumerate() {
        if !used[i] {
            continue;
        }
        new_index[i] = mesh.vertices.len() as u32;
        mesh.colored_vertex(
            at[i].unwrap(),
            Color32::from_rgba_premultiplied(
                v.color as u8,
                (v.color >> 8) as u8,
                (v.color >> 16) as u8,
                (v.color >> 24) as u8,
            ),
        );
        along.push((v.along[0] * view.scale + v.along[1], v.dash));
    }
    for t in kept {
        for i in t {
            mesh.indices.push(new_index[*i as usize]);
        }
    }
    Placed { mesh, along }
}

/// The meshes are the same: corners in the same order, within `tol`
/// points, the same colours, the same triangles.
#[track_caller]
fn assert_same_mesh(a: &egui::Mesh, b: &egui::Mesh, tol: f32, what: &str) {
    assert_eq!(a.vertices.len(), b.vertices.len(), "{what}: corners");
    assert_eq!(a.indices, b.indices, "{what}: triangles");
    for (i, (x, y)) in a.vertices.iter().zip(&b.vertices).enumerate() {
        let d = (x.pos - y.pos).length();
        // egui works in single precision on the screen: far off the screen
        // (thousands of points out) its own corners stray by millionths of
        // the distance, so the allowance grows with it there.
        let far = x.pos.to_vec2().length() - screen().max.to_vec2().length();
        assert!(
            d <= tol + 4e-6 * far.max(0.0),
            "{what}: corner {i} at {:?} on screen, {:?} on the card ({d} points apart)",
            x.pos,
            y.pos
        );
        assert_eq!(x.color, y.color, "{what}: corner {i}'s colour");
    }
}

fn screen() -> Rect {
    Rect::from_min_size(Pos2::new(0.0, 0.0), egui::vec2(800.0, 600.0))
}

/// The views tried: scales from a whole site to a detail, turned and not,
/// near the origin and far from it (georeferenced drawings), at the
/// screens' usual scales.
fn views(at: DVec2) -> Vec<(Xf, f32)> {
    let pane = Rect::from_min_max(Pos2::new(13.3, 21.7), Pos2::new(781.0, 590.2));
    let mut v = vec![];
    for ppp in [1.0f32, 1.25, 1.5, 2.0] {
        for (scale, rot) in [
            (2.0f32, 0.0f64),
            (37.3, 0.0),
            (121.7, 0.0),
            (811.0, 0.0),
            (121.7, std::f64::consts::FRAC_PI_2),
            // Not 0.3: the starter house has a 0.309 slope that egui would
            // see exactly level on screen at that turn, and round to pixels
            // as if the drawing's level lines (a fifth of a pixel apart).
            // The card rounds only the drawing's own level and plumb lines.
            (121.7, 0.37),
            (811.0, -1.1),
        ] {
            v.push((xf(pane, at + DVec2::new(0.0137, -0.0291), scale, rot), ppp));
        }
    }
    v
}

/// Strokes of every kind egui draws a plan with: level, plumb and slanted
/// segments of every pen's width, polylines with gentle and sharp
/// corners, outlines, convex shapes both ways round, fills.
/// Something drawn on an [`Ink`].
type Drawn = Box<dyn Fn(&mut dyn Ink)>;

fn strokes(o: DVec2) -> Vec<Drawn> {
    let p = move |x: f64, y: f64| o + DVec2::new(x, y);
    let mut v: Vec<Drawn> = vec![];
    for w in [0.6f32, 1.0, 1.2, 1.5, 1.6, 1.8, 2.0, 2.88] {
        let c = Color32::from_rgb(20, 40, 60);
        v.push(Box::new(move |ink| {
            ink.segment(p(0.0, 0.0), p(1.3, 0.0), Stroke::new(w, c))
        }));
        v.push(Box::new(move |ink| {
            ink.segment(p(1.3, 0.5), p(0.0, 0.5), Stroke::new(w, c))
        }));
        v.push(Box::new(move |ink| {
            ink.segment(p(0.2, -0.7), p(0.2, 0.9), Stroke::new(w, c))
        }));
        v.push(Box::new(move |ink| {
            ink.segment(p(0.4, 0.9), p(0.4, -0.7), Stroke::new(w, c))
        }));
        v.push(Box::new(move |ink| {
            ink.segment(p(-0.3, -0.2), p(0.9, 0.7), Stroke::new(w, c))
        }));
        v.push(Box::new(move |ink| {
            ink.line(
                &[
                    p(0.0, 0.0),
                    p(0.5, 0.1),
                    p(0.6, 0.6),
                    p(0.2, 0.1),
                    p(0.9, -0.4),
                ],
                Stroke::new(w, c),
            )
        }));
        v.push(Box::new(move |ink| {
            ink.closed(
                &[
                    p(0.0, 0.0),
                    p(0.7, 0.05),
                    p(0.75, 0.4),
                    p(0.1, 0.5),
                    p(0.3, 0.2),
                ],
                Stroke::new(w, c),
            )
        }));
        let fill = Color32::from_gray(150);
        v.push(Box::new(move |ink| {
            ink.convex(
                &[p(0.0, 0.0), p(0.7, 0.0), p(0.7, 0.3), p(0.0, 0.3)],
                fill,
                Stroke::new(w, c),
            )
        }));
        v.push(Box::new(move |ink| {
            ink.convex(
                &[p(0.0, 0.3), p(0.7, 0.3), p(0.7, 0.0), p(0.0, 0.0)],
                fill,
                Stroke::new(w, c),
            )
        }));
    }
    v.push(Box::new(move |ink| {
        ink.fill(
            &[
                p(0.0, 0.0),
                p(1.0, 0.0),
                p(1.0, 1.0),
                p(0.5, 0.4),
                p(0.0, 1.0),
            ],
            Color32::from_rgb(250, 205, 160),
        )
    }));
    v.push(Box::new(move |ink| {
        ink.convex(
            &[p(0.0, 0.0), p(0.7, 0.0), p(0.7, 0.3)],
            Color32::from_gray(150),
            Stroke::NONE,
        )
    }));
    v.push(Box::new(move |ink| {
        ink.hatch(0.004, Stroke::new(0.6, Color32::from_gray(70)), &|| {
            vec![(p(0.0, 0.0), p(1.0, 0.0)), (p(0.0, 0.004), p(1.0, 0.004))]
        })
    }));
    v
}

/// Every kind of stroke, in every view: the card's corners are egui's.
#[test]
fn the_cards_strokes_are_eguis() {
    for origin in [DVec2::ZERO, DVec2::new(512_345.678, 5_034_567.891)] {
        for (k, draw) in strokes(origin).iter().enumerate() {
            for (x, ppp) in views(origin) {
                let what = format!(
                    "stroke {k}, origin {origin}, scale {}, turn {}, {ppp} pixels a point",
                    x.scale, x.rot
                );
                let a = egui_mesh(&x, ppp, screen(), draw.as_ref());
                let b = gpu_mesh(&x, ppp, screen(), false, draw.as_ref());
                assert_same_mesh(&a, &b.mesh, 1e-2, &what);
            }
        }
    }
}

/// The colours of a faded painter and of dark paper are egui's.
#[test]
fn faded_and_dark_colours_are_eguis() {
    let x = views(DVec2::ZERO).swap_remove(2).0;
    let draw = |ink: &mut dyn Ink| {
        ink.segment(
            DVec2::ZERO,
            DVec2::new(1.0, 0.3),
            Stroke::new(1.6, Color32::from_gray(40)),
        );
        ink.convex(
            &[DVec2::ZERO, DVec2::new(1.0, 0.0), DVec2::new(1.0, 1.0)],
            Color32::from_rgb(200, 120, 40),
            Stroke::new(0.6, Color32::BLACK),
        );
        ink.fill(
            &[DVec2::ZERO, DVec2::new(1.0, 0.0), DVec2::new(0.0, 1.0)],
            Color32::from_gray(150).gamma_multiply(0.18),
        );
    };
    for opacity in [1.0f32, 0.22, 0.6] {
        for dark in [false, true] {
            // egui: the painter's opacity, then dark paper's turn
            let ctx = egui::Context::default();
            let mut shapes = vec![];
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen()),
                    ..Default::default()
                },
                |ui| {
                    let mut painter = ui
                        .ctx()
                        .layer_painter(egui::LayerId::new(
                            egui::Order::Foreground,
                            egui::Id::new("t"),
                        ))
                        .with_clip_rect(screen());
                    painter.set_opacity(opacity);
                    draw(&mut ScreenInk {
                        painter: painter.clone(),
                        xf: &x,
                    });
                    painter.for_each_shape(|s| shapes.push(s.clone()));
                },
            );
            out.textures_delta.clear();
            if dark {
                for s in &mut shapes {
                    egui::epaint::shape_transform::adjust_colors(&mut s.shape, |c| {
                        *c = crate::app::paper_dark(*c)
                    });
                }
            }
            let mut a = egui::Mesh::default();
            for p in ctx.tessellate(shapes, 1.0) {
                if let egui::epaint::Primitive::Mesh(m) = p.primitive {
                    a.append(m);
                }
            }
            let mut g = Geometry::new(1.0, dark);
            g.opacity = opacity;
            g.begin();
            draw(&mut g);
            g.finish();
            let b = place_all(&g, &View::new(&x, screen().size(), 1.0));
            assert_same_mesh(
                &a,
                &b.mesh,
                2e-3,
                &format!("opacity {opacity}, dark {dark}"),
            );
        }
    }
}

/// Hatches show on the card exactly when egui draws them: more than 3
/// points apart.
#[test]
fn hatches_show_at_the_same_scales() {
    let spacing = 0.004;
    for scale in [700.0f32, 749.0, 750.0, 750.1, 751.0, 900.0] {
        let x = xf(screen(), DVec2::ZERO, scale, 0.0);
        let draw = |ink: &mut dyn Ink| {
            ink.hatch(spacing, Stroke::new(0.6, Color32::from_gray(70)), &|| {
                vec![(DVec2::ZERO, DVec2::new(0.1, 0.0))]
            })
        };
        let a = egui_mesh(&x, 1.0, screen(), &draw);
        let b = gpu_mesh(&x, 1.0, screen(), false, &draw);
        assert_eq!(
            a.vertices.is_empty(),
            b.mesh.vertices.is_empty(),
            "scale {scale}: hatches drawn by egui {}, by the card {}",
            !a.vertices.is_empty(),
            !b.mesh.vertices.is_empty()
        );
    }
}

// ---------------------------------------------------------------------------
// Pixels

/// `mesh` painted on a white page of `w` × `h` pixels as the card paints
/// (premultiplied colours over, sampled at each pixel's centre); with
/// `along`, a dashed line's coverage too.
fn raster(
    mesh: &egui::Mesh,
    along: Option<&[(f32, u32)]>,
    ppp: f32,
    w: usize,
    h: usize,
    feathering: f32,
) -> Vec<[f32; 3]> {
    let mut img = vec![[1.0f32; 3]; w * h];
    let px = |p: Pos2| (p.x * ppp, p.y * ppp);
    for t in mesh.indices.chunks(3) {
        let v: Vec<&egui::epaint::Vertex> = t.iter().map(|i| &mesh.vertices[*i as usize]).collect();
        let (a, b, c) = (px(v[0].pos), px(v[1].pos), px(v[2].pos));
        let area = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
        if area.abs() < 1e-12 {
            continue;
        }
        let lo_x = a.0.min(b.0).min(c.0).floor().max(0.0) as usize;
        let hi_x = (a.0.max(b.0).max(c.0).ceil() as usize).min(w);
        let lo_y = a.1.min(b.1).min(c.1).floor().max(0.0) as usize;
        let hi_y = (a.1.max(b.1).max(c.1).ceil() as usize).min(h);
        for y in lo_y..hi_y {
            for x in lo_x..hi_x {
                let (sx, sy) = (x as f32 + 0.5, y as f32 + 0.5);
                let w0 = ((b.0 - sx) * (c.1 - sy) - (b.1 - sy) * (c.0 - sx)) / area;
                let w1 = ((c.0 - sx) * (a.1 - sy) - (c.1 - sy) * (a.0 - sx)) / area;
                let w2 = 1.0 - w0 - w1;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                let col = |k: usize| {
                    let f = |vx: &egui::epaint::Vertex| vx.color.to_array()[k] as f32 / 255.0;
                    w0 * f(v[0]) + w1 * f(v[1]) + w2 * f(v[2])
                };
                let mut cov = 1.0;
                if let Some(al) = along {
                    let d = al[t[0] as usize].1;
                    let s = w0 * al[t[0] as usize].0
                        + w1 * al[t[1] as usize].0
                        + w2 * al[t[2] as usize].0;
                    cov = coverage(s, d, feathering);
                }
                let alpha = col(3) * cov;
                let p = &mut img[y * w + x];
                for (k, c) in p.iter_mut().enumerate() {
                    *c = col(k) * cov + *c * (1.0 - alpha);
                }
            }
        }
    }
    img
}

/// Dashed lines: the card lays the dashes along the line and softens their
/// ends; egui cuts the line into short segments and rounds each one's
/// ends to pixel centres, so a dash inks a pixel more or less depending on
/// where it falls. On screen they must match: the same dashes in the same
/// places, the same ink over a few placements (each within a fifth), and
/// pixels differing much only at the dashes' ends.
#[test]
fn dashed_lines_look_as_eguis() {
    let small = Rect::from_min_size(Pos2::ZERO, egui::vec2(200.0, 150.0));
    for ppp in [1.0f32, 1.5, 2.0] {
        for (a, b) in [
            (DVec2::new(-1.0, 0.33), DVec2::new(1.0, 0.33)),
            (DVec2::new(0.21, -0.7), DVec2::new(0.21, 0.7)),
            (DVec2::new(-0.8, -0.5), DVec2::new(0.9, 0.6)),
        ] {
            for (w, dash, gap) in [
                (1.0f32, 6.0f32, 4.0f32),
                (2.0, 6.0, 4.0),
                (1.0, 12.0, 4.0),
                (1.8, 6.0, 4.0),
            ] {
                let what = format!("{a}–{b}, width {w}, {dash}/{gap}, {ppp} pixels a point");
                let (mut all_a, mut all_b) = (0.0, 0.0);
                // the dashes a fraction of a pixel further each time
                for shift in [0.0, 0.3, 0.55, 0.8] {
                    let s = DVec2::splat(shift / (90.0 * ppp as f64));
                    let (a, b) = (a + s, b + s);
                    let x = xf(small, DVec2::new(0.003, 0.001), 90.0, 0.0);
                    let draw = |ink: &mut dyn Ink| {
                        ink.dashed(a, b, Stroke::new(w, Color32::BLACK), dash, gap)
                    };
                    let e = egui_mesh(&x, ppp, small, &draw);
                    let g = gpu_mesh(&x, ppp, small, false, &draw);
                    let (pw, ph) = ((200.0 * ppp) as usize, (150.0 * ppp) as usize);
                    let ia = raster(&e, None, ppp, pw, ph, 1.0 / ppp);
                    let ib = raster(&g.mesh, Some(&g.along), ppp, pw, ph, 1.0 / ppp);
                    let mut ink_a = 0.0;
                    let mut ink_b = 0.0;
                    let mut worst = 0.0f32;
                    let mut differ = 0;
                    for (pa, pb) in ia.iter().zip(&ib) {
                        ink_a += 1.0 - pa[0];
                        ink_b += 1.0 - pb[0];
                        let d = (pa[0] - pb[0]).abs();
                        worst = worst.max(d);
                        if d > 0.5 {
                            differ += 1;
                        }
                    }
                    assert!(
                        (ink_a - ink_b).abs() <= 0.2 * ink_a,
                        "{what}, {shift} further: ink {ink_a:.1} with egui, {ink_b:.1} on the card"
                    );
                    // no pixel very different but at the dashes' ends
                    let dashes = (ink_a / (w * ppp * dash * ppp)).max(1.0);
                    assert!(
                        differ as f32 <= 2.0 * dashes * (w * ppp).ceil() + 4.0,
                        "{what}, {shift} further: {differ} pixels differ by more than half (worst {worst})"
                    );
                    all_a += ink_a;
                    all_b += ink_b;
                }
                // over the placements, the same ink within a twentieth
                assert!(
                    (all_a - all_b).abs() <= 0.05 * all_a,
                    "{what}: ink {all_a:.1} with egui, {all_b:.1} on the card"
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Whole plans

/// `Ink` without dashed lines (their corners differ by design: see
/// [`dashed_lines_look_as_eguis`]).
struct NoDash<'a>(&'a mut dyn Ink);

impl Ink for NoDash<'_> {
    fn fill(&mut self, points: &[DVec2], colour: Color32) {
        self.0.fill(points, colour)
    }
    fn segment(&mut self, a: DVec2, b: DVec2, stroke: Stroke) {
        self.0.segment(a, b, stroke)
    }
    fn line(&mut self, points: &[DVec2], stroke: Stroke) {
        self.0.line(points, stroke)
    }
    fn closed(&mut self, points: &[DVec2], stroke: Stroke) {
        self.0.closed(points, stroke)
    }
    fn convex(&mut self, points: &[DVec2], fill: Color32, stroke: Stroke) {
        self.0.convex(points, fill, stroke)
    }
    fn dashed(&mut self, _: DVec2, _: DVec2, _: Stroke, _: f32, _: f32) {}
    fn hatch(&mut self, spacing: f64, stroke: Stroke, lines: &dyn Fn() -> Vec<(DVec2, DVec2)>) {
        self.0.hatch(spacing, stroke, lines)
    }
}

/// Every item of the house's plans that the card draws, drawn by egui and
/// by the card in several views, as the plan's loop draws them (plain,
/// selected, faded, X-ray): the same corners and colours.
#[test]
fn the_cards_plans_are_eguis() {
    for (name, model) in [
        ("starter house", creabim_core::starter::starter_house()),
        ("layered house", creabim_core::sample::layered_house()),
    ] {
        let plan = model
            .iter()
            .find(|e| e.name == "Ground Floor plan")
            .map(|e| e.id)
            .or_else(|| {
                model
                    .iter()
                    .find(|e| {
                        matches!(e.kind, creabim_core::ElementKind::View(_))
                            && e.name.to_lowercase().contains("plan")
                    })
                    .map(|e| e.id)
            })
            .unwrap();
        let drawing = creabim_geom::section::view_drawing_with(&model, plan, false).unwrap();
        let items: Vec<&PlanItem> = drawing.items.iter().collect();
        assert!(items.len() > 100, "{name}: a plan to draw");
        let mm = 0.01;
        let lo = items
            .iter()
            .filter_map(|i| match i {
                PlanItem::Line { a, .. } => Some(*a),
                _ => None,
            })
            .fold(DVec2::splat(f64::MAX), |a, b| a.min(b));
        for (x, ppp) in views(lo + DVec2::new(4.0, 3.0)).into_iter().step_by(3) {
            for (mode, selected, xray) in [
                ("plain", false, false),
                ("selected", true, false),
                ("X-ray", false, true),
            ] {
                let draw = |ink: &mut dyn Ink| {
                    let ink = &mut NoDash(ink);
                    for item in &items {
                        if xray {
                            crate::planview::ink_item_xray(ink, item, selected, mm, &model);
                        } else {
                            crate::planview::ink_item(
                                ink,
                                item,
                                selected,
                                mm,
                                &crate::planview::Ovr::default(),
                            );
                        }
                    }
                };
                let a = egui_mesh(&x, ppp, screen(), &draw);
                let b = gpu_mesh(&x, ppp, screen(), false, &draw);
                assert_same_mesh(
                    &a,
                    &b.mesh,
                    1e-2,
                    &format!("{name}, {mode}, scale {}, turn {}, {ppp}", x.scale, x.rot),
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// On a graphics card

/// Waits for a wgpu future (they finish as the device is polled).
fn block_on<F: std::future::Future>(f: F) -> F::Output {
    let mut f = std::pin::pin!(f);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            return v;
        }
        std::thread::yield_now();
    }
}

/// A graphics card to try the shader on: here the software one
/// (lavapipe), where there is one; none, and the test says so and passes.
fn card() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter =
        block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).ok()?;
    block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()
}

/// `draw` drawn by the shader on the card, as the app does it (the
/// callback's prepare and paint), read back: each pixel's grey, 0 black.
fn on_card(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    xf: &Xf,
    ppp: f32,
    screen: Rect,
    draw: &dyn Fn(&mut dyn Ink),
) -> Vec<f32> {
    use egui_wgpu::CallbackTrait;
    let (w, h) = (
        (screen.width() * ppp) as u32,
        (screen.height() * ppp) as u32,
    );
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut resources = egui_wgpu::CallbackResources::default();
    resources.insert(Gpu::new(device, format));
    let mut g = Geometry::new(ppp, false);
    g.begin();
    draw(&mut g);
    g.finish();
    let n = g.indices.len() as u32;
    let mut view = View::new(xf, screen.size(), ppp);
    view.dithering = 0;
    let paint = PlanPaint::new(
        view,
        Arc::new(Batch::new(g)),
        None,
        vec![Draw {
            dynamic: false,
            indices: 0..n,
        }],
    );
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let screen_desc = egui_wgpu::ScreenDescriptor {
        size_in_pixels: [w, h],
        pixels_per_point: ppp,
    };
    let mut encoder = device.create_command_encoder(&Default::default());
    paint.prepare(device, queue, &screen_desc, &mut encoder, &mut resources);
    paint.finish_prepare(device, queue, &mut encoder, &mut resources);
    let tv = target.create_view(&Default::default());
    {
        let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &tv,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        let mut pass = pass.forget_lifetime();
        let info = egui::PaintCallbackInfo {
            viewport: screen,
            clip_rect: screen,
            pixels_per_point: ppp,
            screen_size_px: [w, h],
        };
        paint.paint(info, &mut pass, &resources);
    }
    let row = (w * 4).div_ceil(256) * 256;
    let out = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (row * h) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &out,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: Some(h),
            },
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
    let slice = out.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    let data = slice.get_mapped_range().unwrap();
    let mut grey = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        for x in 0..w {
            grey.push(data[(y * row + x * 4) as usize] as f32 / 255.0);
        }
    }
    grey
}

/// The shader itself, on a card: the house's plans and dashed lines,
/// turned, at several scales and far from the origin, read back pixel by
/// pixel against egui's triangles. This proves the shader is valid WGSL
/// for wgpu and places what the CPU copy ([`place`]) places; it is the
/// software card, not the user's (see the B-5 report).
#[test]
fn the_shader_draws_as_egui_on_a_card() {
    let Some((device, queue)) = card() else {
        eprintln!("no graphics card here (not even a software one): shader not tried");
        return;
    };
    let small = Rect::from_min_size(Pos2::ZERO, egui::vec2(320.0, 240.0));
    let model = creabim_core::sample::layered_house();
    let plan = model
        .iter()
        .find(|e| {
            matches!(e.kind, creabim_core::ElementKind::View(_))
                && e.name.to_lowercase().contains("plan")
        })
        .map(|e| e.id)
        .unwrap();
    let drawing = creabim_geom::section::view_drawing_with(&model, plan, false).unwrap();
    let lo = drawing
        .items
        .iter()
        .filter_map(|i| match i {
            PlanItem::Line { a, .. } => Some(*a),
            _ => None,
        })
        .fold(DVec2::splat(f64::MAX), |a, b| a.min(b));
    // on a wall's corner, for the close views
    let corner = drawing
        .items
        .iter()
        .filter_map(|i| match i {
            PlanItem::Line { a, .. } => Some(*a),
            _ => None,
        })
        .min_by(|a, b| {
            (*a - lo - DVec2::splat(1.0))
                .length()
                .total_cmp(&(*b - lo - DVec2::splat(1.0)).length())
        })
        .unwrap();
    let house = |ink: &mut dyn Ink| {
        for item in &drawing.items {
            crate::planview::ink_item(ink, item, false, 0.01, &crate::planview::Ovr::default());
        }
    };
    let far = DVec2::new(512345.678, 5034567.891);
    let dashes = move |ink: &mut dyn Ink| {
        ink.dashed(
            far + DVec2::new(-1.0, 0.33),
            far + DVec2::new(1.0, 0.33),
            Stroke::new(1.0, Color32::BLACK),
            6.0,
            4.0,
        );
        ink.dashed(
            far + DVec2::new(0.21, -0.7),
            far + DVec2::new(0.21, 0.7),
            Stroke::new(2.0, Color32::BLACK),
            6.0,
            4.0,
        );
        ink.dashed(
            far + DVec2::new(-0.8, -0.5),
            far + DVec2::new(0.9, 0.6),
            Stroke::new(1.0, Color32::BLACK),
            12.0,
            4.0,
        );
        ink.segment(
            far + DVec2::new(-1.0, -0.9),
            far + DVec2::new(1.0, -0.9),
            Stroke::new(1.0, Color32::BLACK),
        );
    };
    type Case<'a> = (&'a str, Xf, f32, &'a dyn Fn(&mut dyn Ink));
    let cases: Vec<Case> = vec![
        (
            "house",
            xf(small, lo + DVec2::new(4.0, 3.0), 37.3, 0.0),
            1.0,
            &house,
        ),
        (
            "house close",
            xf(small, corner + DVec2::new(0.0137, -0.0291), 121.7, 0.0),
            1.5,
            &house,
        ),
        (
            "house turned",
            xf(small, corner + DVec2::new(0.0137, -0.0291), 121.7, 0.37),
            2.0,
            &house,
        ),
        (
            "house plumb",
            xf(
                small,
                corner + DVec2::new(0.0137, -0.0291),
                300.0,
                std::f64::consts::FRAC_PI_2,
            ),
            1.25,
            &house,
        ),
        ("dashes far off", xf(small, far, 90.0, 0.0), 1.0, &dashes),
        (
            "dashes far off, 2 pixels",
            xf(small, far, 90.0, 0.0),
            2.0,
            &dashes,
        ),
    ];
    for (what, x, ppp, draw) in cases {
        let got = on_card(&device, &queue, &x, ppp, small, draw);
        let (pw, ph) = (
            (small.width() * ppp) as usize,
            (small.height() * ppp) as usize,
        );
        let want = raster(
            &egui_mesh(&x, ppp, small, draw),
            None,
            ppp,
            pw,
            ph,
            1.0 / ppp,
        );
        let (mut ink_a, mut ink_b, mut differ) = (0.0, 0.0, 0usize);
        for (a, b) in want.iter().zip(&got) {
            ink_a += 1.0 - a[0];
            ink_b += 1.0 - b;
            if (a[0] - b).abs() > 0.5 {
                differ += 1;
            }
        }
        assert!(ink_a > 50.0, "{what}: something drawn ({ink_a} {ink_b})");
        // blending and 8-bit colours differ a little from the reference
        // rasteriser; dashes' ends a little more (see above)
        assert!(
            (ink_a - ink_b).abs() <= 0.05 * ink_a,
            "{what}: ink {ink_a:.1} by egui's triangles, {ink_b:.1} by the card"
        );
        assert!(
            differ as f32 <= 0.01 * ink_a + 20.0,
            "{what}: {differ} pixels differ by more than half (of {ink_a:.0} inked)"
        );
    }
}
