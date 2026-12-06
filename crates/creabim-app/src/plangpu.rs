//! P-7 B-5: the plan's linework and fills on the graphics card.
//!
//! Before B-5 every item of a plan was made into triangles on screen by
//! egui each time something changed, and while the view was zoomed or
//! panned the last triangles were stretched instead, without soft edges
//! and without hatches (DF-5: line weights that grew and shrank, hatches
//! that vanished, a jump in quality when the motion stopped).
//!
//! Here the lines and fills of a drawing are made into triangles once, in
//! drawing coordinates: each corner is a point of the drawing plus a small
//! offset in screen points (half a line's width, its soft edge), worked
//! out exactly as egui's tessellator does on screen. The graphics card
//! places them for the view at every frame: the drawing moves and scales,
//! the offsets keep their size on screen. A line keeps its weight and its
//! soft edge at any zoom, as egui draws it at rest, and zoom and pan only
//! change the view's few numbers. Text, dimensions, tags and pictures stay
//! with egui, drawn afresh every frame at their size, in their place in
//! the drawing order.
//!
//! What the items draw goes through [`Ink`]: [`ScreenInk`] (egui, on
//! screen, as before B-5) or [`Geometry`] (drawing coordinates, for the
//! graphics card), so both draw the same things with the same pens.

use crate::planview::Xf;
use creabim_geom::triangulate::triangulate;
use eframe::egui::{self, Color32, Pos2, Stroke, Vec2};
use eframe::egui_wgpu::{self, wgpu};
use glam::DVec2;
use std::sync::Arc;
use wgpu::util::DeviceExt;

/// What an item's lines and fills are drawn with. The calls are those the
/// plan made of egui before B-5, with points of the drawing.
pub trait Ink {
    /// A filled outline, triangulated (egui: a mesh, no soft edge).
    fn fill(&mut self, points: &[DVec2], colour: Color32);
    /// A straight line (egui: a line segment, kept on whole pixels when
    /// level or plumb).
    fn segment(&mut self, a: DVec2, b: DVec2, stroke: Stroke);
    /// An open polyline.
    fn line(&mut self, points: &[DVec2], stroke: Stroke);
    /// A closed outline.
    fn closed(&mut self, points: &[DVec2], stroke: Stroke);
    /// A convex outline, filled and stroked.
    fn convex(&mut self, points: &[DVec2], fill: Color32, stroke: Stroke);
    /// A dashed straight line: `dash` and `gap` in screen points.
    fn dashed(&mut self, a: DVec2, b: DVec2, stroke: Stroke, dash: f32, gap: f32);
    /// Hatch lines `spacing` apart in the drawing (made by `lines` when
    /// needed): drawn only while they are more than 3 points apart on
    /// screen.
    fn hatch(&mut self, spacing: f64, stroke: Stroke, lines: &dyn Fn() -> Vec<(DVec2, DVec2)>);
}

/// The hatches show while they are more than this many points apart.
pub const HATCH_MIN_PX: f64 = 3.0;

/// [`Ink`] on screen, through egui, as the plan drew before B-5.
pub struct ScreenInk<'a> {
    pub painter: egui::Painter,
    pub xf: &'a Xf,
}

impl ScreenInk<'_> {
    fn pts(&self, points: &[DVec2]) -> Vec<Pos2> {
        points.iter().map(|p| self.xf.to_screen(*p)).collect()
    }
}

