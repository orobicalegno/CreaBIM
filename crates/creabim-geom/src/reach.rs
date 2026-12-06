//! P-7 B-0 (docs/prestazioni/p7-piano.md, 2.2 and B-0 point 4): which
//! elements of a plan can draw differently when some elements of the
//! model change. Called *T* in the plan: the elements changed (*M*, with
//! what follows them) and those that depend on them (*D*). Every element
//! outside *T* draws exactly as before, so its lines can be kept from the
//! drawing already made (the "fondo").
//!
//! Checked by a test of B-0 (every element outside *T* has the same
//! drawing with and without the change), and generous on purpose: when in
//! doubt an element is in *T*. B-3 draws *T* again with what is near it
//! ([`drawn_reach`], used by `crate::recompose`); its tests found that the
//! neighbours' neighbours belong in *T* too (see there).

use std::collections::{BTreeSet, HashSet};

use creabim_core::{Element, ElementId, Model};
use glam::DVec2;

use crate::section::Drawing;

/// How far around what changes a neighbour is looked for, in metres: walls
/// that meet trim each other at their faces, a little beyond the box of
/// their axis and thickness.
pub const NEIGHBOUR_MARGIN: f64 = 0.05;

/// *T* for the plan `fondo` (the drawing of `before`) when `before`
/// becomes `after`:
/// - the elements that differ between the two models (moved, added,
///   taken away, or changed by following: walls stretched to stay joined);
/// - what references them, directly or through others, in either model
///   (doors and windows in a moved wall, associated dimensions, tags);
/// - the elements whose mark changes (marks are numbered by position or
///   order: one wall moved can number every window again) and their tags;
/// - the neighbours: elements drawn in `fondo` within
///   [`NEIGHBOUR_MARGIN`] of where a changed element (not what only
///   references it) is drawn, or of
///   where it stands before or after (walls trimmed at a join, the rooms
///   the walls bound, slabs and roofs cut with them), with what references
///   them;
/// - every element with a label, tag or note the plan places clear of the
///   rest (one moved can move the others in turn).
pub fn reach(before: &Model, after: &Model, fondo: &Drawing) -> BTreeSet<ElementId> {
    let mut t = drawn_reach(
        before,
        after,
        fondo,
        &changed(before, after),
        &creabim_core::marks::marks(before),
        &creabim_core::marks::marks(after),
    );
    // labels, tags and notes are placed one after the other, each clear
    // of those placed before it (crate::declutter): one moved can move
    // the next, and so on across the plan. Every movable one is in T
    // (B-3 places them again over the whole drawing; when in doubt, T is
    // larger)
    let labels: Vec<ElementId> = fondo
        .items
        .iter()
        .filter(|i| crate::declutter::text_box(i, 1.0).is_some_and(|(_, movable)| movable))
        .map(|i| i.id())
        .collect();
    for id in labels {
        add_with_dependents(before, after, id, &mut t);
    }
    t
}

