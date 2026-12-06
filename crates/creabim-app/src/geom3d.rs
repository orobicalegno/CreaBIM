//! P-7 B-4 (docs/prestazioni/p7-piano.md, 3.5 and B-4): what the 3D view
//! sends to the graphics card, item by item of the scene, so that while a
//! command or a grip changes some elements only their items are made and
//! sent again:
//! - [`piece`] is what one scene item adds to the buffers (its triangles,
//!   its edges, what shows through everything), as the whole view makes
//!   it;
//! - [`assemble`] puts every item's piece one after the other, as the
//!   whole view always did, and tells where each element's pieces stand
//!   ([`Run3`]);
//! - [`Patch3`] holds the pieces of the elements made again; with
//!   [`segments`] the view draws the buffers already on the card up to an
//!   element made again, its new pieces, the buffers on from after it, and
//!   so on: the same triangles and lines, in the same order, as buffers
//!   made whole from the scene (checked by the tests: [`flatten`]).

use std::collections::HashSet;
use std::ops::Range;

use creabim_core::{ElementId, Model};
use creabim_geom::scene::SceneItem;
use glam::{DVec3, Vec3};

use crate::render3d::{RenderMode, Vertex};

/// How the items are drawn: the settings of the view when the buffers
/// are made.
pub(crate) struct Look<'a> {
    pub model: &'a Model,
    pub mode: RenderMode,
    pub xray: bool,
    pub edge_colour: [f32; 3],
    /// The interaction colour of the selection.
    pub highlight: [f32; 3],
    /// A type shown in the model: its instances lit as if selected.
    pub spot: &'a [ElementId],
    /// The rest see-through.
    pub ghost: bool,
}

/// What one scene item adds to the buffers: its vertices, the triangles
/// drawn opaque and see-through (indices from its own first vertex), its
/// edges drawn with the model and those drawn over everything (pairs of
/// vertices).
#[derive(Clone, Debug, Default)]
pub(crate) struct Piece {
    pub vertices: Vec<Vertex>,
    pub opaque: Vec<u32>,
    pub glass: Vec<u32>,
    pub lines: Vec<Vertex>,
    pub top: Vec<Vertex>,
}

pub(crate) fn line_vertex(pos: [f32; 3], color: [f32; 3]) -> Vertex {
    Vertex {
        pos,
        normal: [0.0, 0.0, 1.0],
        color,
        surface: crate::render3d::PLAIN,
    }
}

fn push_edge(out: &mut Vec<Vertex>, a: DVec3, b: DVec3, c: [f32; 3]) {
    out.push(line_vertex(a.as_vec3().to_array(), c));
    out.push(line_vertex(b.as_vec3().to_array(), c));
}

/// The piece of `item`; `joint` tells which of its edges are joints with
/// a like face of another item (left out in the model styles).
pub(crate) fn piece(look: &Look, item: &SceneItem, joint: &dyn Fn(DVec3, DVec3) -> bool) -> Piece {
    let mut out = Piece::default();
    let highlight = look.highlight;
    let tint = |c: [f32; 3]| {
        [0, 1, 2].map(|k| {
            c[k] * (1.0 - crate::app::SELECTION_TINT) + highlight[k] * crate::app::SELECTION_TINT
        })
    };
    let selected = look.spot.contains(&item.id);
    // X-ray: what holds others turns see-through with its edges drawn;
    // the framing that sits in it stays solid
    let xrayed = !selected
        && (look.ghost
            || look.xray
                && !look
                    .model
                    .get(item.id)
                    .is_some_and(|e| crate::app::is_framing(&e.kind)));
    if item.ghost {
        // cutters show as their outline only
        let c = if selected {
            highlight
        } else {
            [0.35, 0.45, 0.75]
        };
        let to = if selected {
            &mut out.top
        } else {
            &mut out.lines
        };
        for &(a, b) in crate::snaps::feature_edges_cached(&item.mesh).iter() {
            push_edge(to, a, b, c);
        }
        return out;
    }
    // a selected element is outlined whatever the shading shows;
    // wireframe draws every wire, X-ray or not
    let wire = look.mode == RenderMode::Wireframe;
    if (look.mode.edges() || selected) && (!xrayed || wire) {
        let c = if selected {
            highlight
        } else {
            look.edge_colour
        };
        for &(a, b) in crate::snaps::feature_edges_cached(&item.mesh).iter() {
            if !selected && joint(a, b) {
                continue;
            }
            push_edge(&mut out.lines, a, b, c);
        }
    }
    let maquette = look.mode == RenderMode::Maquette;
    let wood = maquette && creabim_geom::scene::is_wood(look.model, item);
    if wire {
        return out;
    }
    let plain = match look.mode {
        RenderMode::HiddenLine => [0.97, 0.97, 0.96],
        // white card, the glass a darker grey-blue
        RenderMode::WhiteModel if item.surface[2] < 0.999 => [0.42, 0.47, 0.52],
        RenderMode::WhiteModel => [0.93, 0.93, 0.92],
        RenderMode::Maquette if item.surface[2] < 0.999 => [0.58, 0.64, 0.68],
        RenderMode::Maquette if wood => item.color,
        RenderMode::Maquette => [0.98, 0.98, 0.975],
        _ => item.color,
    };
    let color = if selected { tint(plain) } else { plain };
    // a selected element keeps its own surface (glass stays glass)
    let surface = if xrayed {
        [
            item.surface[0],
            item.surface[1],
            crate::app::XRAY_OPACITY.min(item.surface[2]),
        ]
    } else {
        item.surface
    };
    // the maquette's wood takes its grain (a mark the shader reads)
    let surface = if wood {
        [surface[0], -1.0, surface[2]]
    } else {
        surface
    };
    if xrayed {
        for &(a, b) in crate::snaps::feature_edges_cached(&item.mesh).iter() {
            push_edge(&mut out.lines, a, b, crate::app::XRAY_EDGE);
        }
    }
    out.vertices = item
        .mesh
        .positions
        .iter()
        .zip(&item.mesh.normals)
        .map(|(p, n)| Vertex {
            pos: *p,
            normal: *n,
            color,
            surface,
        })
        .collect();
    if surface[2] < 0.999 {
        out.glass = item.mesh.indices.clone();
    } else {
        out.opaque = item.mesh.indices.clone();
    }
    out
}