impl Ink for ScreenInk<'_> {
    fn fill(&mut self, points: &[DVec2], colour: Color32) {
        crate::planview::fill_polygon(&self.painter, self.xf, points, colour);
    }
    fn segment(&mut self, a: DVec2, b: DVec2, stroke: Stroke) {
        self.painter
            .line_segment([self.xf.to_screen(a), self.xf.to_screen(b)], stroke);
    }
    fn line(&mut self, points: &[DVec2], stroke: Stroke) {
        self.painter
            .add(egui::Shape::line(self.pts(points), stroke));
    }
    fn closed(&mut self, points: &[DVec2], stroke: Stroke) {
        self.painter
            .add(egui::Shape::closed_line(self.pts(points), stroke));
    }
    fn convex(&mut self, points: &[DVec2], fill: Color32, stroke: Stroke) {
        self.painter
            .add(egui::Shape::convex_polygon(self.pts(points), fill, stroke));
    }
    fn dashed(&mut self, a: DVec2, b: DVec2, stroke: Stroke, dash: f32, gap: f32) {
        let (a, b) = (self.xf.to_screen(a), self.xf.to_screen(b));
        self.painter
            .extend(egui::Shape::dashed_line(&[a, b], stroke, dash, gap));
    }
    fn hatch(&mut self, spacing: f64, stroke: Stroke, lines: &dyn Fn() -> Vec<(DVec2, DVec2)>) {
        // (before B-5, and with it off, hatches wait while the view moves)
        if spacing * self.xf.scale as f64 > HATCH_MIN_PX && !crate::planview::navigating() {
            for (a, b) in lines() {
                self.segment(a, b, stroke);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Geometry in drawing coordinates

/// A corner of the triangles kept on the graphics card.
///
/// Its place on screen is the view's image of the drawing point `hi + lo`
/// (two parts, so that a point far from the origin keeps its precision at
/// any zoom) plus `off`, in screen points, turned with the view. The
/// offset is given in the frame of the drawing with y turned downwards
/// (x, −y), where egui's screen frame is the drawing's frame turned by the
/// view's angle and scaled: egui's corners are found there unchanged.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub hi: [f32; 2],
    pub lo: [f32; 2],
    pub off: [f32; 2],
    /// A dashed line: the distance from its start along it, in the
    /// drawing's units and in screen points (the soft ends). A solid
    /// segment kept on pixels: its length (to find the other end).
    pub along: [f32; 2],
    /// Premultiplied sRGBA, as egui's vertices.
    pub color: u32,
    /// Drawn while the view's scale (points per unit of the drawing) is
    /// at least this: specks and dense hatches leave as egui's plan left
    /// them out.
    pub min_scale: f32,
    /// A dashed line: dash and gap lengths in 1/16 points (low and high 16
    /// bits); 0 for a solid line.
    pub dash: u32,
    /// Kept on whole pixels as egui keeps a level or plumb line segment:
    /// bit 0 on; bits 1-2 the way along the segment to its other end
    /// (+x, −x, +y, −y of the drawing); bit 3 only across the line (a
    /// dashed one); bit 4 the line's middle on a pixel's centre (else
    /// between two pixels), as egui decides from its width; bit 5 a point's
    /// mark (offsets on screen, see `Geometry::point_mark`); bit 6 the
    /// segment's second end.
    pub snap: u32,
}

/// In a dash pattern: the line is level or plumb in the drawing.
pub const DASH_ROUNDED: u32 = 1 << 31;
const SNAP_ON: u32 = 1;
const SNAP_ACROSS_ONLY: u32 = 8;
const SNAP_CENTRE: u32 = 16;
const SNAP_POINT: u32 = 32;
const SNAP_IS_B: u32 = 64;

/// Triangles in drawing coordinates, from items drawn with [`Ink`]; each
/// item's indices in a range of their own.
#[derive(Clone, Debug, Default)]
pub struct Geometry {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    /// Each item's indices, in the order drawn (see [`Self::begin`]).
    pub items: Vec<std::ops::Range<u32>>,
    /// egui's soft edge, in points: a pixel.
    pub feathering: f32,
    /// The painter's opacity for what follows (egui's `set_opacity`).
    pub opacity: f32,
    /// Dark paper: colours turned over as egui's plan turns them.
    pub dark: bool,
    /// See [`Vertex::min_scale`], for what follows.
    pub min_scale: f32,
}

/// A point of a path as egui's tessellator keeps it: where it is (the
/// drawing point and an offset in points), and its normal.
#[derive(Clone, Copy, Debug)]
struct PathPoint {
    at: DVec2,
    base: Vec2,
    normal: Vec2,
}

/// The frame of the screen without the view's turn and scale: (x, −y).
fn q(v: DVec2) -> DVec2 {
    DVec2::new(v.x, -v.y)
}

fn normalized(v: DVec2) -> Vec2 {
    let len = v.length();
    let n = if len <= 0.0 { v } else { v / len };
    Vec2::new(n.x as f32, n.y as f32)
}

fn rot90(v: Vec2) -> Vec2 {
    Vec2::new(v.y, -v.x)
}

/// The direction from `a` to `b` turned a right angle, in the (x, −y)
/// frame: egui's normal of a segment.
fn seg_normal(a: DVec2, b: DVec2) -> Vec2 {
    rot90(normalized(q(b - a)))
}

fn open_points(points: &[DVec2]) -> Vec<PathPoint> {
    let n = points.len();
    let at = |p: DVec2, normal: Vec2| PathPoint {
        at: p,
        base: Vec2::ZERO,
        normal,
    };
    let mut out = Vec::with_capacity(n);
    if n == 2 {
        let normal = seg_normal(points[0], points[1]);
        out.push(at(points[0], normal));
        out.push(at(points[1], normal));
        return out;
    }
    out.push(at(points[0], seg_normal(points[0], points[1])));
    let mut n0 = seg_normal(points[0], points[1]);
    for i in 1..n - 1 {
        let mut n1 = seg_normal(points[i], points[i + 1]);
        if n0 == Vec2::ZERO {
            n0 = n1;
        } else if n1 == Vec2::ZERO {
            n1 = n0;
        }
        let normal = (n0 + n1) / 2.0;
        let length_sq = normal.length_sq();
        if length_sq < 0.5 {
            // a corner sharper than a right angle is cut off
            let center = normal.normalized();
            let n0c = (n0 + center) / 2.0;
            let n1c = (n1 + center) / 2.0;
            out.push(at(points[i], n0c / n0c.length_sq()));
            out.push(at(points[i], n1c / n1c.length_sq()));
        } else {
            out.push(at(points[i], normal / length_sq));
        }
        n0 = n1;
    }
    out.push(at(points[n - 1], seg_normal(points[n - 2], points[n - 1])));
    out
}

fn loop_points(points: &[DVec2]) -> Vec<PathPoint> {
    let n = points.len();
    let mut out = Vec::with_capacity(n);
    let mut n0 = seg_normal(points[n - 1], points[0]);
    for i in 0..n {
        let next = if i + 1 == n { 0 } else { i + 1 };
        let mut n1 = seg_normal(points[i], points[next]);
        if n0 == Vec2::ZERO {
            n0 = n1;
        } else if n1 == Vec2::ZERO {
            n1 = n0;
        }
        let normal = (n0 + n1) / 2.0;
        let length_sq = normal.length_sq();
        out.push(PathPoint {
            at: points[i],
            base: Vec2::ZERO,
            normal: normal / length_sq,
        });
        n0 = n1;
    }
    out
}

/// egui's signed area of the path: its sign, the winding on screen.
fn cw_signed_area(path: &[PathPoint]) -> f64 {
    let Some(last) = path.last() else {
        return 0.0;
    };
    let mut prev = q(last.at);
    let mut area = 0.0;
    for p in path {
        let p = q(p.at);
        area += prev.x * p.y - p.x * prev.y;
        prev = p;
    }
    area
}

fn reverse(path: &mut [PathPoint]) {
    path.reverse();
    for p in path.iter_mut() {
        p.normal = -p.normal;
    }
}

fn packed(c: Color32) -> u32 {
    u32::from_le_bytes(c.to_array())
}

/// egui's way of fading a thin line.
fn mul_color(c: Color32, factor: f32) -> Color32 {
    c.gamma_multiply(factor)
}

#[derive(Clone, Copy, Default)]
struct Extra {
    along: [f32; 2],
    dash: u32,
    snap: u32,
}

impl Geometry {
    pub fn new(pixels_per_point: f32, dark: bool) -> Self {
        Self {
            feathering: 1.0 / pixels_per_point,
            opacity: 1.0,
            dark,
            ..Default::default()
        }
    }

    /// The next item: what is drawn until the next call is its own range
    /// of indices.
    pub fn begin(&mut self) {
        let at = self.indices.len() as u32;
        if let Some(last) = self.items.last_mut() {
            last.end = at;
        }
        self.items.push(at..at);
    }

    /// The last item's range closed (call when done).
    pub fn finish(&mut self) {
        let at = self.indices.len() as u32;
        if let Some(last) = self.items.last_mut() {
            last.end = at;
        }
    }

    /// The colour as egui's painter and dark paper would make it.
    fn ink(&self, c: Color32) -> Color32 {
        let c = if self.opacity < 1.0 && c != Color32::PLACEHOLDER {
            c.gamma_multiply(self.opacity)
        } else {
            c
        };
        if self.dark {
            crate::app::paper_dark(c)
        } else {
            c
        }
    }

    fn visible(&self) -> bool {
        self.opacity != 0.0
    }

    fn vertex(&mut self, at: DVec2, off: Vec2, color: Color32, x: Extra) -> u32 {
        let hi = at.as_vec2();
        let lo = (at - hi.as_dvec2()).as_vec2();
        self.vertices.push(Vertex {
            hi: hi.to_array(),
            lo: lo.to_array(),
            off: [off.x, off.y],
            along: x.along,
            color: packed(color),
            min_scale: self.min_scale,
            dash: x.dash,
            snap: x.snap,
        });
        self.vertices.len() as u32 - 1
    }

    fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.indices.extend_from_slice(&[a, b, c]);
    }

    /// egui's `fill_closed_path`, feathered.
    fn fill_closed(&mut self, path: &mut [PathPoint], fill: Color32) {
        if fill == Color32::TRANSPARENT {
            return;
        }
        let n = path.len() as u32;
        if n < 3 {
            return;
        }
        if cw_signed_area(path) < 0.0 {
            reverse(path);
        }
        let f = self.feathering;
        let idx = self.vertices.len() as u32;
        for i in 2..n {
            self.tri(idx + 2 * (i - 1), idx, idx + 2 * i);
        }
        let mut i0 = n - 1;
        for i1 in 0..n {
            let p = path[i1 as usize];
            let dm = 0.5 * f * p.normal;
            self.vertex(p.at, p.base - dm, fill, Extra::default());
            self.vertex(p.at, p.base + dm, Color32::TRANSPARENT, Extra::default());
            self.tri(idx + i1 * 2, idx + i0 * 2, idx + 1 + 2 * i0);
            self.tri(idx + 1 + i0 * 2, idx + 1 + i1 * 2, idx + 2 * i1);
            i0 = i1;
        }
    }

    /// egui's `stroke_and_fill_path` (a solid colour, the stroke in the
    /// middle of the path), feathered; `ends` gives each end of an open
    /// path what it needs beyond its place (dashes, pixel rounding).
    fn stroke_and_fill(
        &mut self,
        path: &mut [PathPoint],
        closed: bool,
        stroke: Stroke,
        fill: Color32,
        ends: [Extra; 2],
    ) {
        let n = path.len() as u32;
        if n < 2 {
            return;
        }
        let (width, color) = if stroke.is_empty() {
            (0.0, Color32::TRANSPARENT)
        } else {
            (stroke.width, stroke.color)
        };
        if width == 0.0 {
            return self.fill_closed(path, fill);
        }
        if fill != Color32::TRANSPARENT && cw_signed_area(path) < 0.0 {
            reverse(path);
        }
        if color == Color32::TRANSPARENT {
            return self.fill_closed(path, fill);
        }
        let f = self.feathering;
        let outer = Color32::TRANSPARENT;
        let idx = self.vertices.len() as u32;
        // what a point carries: an open path's ends theirs
        let extra = |i: u32| -> Extra {
            if closed {
                Extra::default()
            } else if i == 0 {
                ends[0]
            } else if i == n - 1 {
                ends[1]
            } else {
                Extra::default()
            }
        };
        if width <= 0.9 * f {
            // thinner than a pixel: a ridge a pixel each side, fainter
            if fill != Color32::TRANSPARENT && width < f {
                for p in path.iter_mut() {
                    p.base += 0.5 * (f - width) * p.normal;
                }
            }
            let middle = mul_color(color, width / f);
            let mut i0 = n - 1;
            for i1 in 0..n {
                let connect = closed || i1 > 0;
                let p = path[i1 as usize];
                let x = extra(i1);
                self.vertex(p.at, p.base + p.normal * f, outer, x);
                self.vertex(p.at, p.base, middle, x);
                self.vertex(p.at, p.base - p.normal * f, fill, x);
                if connect {
                    self.tri(idx + 3 * i0, idx + 3 * i0 + 1, idx + 3 * i1);
                    self.tri(idx + 3 * i0 + 1, idx + 3 * i1, idx + 3 * i1 + 1);
                    self.tri(idx + 3 * i0 + 1, idx + 3 * i0 + 2, idx + 3 * i1 + 1);
                    self.tri(idx + 3 * i0 + 2, idx + 3 * i1 + 1, idx + 3 * i1 + 2);
                }
                i0 = i1;
            }
            if fill != Color32::TRANSPARENT {
                let idx_fill = idx + 2;
                for i in 2..n {
                    self.tri(idx_fill + 3 * (i - 1), idx_fill, idx_fill + 3 * i);
                }
            }
            return;
        }
        let inner_rad = 0.5 * (width - f);
        let outer_rad = (width + f) / 2.0;
        let quad = |g: &mut Self, i0: u32, i1: u32| {
            g.tri(idx + 4 * i0, idx + 4 * i0 + 1, idx + 4 * i1);
            g.tri(idx + 4 * i0 + 1, idx + 4 * i1, idx + 4 * i1 + 1);
            g.tri(idx + 4 * i0 + 1, idx + 4 * i0 + 2, idx + 4 * i1 + 1);
            g.tri(idx + 4 * i0 + 2, idx + 4 * i1 + 1, idx + 4 * i1 + 2);
            g.tri(idx + 4 * i0 + 2, idx + 4 * i0 + 3, idx + 4 * i1 + 2);
            g.tri(idx + 4 * i0 + 3, idx + 4 * i1 + 2, idx + 4 * i1 + 3);
        };
        if closed {
            let mut i0 = n - 1;
            for i1 in 0..n {
                let p = path[i1 as usize];
                let x = Extra::default();
                self.vertex(p.at, p.base + p.normal * outer_rad, outer, x);
                self.vertex(p.at, p.base + p.normal * inner_rad, color, x);
                self.vertex(p.at, p.base - p.normal * inner_rad, color, x);
                self.vertex(p.at, p.base - p.normal * outer_rad, fill, x);
                quad(self, i0, i1);
                i0 = i1;
            }
            if fill != Color32::TRANSPARENT {
                let idx_fill = idx + 3;
                for i in 2..n {
                    self.tri(idx_fill + 4 * (i - 1), idx_fill, idx_fill + 4 * i);
                }
            }
            return;
        }
        // open: the ends drawn on by a pixel, soft
        {
            let p = path[0];
            let back = rot90(p.normal) * f;
            let x = ends[0];
            let mut xb = x;
            if x.dash != 0 {
                xb.along[1] -= f;
            }
            self.vertex(p.at, p.base + p.normal * outer_rad + back, outer, xb);
            self.vertex(p.at, p.base + p.normal * inner_rad, color, x);
            self.vertex(p.at, p.base - p.normal * inner_rad, color, x);
            self.vertex(p.at, p.base - p.normal * outer_rad + back, outer, xb);
            self.tri(idx, idx + 1, idx + 2);
            self.tri(idx, idx + 2, idx + 3);
        }
        let mut i0 = 0;
        for i1 in 1..n - 1 {
            let p = path[i1 as usize];
            let x = Extra::default();
            self.vertex(p.at, p.base + p.normal * outer_rad, outer, x);
            self.vertex(p.at, p.base + p.normal * inner_rad, color, x);
            self.vertex(p.at, p.base - p.normal * inner_rad, color, x);
            self.vertex(p.at, p.base - p.normal * outer_rad, outer, x);
            quad(self, i0, i1);
            i0 = i1;
        }
        {
            let i1 = n - 1;
            let p = path[i1 as usize];
            let back = -rot90(p.normal) * f;
            let x = ends[1];
            let mut xb = x;
            if x.dash != 0 {
                xb.along[1] += f;
            }
            self.vertex(p.at, p.base + p.normal * outer_rad + back, outer, xb);
            self.vertex(p.at, p.base + p.normal * inner_rad, color, x);
            self.vertex(p.at, p.base - p.normal * inner_rad, color, x);
            self.vertex(p.at, p.base - p.normal * outer_rad + back, outer, xb);
            quad(self, i0, i1);
            self.tri(idx + 4 * i1, idx + 4 * i1 + 1, idx + 4 * i1 + 2);
            self.tri(idx + 4 * i1, idx + 4 * i1 + 2, idx + 4 * i1 + 3);
        }
    }

    /// A straight segment; `dash` in points (0: solid). Level and plumb
    /// ones are kept on whole pixels on screen as egui keeps them.
    fn straight(&mut self, a: DVec2, b: DVec2, stroke: Stroke, dash: Option<(f32, f32)>) {
        if stroke.is_empty() {
            return;
        }
        let stroke = Stroke::new(stroke.width, self.ink(stroke.color));
        let d = b - a;
        if d == DVec2::ZERO {
            if dash.is_none() {
                self.point_mark(a, stroke);
            }
            return;
        }
        // the way to the other end, along an axis of the drawing (or not)
        let tiny = 1e-7;
        let way = if d.x.abs() <= tiny && d.y.abs() > tiny {
            Some(if d.y > 0.0 { 2 } else { 3 })
        } else if d.y.abs() <= tiny && d.x.abs() > tiny {
            Some(if d.x > 0.0 { 0 } else { 1 })
        } else {
            None
        };
        let opposite = |w: u32| w ^ 1;
        // egui's `round_center_to_pixel`: a line an odd number of pixels
        // wide on a pixel's centre, an even one between two
        let ppp = 1.0 / self.feathering;
        let w = stroke.width;
        let odd = (ppp * w * 0.5 + 0.25).fract() > 0.5;
        let centre = if w <= 1.0 / ppp || odd {
            SNAP_CENTRE
        } else {
            0
        };
        let snap = |w: Option<u32>| {
            w.map_or(0, |w| {
                SNAP_ON | (w << 1) | centre | if dash.is_some() { SNAP_ACROSS_ONLY } else { 0 }
            })
        };
        let (pattern, len) = match dash {
            Some((dash, gap)) => {
                let q16 = |v: f32, most: u32| ((v * 16.0).round() as u32).clamp(1, most);
                // the gap's top bit: a level or plumb line, whose dashes
                // egui rounds to pixels (see `coverage`)
                let rounded = if way.is_some() { DASH_ROUNDED } else { 0 };
                (
                    q16(dash, 0xffff) | (q16(gap, 0x7fff) << 16) | rounded,
                    d.length() as f32,
                )
            }
            None => (0, 0.0),
        };
        // a solid level or plumb segment's ends carry its length: the
        // card finds the other end, as egui rounds both
        let solid_len = if dash.is_none() && way.is_some() {
            d.length() as f32
        } else {
            0.0
        };
        let ends = [
            Extra {
                along: [if dash.is_some() { 0.0 } else { solid_len }, 0.0],
                dash: pattern,
                snap: snap(way),
            },
            Extra {
                along: [if dash.is_some() { len } else { solid_len }, 0.0],
                dash: pattern,
                snap: snap(way.map(opposite)) | if way.is_some() { SNAP_IS_B } else { 0 },
            },
        ];
        let normal = seg_normal(a, b);
        let mut path = [
            PathPoint {
                at: a,
                base: Vec2::ZERO,
                normal,
            },
            PathPoint {
                at: b,
                base: Vec2::ZERO,
                normal,
            },
        ];
        self.stroke_and_fill(&mut path, false, stroke, Color32::TRANSPARENT, ends);
    }

    /// A segment of no length (a point's mark): egui rounds its ends a
    /// quarter pixel apart onto pixel centres, so it shows as a pixel's
    /// plumb tick on screen whatever the view's turn (or nothing, when
    /// both ends round onto one centre). Its offsets are on screen.
    fn point_mark(&mut self, at: DVec2, stroke: Stroke) {
        let ppp = 1.0 / self.feathering;
        let w = stroke.width;
        let odd = (ppp * w * 0.5 + 0.25).fract() > 0.5;
        let centre = if w <= 1.0 / ppp || odd {
            SNAP_CENTRE
        } else {
            0
        };
        let ends = [
            Extra {
                snap: SNAP_ON | SNAP_POINT | centre,
                ..Default::default()
            },
            Extra {
                snap: SNAP_ON | SNAP_POINT | centre | SNAP_IS_B,
                ..Default::default()
            },
        ];
        // from the upper end down: the normal egui finds
        let normal = rot90(Vec2::new(0.0, 1.0));
        let mut path = [
            PathPoint {
                at,
                base: Vec2::ZERO,
                normal,
            },
            PathPoint {
                at,
                base: Vec2::ZERO,
                normal,
            },
        ];
        self.stroke_and_fill(&mut path, false, stroke, Color32::TRANSPARENT, ends);
    }

    fn stroke_of(&self, s: Stroke) -> Stroke {
        Stroke::new(s.width, self.ink(s.color))
    }
}

impl Ink for Geometry {
    fn fill(&mut self, points: &[DVec2], colour: Color32) {
        if !self.visible() {
            return;
        }
        let c = self.ink(colour);
        let idx = self.vertices.len() as u32;
        for p in points {
            self.vertex(*p, Vec2::ZERO, c, Extra::default());
        }
        for [a, b, c] in triangulate(points) {
            self.tri(idx + a as u32, idx + b as u32, idx + c as u32);
        }
    }
    fn segment(&mut self, a: DVec2, b: DVec2, stroke: Stroke) {
        if self.visible() {
            self.straight(a, b, stroke, None);
        }
    }
    fn line(&mut self, points: &[DVec2], stroke: Stroke) {
        if !self.visible() || points.len() < 2 {
            return;
        }
        let mut path = open_points(points);
        let s = self.stroke_of(stroke);
        self.stroke_and_fill(
            &mut path,
            false,
            s,
            Color32::TRANSPARENT,
            [Extra::default(); 2],
        );
    }
    fn closed(&mut self, points: &[DVec2], stroke: Stroke) {
        if !self.visible() || points.len() < 2 {
            return;
        }
        let mut path = loop_points(points);
        let s = self.stroke_of(stroke);
        self.stroke_and_fill(
            &mut path,
            true,
            s,
            Color32::TRANSPARENT,
            [Extra::default(); 2],
        );
    }
    fn convex(&mut self, points: &[DVec2], fill: Color32, stroke: Stroke) {
        if !self.visible() || points.len() < 2 {
            return;
        }
        let mut path = loop_points(points);
        let s = self.stroke_of(stroke);
        let fill = self.ink(fill);
        self.stroke_and_fill(&mut path, true, s, fill, [Extra::default(); 2]);
    }
    fn dashed(&mut self, a: DVec2, b: DVec2, stroke: Stroke, dash: f32, gap: f32) {
        if self.visible() {
            self.straight(a, b, stroke, Some((dash, gap)));
        }
    }
    fn hatch(&mut self, spacing: f64, stroke: Stroke, lines: &dyn Fn() -> Vec<(DVec2, DVec2)>) {
        let keep = self.min_scale;
        // strictly more than 3 points apart, as on screen
        let at = (HATCH_MIN_PX / spacing) as f32;
        self.min_scale = keep.max(next_up(at));
        for (a, b) in lines() {
            self.segment(a, b, stroke);
        }
        self.min_scale = keep;
    }
}

/// The smallest f32 above `x` (positive).
fn next_up(x: f32) -> f32 {
    if x.is_finite() && x >= 0.0 {
        f32::from_bits(x.to_bits() + 1)
    } else {
        x
    }
}

// ---------------------------------------------------------------------------
// The view: where the graphics card places the corners

/// The view's numbers for the graphics card: the drawing point at the
/// middle of the pane (two parts), the pane's middle on screen, the turn
/// and the scale; the screen's size and pixels.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct View {
    /// The window, in points.
    pub screen_size: [f32; 2],
    pub center_hi: [f32; 2],
    pub center_lo: [f32; 2],
    pub rect_center: [f32; 2],
    /// cos and sin of the view's angle: the screen is the (x, −y) frame of
    /// the drawing turned by it.
    pub turn: [f32; 2],
    pub scale: f32,
    pub pixels_per_point: f32,
    pub feathering: f32,
    pub dithering: u32,
    pub _pad: [u32; 2],
}