/// [`reach`] up to the labels, tags and notes placed clear of the rest
/// (P-7 B-3: they are placed by the passes over the whole drawing, run
/// again after the elements of *T* are drawn again): the elements
/// `changed` (see [`changed`]), what hangs on them, the elements whose
/// mark changes from `m0` (the marks of `before`) to `m1` (of `after`),
/// the neighbours, with what hangs on them.
pub fn drawn_reach(
    before: &Model,
    after: &Model,
    fondo: &Drawing,
    changed: &BTreeSet<ElementId>,
    m0: &std::collections::HashMap<ElementId, String>,
    m1: &std::collections::HashMap<ElementId, String>,
) -> BTreeSet<ElementId> {
    let mut t: BTreeSet<ElementId> = BTreeSet::new();
    for id in changed {
        add_with_dependents(before, after, *id, &mut t);
    }
    // marks numbered by position (clockwise round a level) or by order:
    // an element moved or added can number others again, anywhere
    let renumbered: Vec<ElementId> = m0
        .keys()
        .chain(m1.keys())
        .filter(|id| m0.get(*id) != m1.get(*id))
        .copied()
        .collect();
    for id in renumbered {
        add_with_dependents(before, after, id, &mut t);
    }
    // where what changes is drawn, and stands, before and after (what
    // only references it, a room or a dimension, trims nothing around it)
    let mut region: Vec<(DVec2, DVec2)> = fondo
        .items
        .iter()
        .filter(|i| changed.contains(&i.id()))
        .filter_map(|i| i.bounds())
        .collect();
    for id in changed {
        for m in [before, after] {
            if let Some(e) = m.get(*id) {
                region.extend(footprint(m, e));
            }
        }
    }
    let grown: Vec<(DVec2, DVec2)> = region
        .iter()
        .map(|(lo, hi)| {
            (
                *lo - DVec2::splat(NEIGHBOUR_MARGIN),
                *hi + DVec2::splat(NEIGHBOUR_MARGIN),
            )
        })
        .collect();
    let near: BTreeSet<ElementId> = fondo
        .items
        .iter()
        .filter(|i| !t.contains(&i.id()))
        .filter(|i| {
            i.bounds().is_some_and(|(lo, hi)| {
                grown
                    .iter()
                    .any(|(a, b)| lo.x <= b.x && a.x <= hi.x && lo.y <= b.y && a.y <= hi.y)
            })
        })
        .map(|i| i.id())
        .collect();
    // P-7 B-3: the neighbours' own neighbours. A neighbour cut or trimmed
    // otherwise (the wall whose window moved, a wall the moved one was
    // joined to) splits the lines between the layers of what is joined
    // to it at points worked out anew, which can differ in the last
    // digit (found by recompose's tests: a window moved in the west wall
    // of the house changed the layer lines of the south wall at their
    // corner). What only stands there (a room, a dimension) cuts nothing
    // and is not looked round.
    let ring: Vec<(DVec2, DVec2)> = near
        .iter()
        .filter_map(|id| before.get(*id).and_then(|e| footprint(before, e)))
        .map(|(lo, hi)| {
            (
                lo - DVec2::splat(NEIGHBOUR_MARGIN),
                hi + DVec2::splat(NEIGHBOUR_MARGIN),
            )
        })
        .collect();
    for id in near {
        add_with_dependents(before, after, id, &mut t);
    }
    let next: BTreeSet<ElementId> = fondo
        .items
        .iter()
        .filter(|i| !t.contains(&i.id()))
        .filter(|i| {
            i.bounds().is_some_and(|(lo, hi)| {
                ring.iter()
                    .any(|(a, b)| lo.x <= b.x && a.x <= hi.x && lo.y <= b.y && a.y <= hi.y)
            })
        })
        .map(|i| i.id())
        .collect();
    for id in next {
        add_with_dependents(before, after, id, &mut t);
    }
    t
}

/// The elements that are not the same in `before` and `after`: changed,
/// added or taken away.
pub fn changed(before: &Model, after: &Model) -> BTreeSet<ElementId> {
    let mut out: BTreeSet<ElementId> = after
        .iter()
        .filter(|e| before.get(e.id) != Some(*e))
        .map(|e| e.id)
        .collect();
    out.extend(
        before
            .iter()
            .filter(|e| after.get(e.id).is_none())
            .map(|e| e.id),
    );
    out
}

/// `id` and every element that references it, directly or through
/// others, in either model.
fn add_with_dependents(before: &Model, after: &Model, id: ElementId, t: &mut BTreeSet<ElementId>) {
    let mut todo = vec![id];
    let mut seen: HashSet<ElementId> = HashSet::new();
    while let Some(id) = todo.pop() {
        if !seen.insert(id) {
            continue;
        }
        t.insert(id);
        for m in [before, after] {
            if m.get(id).is_some() {
                todo.extend(m.dependents(id));
            }
        }
    }
}

/// The box an element stands in, seen from above, when the model can
/// say (walls, slabs, roofs, parts, the site).
pub fn footprint(model: &Model, e: &Element) -> Option<(DVec2, DVec2)> {
    let (lo, hi) = creabim_core::parts::element_bounds(model, e)?;
    Some((lo.truncate(), hi.truncate()))
}