/// Where one element's pieces stand in the buffers made whole: its items
/// in the scene, and its part of each buffer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Run3 {
    pub id: ElementId,
    pub items: Range<usize>,
    pub vertices: Range<u32>,
    pub opaque: Range<u32>,
    pub glass: Range<u32>,
    pub lines: Range<u32>,
    pub top: Range<u32>,
    /// The box of what its opaque triangles reach.
    pub bounds: Option<(Vec3, Vec3)>,
}

/// The buffers of a whole scene, and where each element's part is.
#[derive(Clone, Debug, Default)]
pub(crate) struct Built3d {
    pub vertices: Vec<Vertex>,
    pub opaque: Vec<u32>,
    pub glass: Vec<u32>,
    /// The edges of the items (the view adds its own lines before and
    /// after them: the crop boxes' cuts, the grid).
    pub lines: Vec<Vertex>,
    pub top: Vec<Vertex>,
    pub runs: Vec<Run3>,
}

fn bounds_of(vertices: &[Vertex], indices: &[u32]) -> Option<(Vec3, Vec3)> {
    let mut it = indices
        .iter()
        .map(|i| Vec3::from(vertices[*i as usize].pos));
    let first = it.next()?;
    Some(it.fold((first, first), |(lo, hi), p| (lo.min(p), hi.max(p))))
}

/// Each element's pieces one after the other into buffers, element
/// after element.
fn put(groups: Vec<(ElementId, usize, Vec<Piece>)>) -> Built3d {
    let mut out = Built3d::default();
    for (id, first, pieces) in groups {
        let at = (
            out.vertices.len() as u32,
            out.opaque.len() as u32,
            out.glass.len() as u32,
            out.lines.len() as u32,
            out.top.len() as u32,
        );
        let n = pieces.len();
        for p in pieces {
            let base = out.vertices.len() as u32;
            out.vertices.extend(p.vertices);
            out.opaque.extend(p.opaque.iter().map(|i| i + base));
            out.glass.extend(p.glass.iter().map(|i| i + base));
            out.lines.extend(p.lines);
            out.top.extend(p.top);
        }
        let opaque = at.1..out.opaque.len() as u32;
        let bounds = bounds_of(&out.vertices, &out.opaque[opaque.start as usize..]);
        out.runs.push(Run3 {
            id,
            items: first..first + n,
            vertices: at.0..out.vertices.len() as u32,
            opaque,
            glass: at.2..out.glass.len() as u32,
            lines: at.3..out.lines.len() as u32,
            top: at.4..out.top.len() as u32,
            bounds,
        });
    }
    out
}

/// The buffers of the whole scene `items`; `joints` (the model styles
/// without joints) finds the joints of each item among all of them.
pub(crate) fn assemble(
    look: &Look,
    items: &[SceneItem],
    joints: Option<&creabim_geom::flush::FlushIndex>,
) -> Built3d {
    let mut groups: Vec<(ElementId, usize, Vec<Piece>)> = vec![];
    for (index, item) in items.iter().enumerate() {
        let p = piece(look, item, &|a, b| {
            joints.is_some_and(|j| j.is_joint(index, a, b))
        });
        match groups.last_mut() {
            Some((id, _, pieces)) if *id == item.id => pieces.push(p),
            _ => groups.push((item.id, index, vec![p])),
        }
    }
    put(groups)
}