impl View {
    pub fn new(xf: &Xf, screen_size: Vec2, pixels_per_point: f32) -> Self {
        let hi = xf.center.as_vec2();
        let lo = (xf.center - hi.as_dvec2()).as_vec2();
        let c = xf.rect.center();
        Self {
            screen_size: [screen_size.x, screen_size.y],
            center_hi: hi.to_array(),
            center_lo: lo.to_array(),
            rect_center: [c.x, c.y],
            turn: [xf.rot.cos() as f32, xf.rot.sin() as f32],
            scale: xf.scale,
            pixels_per_point,
            feathering: 1.0 / pixels_per_point,
            dithering: 1,
            _pad: [0; 2],
        }
    }

    #[cfg(test)]
    fn turned(&self, v: Vec2) -> Vec2 {
        let [c, s] = self.turn;
        Vec2::new(c * v.x - s * v.y, s * v.x + c * v.y)
    }
}

#[cfg(test)]
/// Rust's rounding (half away from zero), which egui uses.
fn rround(x: f32) -> f32 {
    x.signum() * (x.abs() + 0.5).floor()
}

#[cfg(test)]
fn to_pixel_center(x: f32, ppp: f32) -> f32 {
    (rround(x * ppp - 0.5) + 0.5) / ppp
}

#[cfg(test)]
fn to_pixels(x: f32, ppp: f32) -> f32 {
    rround(x * ppp) / ppp
}

/// egui's rounding of a line segment's ends onto pixels
/// (`tessellate_line_segment`): plumb, then level.
#[cfg(test)]
fn egui_rounded(mut a: Vec2, mut b: Vec2, centre: bool, ppp: f32, quarter: f32) -> (Vec2, Vec2) {
    if a.x == b.x {
        let x = center_on_pixels(a.x, centre, ppp);
        a.x = x;
        b.x = x;
        if a.y < b.y {
            a.y = to_pixel_center(a.y + quarter, ppp);
            b.y = to_pixel_center(b.y - quarter, ppp);
        } else {
            a.y = to_pixel_center(a.y - quarter, ppp);
            b.y = to_pixel_center(b.y + quarter, ppp);
        }
    }
    if a.y == b.y {
        let y = center_on_pixels(a.y, centre, ppp);
        a.y = y;
        b.y = y;
        if a.x < b.x {
            a.x = to_pixel_center(a.x + quarter, ppp);
            b.x = to_pixel_center(b.x - quarter, ppp);
        } else {
            a.x = to_pixel_center(a.x - quarter, ppp);
            b.x = to_pixel_center(b.x + quarter, ppp);
        }
    }
    (a, b)
}

/// egui's `round_center_to_pixel`, its choice made when the line was
/// made (see [`Vertex::snap`]).
#[cfg(test)]
fn center_on_pixels(x: f32, centre: bool, ppp: f32) -> f32 {
    if centre {
        to_pixel_center(x, ppp)
    } else {
        to_pixels(x, ppp)
    }
}

#[cfg(test)]
/// Where the graphics card puts `v` in `view`, in points; `None` when it
/// is left out at this scale (the shader's `vs_main`, step for step).
pub fn place(v: &Vertex, view: &View) -> Option<Pos2> {
    if view.scale < v.min_scale {
        return None;
    }
    let rel = (Vec2::from(v.hi) - Vec2::from(view.center_hi))
        + (Vec2::from(v.lo) - Vec2::from(view.center_lo));
    let q = Vec2::new(rel.x, -rel.y);
    let mut p = Vec2::from(view.rect_center) + view.turned(q) * view.scale;
    let off = Vec2::from(v.off);
    if v.snap & SNAP_ON != 0 {
        let ppp = view.pixels_per_point;
        let centre = v.snap & SNAP_CENTRE != 0;
        let point = v.snap & SNAP_POINT != 0;
        let way_q = if point {
            Vec2::ZERO
        } else {
            match (v.snap >> 1) & 3 {
                0 => Vec2::new(1.0, 0.0),
                1 => Vec2::new(-1.0, 0.0),
                2 => Vec2::new(0.0, -1.0),
                _ => Vec2::new(0.0, 1.0),
            }
        };
        let quarter = 0.25 * view.feathering;
        if v.snap & SNAP_ACROSS_ONLY != 0 {
            // a dashed line: kept on pixels across only
            let way = view.turned(way_q);
            if way.x.abs() < 1e-3 {
                p.x = center_on_pixels(p.x, centre, ppp);
            } else if way.y.abs() < 1e-3 {
                p.y = center_on_pixels(p.y, centre, ppp);
            }
        } else {
            // both ends rounded as egui rounds a line segment, its normal
            // found again from them
            let is_b = v.snap & SNAP_IS_B != 0;
            let len = if point { 0.0 } else { v.along[0] };
            let other = Vec2::from(view.rect_center) + view.turned(q + way_q * len) * view.scale;
            let (a, b) = if is_b { (other, p) } else { (p, other) };
            let (a, b) = egui_rounded(a, b, centre, ppp, quarter);
            let (shown, nominal) = if point {
                (off, Vec2::new(1.0, 0.0))
            } else {
                let dir = if is_b { -way_q } else { way_q };
                (view.turned(off), view.turned(rot90(dir)))
            };
            let k1 = shown.dot(nominal);
            let k2 = shown.dot(rot90(nominal));
            let n = rot90((b - a).normalized());
            let here = if is_b { b } else { a };
            let p = here + n * k1 + rot90(n) * k2;
            return Some(Pos2::new(p.x, p.y));
        }
    }
    let p = p + view.turned(off);
    Some(Pos2::new(p.x, p.y))
}