/// The pieces of the elements made again while a command runs, in the
/// order they stand in the scene, each in place of the run `at` of the
/// buffers made whole.
#[derive(Clone, Debug, Default)]
pub(crate) struct Patch3 {
    pub built: Built3d,
    /// For each of `built.runs`, the index of the run it replaces.
    pub at: Vec<usize>,
}

/// The pieces of the elements made again: `again`, each the run of the
/// buffers made whole it replaces, its element and its items now (perhaps none), in
/// the order of the scene. `scene` is the scene as it stands now (with
/// them in it): with `joints` (the model styles without joints), an
/// edge is a joint with what touches it, looked for among its items
/// near them.
pub(crate) fn patch(
    look: &Look,
    scene: &[SceneItem],
    again: &[(usize, ElementId, Vec<SceneItem>)],
    joints: bool,
) -> Patch3 {
    let items: Vec<&SceneItem> = again.iter().flat_map(|(_, _, v)| v.iter()).collect();
    let index = joints.then(|| {
        let mut near: Vec<SceneItem> = items.iter().map(|i| (*i).clone()).collect();
        let boxes: Vec<(Vec3, Vec3)> = items
            .iter()
            .filter_map(|i| i.mesh.bounds())
            .map(|(lo, hi)| (lo - Vec3::splat(0.05), hi + Vec3::splat(0.05)))
            .collect();
        let ids: HashSet<ElementId> = items.iter().map(|i| i.id).collect();
        near.extend(
            scene
                .iter()
                .filter(|i| !ids.contains(&i.id))
                .filter(|i| {
                    i.mesh.bounds().is_some_and(|(lo, hi)| {
                        boxes
                            .iter()
                            .any(|(a, b)| lo.cmple(*b).all() && a.cmple(hi).all())
                    })
                })
                .cloned(),
        );
        creabim_geom::flush::FlushIndex::new(&near)
    });
    let mut k = 0;
    let mut groups = vec![];
    let mut at = vec![];
    for (run, id, now) in again {
        let pieces: Vec<Piece> = now
            .iter()
            .map(|item| {
                let me = k;
                k += 1;
                piece(look, item, &|a, b| {
                    index.as_ref().is_some_and(|j| j.is_joint(me, a, b))
                })
            })
            .collect();
        groups.push((*id, 0, pieces));
        at.push(*run);
    }
    Patch3 {
        built: put(groups),
        at,
    }
}

/// A stretch of a buffer to draw: of the buffers made whole, or of the
/// patch's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Seg {
    Whole(Range<u32>),
    Patch(Range<u32>),
}

/// The stretches to draw of one buffer, `len` long when made whole, its
/// part of each run given by `of`: up to each run made again, the patch's
/// part for it, and on.
pub(crate) fn segments(
    runs: &[Run3],
    patch: &Patch3,
    len: u32,
    of: impl Fn(&Run3) -> Range<u32>,
) -> Vec<Seg> {
    let mut out = vec![];
    let mut k = 0;
    for (new, at) in patch.built.runs.iter().zip(&patch.at) {
        let old = of(&runs[*at]);
        if old.start > k {
            out.push(Seg::Whole(k..old.start));
        }
        let new = of(new);
        if !new.is_empty() {
            out.push(Seg::Patch(new));
        }
        k = old.end;
    }
    if len > k {
        out.push(Seg::Whole(k..len));
    }
    out
}

/// The box of the opaque triangles drawn: of the runs not made again and
/// of the patch's.
pub(crate) fn patched_bounds(runs: &[Run3], patch: &Patch3) -> Option<(Vec3, Vec3)> {
    let again: HashSet<usize> = patch.at.iter().copied().collect();
    runs.iter()
        .enumerate()
        .filter(|(k, _)| !again.contains(k))
        .map(|(_, r)| r.bounds)
        .chain(patch.built.runs.iter().map(|r| r.bounds))
        .flatten()
        .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
}

/// What the stretches `segs` draw, one vertex after the other (indexed
/// buffers: each index's vertex), for the tests: the same as buffers made
/// whole draw.
#[cfg(test)]
pub(crate) fn flatten(
    segs: &[Seg],
    whole: (&[Vertex], Option<&[u32]>),
    patch: (&[Vertex], Option<&[u32]>),
) -> Vec<Vertex> {
    let take = |(v, ix): (&[Vertex], Option<&[u32]>), r: &Range<u32>| -> Vec<Vertex> {
        match ix {
            Some(ix) => ix[r.start as usize..r.end as usize]
                .iter()
                .map(|i| v[*i as usize])
                .collect(),
            None => v[r.start as usize..r.end as usize].to_vec(),
        }
    };
    segs.iter()
        .flat_map(|s| match s {
            Seg::Whole(r) => take(whole, r),
            Seg::Patch(r) => take(patch, r),
        })
        .collect()
}