#[cfg(test)]
/// Where the card puts the drawing's point `p` on screen (for the tests).
#[cfg(test)]
pub fn screen_of(p: DVec2, view: &View) -> Pos2 {
    let hi = p.as_vec2();
    let lo = (p - hi.as_dvec2()).as_vec2();
    let v = Vertex {
        hi: hi.to_array(),
        lo: lo.to_array(),
        off: [0.0; 2],
        along: [0.0; 2],
        color: 0,
        min_scale: 0.0,
        dash: 0,
        snap: 0,
    };
    place(&v, view).unwrap()
}

#[cfg(test)]
/// How much of a dashed line's colour shows `along_px` points along it
/// (the shader's `coverage`): 1 in a dash, fading over a pixel past it, as
/// egui's soft caps. On a level or plumb line ([`DASH_ROUNDED`]) the fade
/// starts a quarter pixel inside the end: egui shrinks those dashes by a
/// quarter pixel at both ends and rounds them to pixel centres, so on
/// average a dash `d` long inks `d` plus half a pixel, as here.
pub fn coverage(along_px: f32, dash: u32, feathering: f32) -> f32 {
    if dash == 0 {
        return 1.0;
    }
    let d = (dash & 0xffff) as f32 / 16.0;
    let g = ((dash >> 16) & 0x7fff) as f32 / 16.0;
    let edge = if dash & DASH_ROUNDED != 0 { 0.75 } else { 1.0 };
    let period = d + g;
    let e = along_px - (along_px / period).floor() * period;
    let out = if e <= d {
        -e.min(d - e)
    } else {
        (e - d).min(period - e)
    };
    (edge - out / feathering).clamp(0.0, 1.0)
}

/// The shader: egui's, with the corners placed from the drawing.
pub const SHADER: &str = r#"
struct View {
    screen_size: vec2<f32>,
    center_hi: vec2<f32>,
    center_lo: vec2<f32>,
    rect_center: vec2<f32>,
    turn: vec2<f32>,
    scale: f32,
    pixels_per_point: f32,
    feathering: f32,
    dithering: u32,
    pad: vec2<u32>,
};
@group(0) @binding(0) var<uniform> view: View;

struct VertexIn {
    @location(0) hi: vec2<f32>,
    @location(1) lo: vec2<f32>,
    @location(2) off: vec2<f32>,
    @location(3) along: vec2<f32>,
    @location(4) color: u32,
    @location(5) min_scale: f32,
    @location(6) dash: u32,
    @location(7) snap: u32,
};

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) along_px: f32,
    @location(2) @interpolate(flat) dash: u32,
};

fn rot90(v: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(v.y, -v.x);
}

fn turned(v: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(view.turn.x * v.x - view.turn.y * v.y, view.turn.y * v.x + view.turn.x * v.y);
}

// Rust's rounding, half away from zero (WGSL's round goes to even)
fn rround(x: f32) -> f32 {
    return sign(x) * floor(abs(x) + 0.5);
}

fn to_pixel_center(x: f32) -> f32 {
    return (rround(x * view.pixels_per_point - 0.5) + 0.5) / view.pixels_per_point;
}

fn to_pixels(x: f32) -> f32 {
    return rround(x * view.pixels_per_point) / view.pixels_per_point;
}

fn center_on_pixels(x: f32, centre: bool) -> f32 {
    if (centre) {
        return to_pixel_center(x);
    }
    return to_pixels(x);
}

fn unpack_color(color: u32) -> vec4<f32> {
    return vec4<f32>(
        f32(color & 255u),
        f32((color >> 8u) & 255u),
        f32((color >> 16u) & 255u),
        f32((color >> 24u) & 255u),
    ) / 255.0;
}

@vertex
fn vs_main(v: VertexIn) -> VertexOut {
    var out: VertexOut;
    out.color = unpack_color(v.color);
    out.dash = v.dash;
    out.along_px = v.along.x * view.scale + v.along.y;
    if (view.scale < v.min_scale) {
        // left out at this scale: every corner of its triangles here
        out.position = vec4<f32>(2.0, 2.0, 0.0, 1.0);
        return out;
    }
    let rel = (v.hi - view.center_hi) + (v.lo - view.center_lo);
    let q = vec2<f32>(rel.x, -rel.y);
    var p = view.rect_center + turned(q) * view.scale;
    var off = v.off;
    if ((v.snap & 1u) != 0u) {
        let centre = (v.snap & 16u) != 0u;
        let point = (v.snap & 32u) != 0u;
        var way_q = vec2<f32>(0.0, 0.0);
        if (!point) {
            let k = (v.snap >> 1u) & 3u;
            way_q = vec2<f32>(1.0, 0.0);
            if (k == 1u) {
                way_q = vec2<f32>(-1.0, 0.0);
            } else if (k == 2u) {
                way_q = vec2<f32>(0.0, -1.0);
            } else if (k == 3u) {
                way_q = vec2<f32>(0.0, 1.0);
            }
        }
        let quarter = 0.25 * view.feathering;
        if ((v.snap & 8u) != 0u) {
            // a dashed line: kept on pixels across only
            let way = turned(way_q);
            if (abs(way.x) < 1e-3) {
                p.x = center_on_pixels(p.x, centre);
            } else if (abs(way.y) < 1e-3) {
                p.y = center_on_pixels(p.y, centre);
            }
            p = p + turned(off);
        } else {
            // both ends rounded as egui rounds a line segment, its normal
            // found again from them
            let is_b = (v.snap & 64u) != 0u;
            var len = v.along.x;
            if (point) {
                len = 0.0;
            }
            let other = view.rect_center + turned(q + way_q * len) * view.scale;
            var a = p;
            var b = other;
            if (is_b) {
                a = other;
                b = p;
            }
            if (a.x == b.x) {
                let x = center_on_pixels(a.x, centre);
                a.x = x;
                b.x = x;
                if (a.y < b.y) {
                    a.y = to_pixel_center(a.y + quarter);
                    b.y = to_pixel_center(b.y - quarter);
                } else {
                    a.y = to_pixel_center(a.y - quarter);
                    b.y = to_pixel_center(b.y + quarter);
                }
            }
            if (a.y == b.y) {
                let y = center_on_pixels(a.y, centre);
                a.y = y;
                b.y = y;
                if (a.x < b.x) {
                    a.x = to_pixel_center(a.x + quarter);
                    b.x = to_pixel_center(b.x - quarter);
                } else {
                    a.x = to_pixel_center(a.x - quarter);
                    b.x = to_pixel_center(b.x + quarter);
                }
            }
            var shown = off;
            var nominal = vec2<f32>(1.0, 0.0);
            if (!point) {
                var dir = way_q;
                if (is_b) {
                    dir = -way_q;
                }
                shown = turned(off);
                nominal = turned(rot90(dir));
            }
            let k1 = dot(shown, nominal);
            let k2 = dot(shown, rot90(nominal));
            let ab = b - a;
            var n = vec2<f32>(0.0, 0.0);
            if (length(ab) > 0.0) {
                n = rot90(ab / length(ab));
            }
            var here = a;
            if (is_b) {
                here = b;
            }
            p = here + n * k1 + rot90(n) * k2;
        }
    } else {
        p = p + turned(off);
    }
    out.position = vec4<f32>(
        2.0 * p.x / view.screen_size.x - 1.0,
        1.0 - 2.0 * p.y / view.screen_size.y,
        0.0,
        1.0,
    );
    return out;
}

fn coverage(along_px: f32, dash: u32) -> f32 {
    if (dash == 0u) {
        return 1.0;
    }
    let d = f32(dash & 65535u) / 16.0;
    let g = f32((dash >> 16u) & 32767u) / 16.0;
    var edge = 1.0;
    if ((dash & 0x80000000u) != 0u) {
        edge = 0.75;
    }
    let period = d + g;
    let e = along_px - floor(along_px / period) * period;
    var out = 0.0;
    if (e <= d) {
        out = -min(e, d - e);
    } else {
        out = min(e - d, period - e);
    }
    return clamp(edge - out / view.feathering, 0.0, 1.0);
}

// egui's dithering, so the plan's colours band as the rest
fn interleaved_gradient_noise(n: vec2<f32>) -> f32 {
    let f = 0.06711056 * n.x + 0.00583715 * n.y;
    return fract(52.9829189 * fract(f));
}

fn dither_interleaved(rgb: vec3<f32>, levels: f32, frag_coord: vec4<f32>) -> vec3<f32> {
    var noise = interleaved_gradient_noise(frag_coord.xy);
    noise = (noise - 0.5) * 0.95;
    return rgb + noise / (levels - 1.0);
}

fn linear_from_gamma_rgb(srgb: vec3<f32>) -> vec3<f32> {
    let cutoff = srgb < vec3<f32>(0.04045);
    let lower = srgb / vec3<f32>(12.92);
    let higher = pow((srgb + vec3<f32>(0.055)) / vec3<f32>(1.055), vec3<f32>(2.4));
    return select(higher, lower, cutoff);
}

fn shaded(in: VertexOut) -> vec4<f32> {
    var c = in.color * coverage(in.along_px, in.dash);
    if (view.dithering == 1u) {
        c = vec4<f32>(dither_interleaved(c.rgb, 256.0, in.position), c.a);
    }
    return c;
}

@fragment
fn fs_main_gamma_framebuffer(in: VertexOut) -> @location(0) vec4<f32> {
    return shaded(in);
}

@fragment
fn fs_main_linear_framebuffer(in: VertexOut) -> @location(0) vec4<f32> {
    let c = shaded(in);
    return vec4<f32>(linear_from_gamma_rgb(c.rgb), c.a);
}
"#;

// ---------------------------------------------------------------------------
// On the graphics card

/// A drawing's triangles as made once for the graphics card, and where
/// each of its items stands in them.
#[derive(Debug)]
pub struct Batch {
    /// Its own number, for the copy kept on the card.
    pub id: u64,
    pub geometry: Geometry,
}

static NEXT_BATCH: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

impl Batch {
    pub fn new(geometry: Geometry) -> Self {
        Self {
            id: NEXT_BATCH.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            geometry,
        }
    }
}

/// One draw call: indices of the kept batch or of the frame's own
/// geometry.
#[derive(Clone, Debug, PartialEq)]
pub struct Draw {
    pub dynamic: bool,
    pub indices: std::ops::Range<u32>,
}

/// What a pane asks the card to draw at one place in its drawing order.
pub struct PlanPaint {
    pub view: View,
    pub batch: Arc<Batch>,
    /// What changed since the batch was made (a command's preview), made
    /// for this frame.
    pub dynamic: Option<Arc<Geometry>>,
    pub draws: Vec<Draw>,
    /// The slot of the view's numbers, given in `prepare`.
    slot: std::sync::atomic::AtomicU32,
}

impl PlanPaint {
    pub fn new(
        view: View,
        batch: Arc<Batch>,
        dynamic: Option<Arc<Geometry>>,
        draws: Vec<Draw>,
    ) -> Self {
        #[cfg(test)]
        SEEN.with(|s| {
            s.borrow_mut().push(Seen {
                view,
                batch: batch.clone(),
                dynamic: dynamic.clone(),
                draws: draws.clone(),
            })
        });
        Self {
            view,
            batch,
            dynamic,
            draws,
            slot: Default::default(),
        }
    }
}

/// The uniform slots are this far apart (wgpu's widest alignment).
const SLOT: u64 = 256;

struct Resident {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    used: u64,
}

struct Growing {
    buffer: wgpu::Buffer,
    capacity: u64,
}

impl Growing {
    fn new(device: &wgpu::Device, label: &str, usage: wgpu::BufferUsages, capacity: u64) -> Self {
        Self {
            buffer: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: capacity,
                usage: usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            capacity,
        }
    }
}

/// The plan's resources on the card, kept in egui's callback resources.
pub struct Gpu {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    uniforms: Growing,
    bind: wgpu::BindGroup,
    /// This frame's views, in slot order (written again when the buffer
    /// grows).
    views: Vec<View>,
    batches: std::collections::HashMap<u64, Resident>,
    dyn_vertices: Growing,
    dyn_indices: Growing,
    /// This frame's dynamic geometries: (pointer, first vertex, first
    /// index), and the geometries (written again when a buffer grows).
    dyn_placed: Vec<(usize, u32, u32)>,
    dyn_kept: Vec<Arc<Geometry>>,
    frame: u64,
    in_frame: bool,
}

/// Bytes sent to the card by the plan in the last frames (for the
/// diagnostics and the benches): kept batches, per-frame geometry.
pub static SENT_BATCH: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static SENT_DYNAMIC: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    uniforms: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("plan view"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: uniforms,
                offset: 0,
                size: wgpu::BufferSize::new(std::mem::size_of::<View>() as u64),
            }),
        }],
    })
}

impl Gpu {
    /// The pipeline for egui's target: its format, one sample, no depth
    /// (eframe's defaults, which the app keeps).
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("plan"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("plan view"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(std::mem::size_of::<View>() as u64),
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("plan"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("plan"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x2, 1 => Float32x2, 2 => Float32x2, 3 => Float32x2,
                        4 => Uint32, 5 => Float32, 6 => Uint32, 7 => Uint32
                    ],
                })],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some(if format.is_srgb() {
                    "fs_main_linear_framebuffer"
                } else {
                    "fs_main_gamma_framebuffer"
                }),
                // egui's blending: premultiplied colours
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::OneMinusDstAlpha,
                            dst_factor: wgpu::BlendFactor::One,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        });
        let uniforms = Growing::new(device, "plan views", wgpu::BufferUsages::UNIFORM, 64 * SLOT);
        let bind = bind_group(device, &layout, &uniforms.buffer);
        let vsize = std::mem::size_of::<Vertex>() as u64;
        Self {
            pipeline,
            layout,
            bind,
            uniforms,
            views: vec![],
            batches: Default::default(),
            dyn_vertices: Growing::new(
                device,
                "plan frame vertices",
                wgpu::BufferUsages::VERTEX,
                4096 * vsize,
            ),
            dyn_indices: Growing::new(
                device,
                "plan frame indices",
                wgpu::BufferUsages::INDEX,
                3 * 4096 * 4,
            ),
            dyn_placed: vec![],
            dyn_kept: vec![],
            frame: 0,
            in_frame: false,
        }
    }

    /// The slot for `view` this frame, its numbers written.
    fn slot(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, view: View) -> u32 {
        let slot = self.views.len() as u64;
        self.views.push(view);
        if (slot + 1) * SLOT > self.uniforms.capacity {
            self.uniforms = Growing::new(
                device,
                "plan views",
                wgpu::BufferUsages::UNIFORM,
                (self.uniforms.capacity * 2).max((slot + 1) * SLOT),
            );
            self.bind = bind_group(device, &self.layout, &self.uniforms.buffer);
            for (i, v) in self.views.iter().enumerate() {
                queue.write_buffer(
                    &self.uniforms.buffer,
                    i as u64 * SLOT,
                    bytemuck::bytes_of(v),
                );
            }
        } else {
            queue.write_buffer(
                &self.uniforms.buffer,
                slot * SLOT,
                bytemuck::bytes_of(&view),
            );
        }
        slot as u32
    }

    fn resident(&mut self, device: &wgpu::Device, batch: &Batch) {
        let frame = self.frame;
        if let Some(r) = self.batches.get_mut(&batch.id) {
            r.used = frame;
            return;
        }
        let g = &batch.geometry;
        // never an empty buffer
        let verts: &[u8] = if g.vertices.is_empty() {
            &[0; std::mem::size_of::<Vertex>()]
        } else {
            bytemuck::cast_slice(&g.vertices)
        };
        let idx: &[u8] = if g.indices.is_empty() {
            &[0; 4]
        } else {
            bytemuck::cast_slice(&g.indices)
        };
        SENT_BATCH.fetch_add(
            (verts.len() + idx.len()) as u64,
            std::sync::atomic::Ordering::Relaxed,
        );
        let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("plan batch vertices"),
            contents: verts,
            usage: wgpu::BufferUsages::VERTEX,
        });
        let indices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("plan batch indices"),
            contents: idx,
            usage: wgpu::BufferUsages::INDEX,
        });
        self.batches.insert(
            batch.id,
            Resident {
                vertices,
                indices,
                used: frame,
            },
        );
    }

    fn write_dynamic(
        &self,
        queue: &wgpu::Queue,
        g: &Geometry,
        first_vertex: u32,
        first_index: u32,
    ) {
        let vsize = std::mem::size_of::<Vertex>() as u64;
        if !g.vertices.is_empty() {
            queue.write_buffer(
                &self.dyn_vertices.buffer,
                first_vertex as u64 * vsize,
                bytemuck::cast_slice(&g.vertices),
            );
        }
        if !g.indices.is_empty() {
            queue.write_buffer(
                &self.dyn_indices.buffer,
                first_index as u64 * 4,
                bytemuck::cast_slice(&g.indices),
            );
        }
    }

    /// `g` in this frame's dynamic buffers (once however many callbacks
    /// carry it): its first vertex and index there.
    fn dynamic(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        g: &Arc<Geometry>,
    ) -> (u32, u32) {
        let ptr = Arc::as_ptr(g) as usize;
        if let Some((_, v, i)) = self.dyn_placed.iter().find(|(p, _, _)| *p == ptr) {
            return (*v, *i);
        }
        let (v0, i0) = self.dyn_kept.last().map_or((0, 0), |_| {
            let (_, v, i) = *self.dyn_placed.last().unwrap();
            let last = self.dyn_kept.last().unwrap();
            (
                v + last.vertices.len() as u32,
                i + last.indices.len() as u32,
            )
        });
        let vsize = std::mem::size_of::<Vertex>() as u64;
        let need_v = (v0 as u64 + g.vertices.len() as u64) * vsize;
        let need_i = (i0 as u64 + g.indices.len() as u64) * 4;
        let mut grown = false;
        if need_v > self.dyn_vertices.capacity {
            self.dyn_vertices = Growing::new(
                device,
                "plan frame vertices",
                wgpu::BufferUsages::VERTEX,
                need_v.next_power_of_two(),
            );
            grown = true;
        }
        if need_i > self.dyn_indices.capacity {
            self.dyn_indices = Growing::new(
                device,
                "plan frame indices",
                wgpu::BufferUsages::INDEX,
                need_i.next_power_of_two(),
            );
            grown = true;
        }
        if grown {
            // the new buffers hold this frame's earlier ones too
            for (k, (_, v, i)) in self.dyn_placed.iter().enumerate() {
                self.write_dynamic(queue, &self.dyn_kept[k], *v, *i);
            }
        }
        self.write_dynamic(queue, g, v0, i0);
        SENT_DYNAMIC.fetch_add(
            (g.vertices.len() as u64 * vsize) + g.indices.len() as u64 * 4,
            std::sync::atomic::Ordering::Relaxed,
        );
        self.dyn_placed.push((ptr, v0, i0));
        self.dyn_kept.push(g.clone());
        (v0, i0)
    }

    /// After every callback's `prepare`: the next frame starts afresh;
    /// batches no pane drew for a while leave the card.
    fn end_prepare(&mut self) {
        if !self.in_frame {
            return;
        }
        self.in_frame = false;
        self.frame += 1;
        let frame = self.frame;
        self.batches.retain(|_, r| r.used + 120 > frame);
    }
}

impl egui_wgpu::CallbackTrait for PlanPaint {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        screen: &egui_wgpu::ScreenDescriptor,
        _encoder: &mut wgpu::CommandEncoder,
        resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(gpu) = resources.get_mut::<Gpu>() else {
            return vec![];
        };
        if !gpu.in_frame {
            gpu.in_frame = true;
            gpu.views.clear();
            gpu.dyn_placed.clear();
            gpu.dyn_kept.clear();
        }
        let mut view = self.view;
        view.screen_size = [
            screen.size_in_pixels[0] as f32 / screen.pixels_per_point,
            screen.size_in_pixels[1] as f32 / screen.pixels_per_point,
        ];
        let slot = gpu.slot(device, queue, view);
        self.slot.store(slot, std::sync::atomic::Ordering::Relaxed);
        gpu.resident(device, &self.batch);
        if let Some(d) = &self.dynamic {
            gpu.dynamic(device, queue, d);
        }
        vec![]
    }

    fn finish_prepare(
        &self,
        _device: &wgpu::Device,
        _queue: &wgpu::Queue,
        _encoder: &mut wgpu::CommandEncoder,
        resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if let Some(gpu) = resources.get_mut::<Gpu>() {
            gpu.end_prepare();
        }
        vec![]
    }

    fn paint(
        &self,
        info: egui::PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &egui_wgpu::CallbackResources,
    ) {
        let Some(gpu) = resources.get::<Gpu>() else {
            return;
        };
        let Some(batch) = gpu.batches.get(&self.batch.id) else {
            return;
        };
        let dynamic = self.dynamic.as_ref().and_then(|d| {
            let ptr = Arc::as_ptr(d) as usize;
            gpu.dyn_placed
                .iter()
                .find(|(p, _, _)| *p == ptr)
                .map(|(_, v, i)| (*v, *i))
        });
        // the whole window, as egui's own shader sees it (the scissor
        // stays the pane's)
        let [w, h] = info.screen_size_px;
        pass.set_viewport(0.0, 0.0, w as f32, h as f32, 0.0, 1.0);
        pass.set_pipeline(&gpu.pipeline);
        let slot = self.slot.load(std::sync::atomic::Ordering::Relaxed);
        pass.set_bind_group(0, &gpu.bind, &[slot * SLOT as u32]);
        let mut bound = None;
        for d in &self.draws {
            if d.indices.is_empty() {
                continue;
            }
            if d.dynamic {
                let Some((v0, i0)) = dynamic else {
                    continue;
                };
                if bound != Some(true) {
                    pass.set_vertex_buffer(0, gpu.dyn_vertices.buffer.slice(..));
                    pass.set_index_buffer(
                        gpu.dyn_indices.buffer.slice(..),
                        wgpu::IndexFormat::Uint32,
                    );
                    bound = Some(true);
                }
                pass.draw_indexed(i0 + d.indices.start..i0 + d.indices.end, v0 as i32, 0..1);
            } else {
                if bound != Some(false) {
                    pass.set_vertex_buffer(0, batch.vertices.slice(..));
                    pass.set_index_buffer(batch.indices.slice(..), wgpu::IndexFormat::Uint32);
                    bound = Some(false);
                }
                pass.draw_indexed(d.indices.clone(), 0, 0..1);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// A pane's drawing, kept

use creabim_geom::{section::Drawing, PlanItem};

/// Is P-7 B-5 on: the plan's linework and fills drawn by the graphics
/// card? Only where the card's pipeline was made (the app with wgpu; the
/// benches say so themselves), and while the switch in the diagnostics is
/// on (it is by default; off, the plan is drawn as before B-5).
pub fn enabled() -> bool {
    #[cfg(test)]
    if let Some(on) = TEST_ON.with(|t| t.get()) {
        return on;
    }
    AVAILABLE.load(std::sync::atomic::Ordering::Relaxed)
        && SWITCH.load(std::sync::atomic::Ordering::Relaxed)
}

#[cfg(test)]
thread_local! {
    /// In a test (which has no card), B-5 on or off for this thread only.
    pub static TEST_ON: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
    /// In a test, what the panes asked the card to draw, in order.
    pub static SEEN: std::cell::RefCell<Vec<Seen>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// What a [`PlanPaint`] was made with (for the tests).
#[cfg(test)]
#[derive(Clone)]
pub struct Seen {
    pub view: View,
    pub batch: Arc<Batch>,
    pub dynamic: Option<Arc<Geometry>>,
    pub draws: Vec<Draw>,
}

pub static AVAILABLE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub static SWITCH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Items this long or longer are drawn by egui: the card's numbers would
/// place their far ends a little off (a construction line across a site).
const LONGEST: f64 = 10_000.0;

/// The box round an item's linework (as the plan's culling sees it), or
/// `None` for one that has no fixed size (a room, a shade).
pub fn extent(item: &PlanItem) -> Option<(DVec2, DVec2)> {
    match item {
        PlanItem::Line { a, b, .. } => Some((a.min(*b), a.max(*b))),
        PlanItem::Arc { center, radius, .. } => Some((
            *center - DVec2::splat(*radius),
            *center + DVec2::splat(*radius),
        )),
        PlanItem::Polygon { points, .. }
        | PlanItem::Fill { points, .. }
        | PlanItem::Tint { points, .. } => {
            let first = points.first()?;
            Some(
                points
                    .iter()
                    .fold((*first, *first), |(l, h), p| (l.min(*p), h.max(*p))),
            )
        }
        _ => None,
    }
}

/// Does the card draw this item? Linework and fills (but guides, clipped
/// to the pane, and very long items); text, dimensions, tags, labels,
/// annotations and pictures are drawn by egui every frame.
pub fn on_card(item: &PlanItem) -> bool {
    use creabim_geom::plan::Pen;
    let kind = matches!(
        item,
        PlanItem::Fill { .. }
            | PlanItem::Polygon { .. }
            | PlanItem::Arc { .. }
            | PlanItem::Tint { .. }
            | PlanItem::Room { .. }
            | PlanItem::Shade { .. }
    ) || matches!(item, PlanItem::Line { pen, .. } if *pen != Pen::Guide);
    kind && extent(item).is_none_or(|(lo, hi)| (hi - lo).max_element() < LONGEST)
}

/// The scale under which the plan leaves an item out as a speck (under a
/// third of a pixel either way; one with no size is a point's mark).
pub fn speck_scale(item: &PlanItem) -> f32 {
    match extent(item) {
        Some((lo, hi)) => {
            let span = (hi - lo).max_element();
            if span == 0.0 {
                0.0
            } else {
                (0.35 / span) as f32
            }
        }
        None => 0.0,
    }
}

/// One step of a pane's drawing, in order: indices for the card (of the
/// kept batch or of the frame's own geometry), or an item drawn by egui.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Card(Draw),
    Screen(usize),
}

fn push_card(steps: &mut Vec<Step>, dynamic: bool, r: std::ops::Range<u32>) {
    if r.is_empty() {
        return;
    }
    if let Some(Step::Card(d)) = steps.last_mut() {
        if d.dynamic == dynamic && d.indices.end == r.start {
            d.indices.end = r.end;
            return;
        }
    }
    steps.push(Step::Card(Draw {
        dynamic,
        indices: r,
    }));
}

/// How an item is drawn by the pane (selected, ghosted, X-ray, the view's
/// overrides): sets the geometry's opacity and inks the item.
pub type Look<'a> = dyn FnMut(&mut Geometry, &PlanItem) + 'a;

/// A pane's drawing as kept for the card: the items it was made from and
/// each one's place in it.
pub struct PaneBatch {
    /// What the look of the items depends on besides the items themselves
    /// (selection, overrides, dark paper, the screen's scale…).
    pub key: u64,
    source: Option<Arc<Drawing>>,
    items: Vec<PlanItem>,
    /// Each item's range in the geometry, for those on the card.
    slots: Vec<Option<u32>>,
    steps: Vec<Step>,
    pub batch: Arc<Batch>,
    /// The drawing last matched against this one (not the same), and in
    /// how many frames in a row: a drawing that has settled is kept anew.
    last: (usize, u32),
}

fn ink_one(g: &mut Geometry, item: &PlanItem, look: &mut Look) {
    g.begin();
    g.opacity = 1.0;
    g.min_scale = speck_scale(item);
    look(g, item);
}

impl PaneBatch {
    /// The drawing `items` made into triangles for the card.
    pub fn build(
        items: &[PlanItem],
        source: Option<Arc<Drawing>>,
        key: u64,
        pixels_per_point: f32,
        dark: bool,
        look: &mut Look,
    ) -> Self {
        let mut g = Geometry::new(pixels_per_point, dark);
        let mut slots = Vec::with_capacity(items.len());
        let mut steps = vec![];
        for item in items {
            if on_card(item) {
                ink_one(&mut g, item, look);
                slots.push(Some(g.items.len() as u32 - 1));
            } else {
                slots.push(None);
            }
        }
        g.finish();
        for (i, s) in slots.iter().enumerate() {
            match s {
                Some(k) => push_card(&mut steps, false, g.items[*k as usize].clone()),
                None => steps.push(Step::Screen(i)),
            }
        }
        crate::diag::count("plan card: drawing kept anew");
        Self {
            key,
            source,
            items: items.to_vec(),
            slots,
            steps,
            batch: Arc::new(Batch::new(g)),
            last: (0, 0),
        }
    }

    /// Is this the drawing kept (the same one, or equal to it)?
    fn is_of(&self, source: &Option<Arc<Drawing>>) -> bool {
        matches!((&self.source, source), (Some(a), Some(b)) if Arc::ptr_eq(a, b))
    }

    /// The steps to draw `items` this frame: the kept triangles for the
    /// items unchanged, triangles made now for the others (a command's
    /// preview), egui's for text and the like. When most of the drawing
    /// changed, or a changed drawing has stayed so, it is kept anew.
    pub fn steps(
        &mut self,
        items: &[PlanItem],
        source: Option<Arc<Drawing>>,
        pixels_per_point: f32,
        dark: bool,
        look: &mut Look,
    ) -> (Vec<Step>, Option<Arc<Geometry>>) {
        if self.is_of(&source) {
            return (self.steps.clone(), None);
        }
        let mut dynamic = Geometry::new(pixels_per_point, dark);
        let mut steps = vec![];
        let old = &self.items;
        let mut i = 0;
        let mut changed = 0usize;
        const AHEAD: usize = 48;
        for (j, item) in items.iter().enumerate() {
            let mut matched = None;
            if i < old.len() && old[i] == *item {
                matched = Some(i);
            } else if let Some(k) = (1..=AHEAD).find(|k| i + k < old.len() && old[i + k] == *item) {
                // items dropped from the kept drawing
                matched = Some(i + k);
            } else if i < old.len() && items[j + 1..].iter().take(AHEAD).any(|n| *n == old[i]) {
                // an item added: the kept one comes later
            } else if i < old.len() {
                // an item changed in its place
                i += 1;
            }
            match matched {
                Some(m) => {
                    i = m + 1;
                    match self.slots[m] {
                        Some(k) => {
                            let r = self.batch.geometry.items[k as usize].clone();
                            push_card(&mut steps, false, r);
                        }
                        None => steps.push(Step::Screen(j)),
                    }
                }
                None if on_card(item) => {
                    changed += 1;
                    ink_one(&mut dynamic, item, look);
                    dynamic.finish();
                    let r = dynamic.items.last().unwrap().clone();
                    push_card(&mut steps, true, r);
                }
                None => steps.push(Step::Screen(j)),
            }
        }
        let ptr = source.as_ref().map_or(0, |s| Arc::as_ptr(s) as usize);
        self.last = if ptr != 0 && self.last.0 == ptr {
            (ptr, self.last.1 + 1)
        } else {
            (ptr, 1)
        };
        // much changed, or a changed drawing seen again: kept anew
        // (a drawing given without its shared copy can't be told again:
        // kept at once)
        if changed > 256.max(items.len() / 4) || (changed > 0 && (self.last.1 >= 2 || ptr == 0)) {
            *self = Self::build(items, source, self.key, pixels_per_point, dark, look);
            return (self.steps.clone(), None);
        }
        if changed == 0 && source.is_some() {
            // the same drawing in a new copy: nothing to make
            crate::diag::count("plan card: same drawing, new copy");
        } else if changed > 0 {
            crate::diag::count("plan card: items made for the frame");
        }
        let dynamic = (!dynamic.indices.is_empty()).then(|| Arc::new(dynamic));
        (steps, dynamic)
    }
}

#[cfg(test)]
#[path = "plangpu_tests.rs"]
mod tests;
