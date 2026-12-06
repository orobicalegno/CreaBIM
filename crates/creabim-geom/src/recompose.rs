//! P-7 B-2 and B-3 (docs/prestazioni/p7-piano.md, 3.2, B-2 and B-3): a
//! plan's drawing while a command or a grip moves some elements, made
//! from the drawing of the project as it was (the *fondo*, drawn once when
//! the command starts) instead of drawing the whole plan again at every
//! frame:
//! - the elements the change touches (*T*): B-2, lines, shapes, sketches
//!   and notes nothing hangs on, only what changed; B-3, anything else
//!   (walls, openings, rooms, dimensions, tags…) with what hangs on it,
//!   the elements numbered again, the neighbours and theirs (see
//!   [`crate::reach::drawn_reach`]);
//! - those elements are drawn again, with the same functions as the whole
//!   plan, from a copy of the model holding them, what is not drawn
//!   (levels, materials, types, styles...) and, B-3, what stands within
//!   [`CONTEXT_MARGIN`] of them (what a wall is joined to, the walls round
//!   a room), with the whole project's marks; and put where they stood in
//!   the fondo, run by run;
//! - drawn so as the project was, they must give the items of the fondo:
//!   then that copy holds all they are drawn from;
//! - the passes over the whole drawing (labels placed clear of the lines,
//!   dimensions broken round them, the drawing style) run again over it.
//!
//! The drawing is then the one the whole plan would give, item for item,
//! in the same order (checked by the tests of equivalence, P-7 E1; a
//! room's outline may start at another corner, as the whole plan's own
//! does from one drawing to the next). Whenever that cannot be told for
//! sure, [`Fondo::compose`] gives `Err` and the whole plan is drawn as
//! before (M3).

use std::collections::{BTreeSet, HashMap, HashSet};

use creabim_core::{ElementId, ElementKind, Model};
use glam::DVec2;

use crate::plan::PlanItem;
use crate::section::Drawing;

/// The drawing of a view as the project was when a command started,
/// before the passes over the whole drawing (see
/// [`crate::section::view_drawing_pre`]), with where each element's items
/// stand in it.
pub struct Fondo {
    view: ElementId,
    xray: bool,
    /// The drawing revision of the model it was drawn from.
    revision: u64,
    pre: Drawing,
    /// Where each element's items are in `pre`, in order.
    at: HashMap<ElementId, Vec<usize>>,
    /// The sets of elements drawn again already looked at: whether, drawn
    /// with their context (see [`Fondo::context`]) and what is not drawn,
    /// they draw as in `pre`; and that context, as it was.
    alone: HashMap<Vec<ElementId>, Option<std::rc::Rc<Checked>>>,
    /// The marks of the model the fondo was drawn from (B-3).
    marks: Option<std::rc::Rc<creabim_core::marks::Given>>,
    /// The sets of elements changed whose *T* was found to be most of the
    /// drawing (B-3): drawn whole at once for the rest of the command,
    /// without working *T* out again (in a small project, *T* of a wall
    /// is most of it at every frame, and working it out cost a frame
    /// 4 ms more than the whole plan alone: measured in the starter
    /// house).
    most: HashSet<Vec<ElementId>>,
}

/// What the check of a set of elements drawn again found (see
/// [`Fondo::compose`]): what they are drawn with, and where each of their
/// runs stands in the fondo.
struct Checked {
    context: HashSet<ElementId>,
    /// Where the items of the elements stand in the fondo, in order.
    places: Vec<usize>,
    /// Where their runs stand, when each is in one piece there.
    runs: Option<Vec<(ElementId, std::ops::Range<usize>)>>,
}

/// The runs of the elements `t` in `items`: each the items of one of them
/// one after the other, with nothing else between.
fn runs(items: &[PlanItem], t: &BTreeSet<ElementId>) -> Vec<std::ops::Range<usize>> {
    let mut out: Vec<std::ops::Range<usize>> = vec![];
    for (k, it) in items.iter().enumerate() {
        if !t.contains(&it.id()) {
            continue;
        }
        match out.last_mut() {
            Some(r) if r.end == k && items[r.start].id() == it.id() => r.end = k + 1,
            _ => out.push(k..k + 1),
        }
    }
    out
}

/// How far round the elements drawn again (*T*) the elements they are
/// drawn with are taken, in metres (P-7 B-3): what a wall is joined to,
/// the walls round a room, what stands on a slab's edge. Generous on
/// purpose: what is taken and need not be costs a little time, what is
/// needed and not taken makes the check of the fondo fail (and the whole
/// plan is drawn).
pub const CONTEXT_MARGIN: f64 = 1.0;

static LOCAL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// P-7 B-3: whether walls, openings, rooms, dimensions and the rest of
/// the BIM elements are drawn again with what is near them (on by
/// default); off, they draw the whole plan as in B-2 (the switch of the
/// diagnostics panel, for comparison).
pub fn local() -> bool {
    if let Some(on) = TEST_LOCAL.with(|c| c.get()) {
        return on;
    }
    LOCAL.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn set_local(on: bool) {
    LOCAL.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// A test's own choice for [`local`] on its thread (tests run side by
/// side); `None` leaves it to the switch.
pub fn set_local_here(on: Option<bool>) {
    TEST_LOCAL.with(|c| c.set(on));
}

thread_local! {
    static TEST_LOCAL: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// Why [`Fondo::compose`] drew nothing (for the diagnostics and the
/// tests): the whole plan is drawn instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whole {
    /// An element taken away, or added but not as the last of the model
    /// and drafting (a copy of a wall that follows the pointer).
    AddedOrGone,
    /// Something hangs on what changed (a door in a moved wall, a
    /// dimension, a tag).
    Dependents,
    /// A mark numbered by position changed.
    Marks,
    /// Something drawn near what changed may be drawn otherwise with it
    /// (a wall trimmed, a room).
    Neighbours,
    /// What changed does not draw alone as it does with the rest.
    NotAlone,
    /// What changed draws a different number or kind of items now.
    Shape,
    /// Most of the drawing changed: drawn whole, it is as quick.
    Most,
    /// The view cannot be drawn so (not a plan, shadows cast).
    View,
}

impl Whole {
    /// The name of the diagnostics' section that counts it.
    pub fn section(self) -> &'static str {
        match self {
            Whole::AddedOrGone => "plan: whole (added or gone)",
            Whole::Dependents => "plan: whole (dependents)",
            Whole::Marks => "plan: whole (marks)",
            Whole::Neighbours => "plan: whole (neighbours)",
            Whole::NotAlone => "plan: whole (not alone)",
            Whole::Shape => "plan: whole (shape)",
            Whole::Most => "plan: whole (most of it)",
            Whole::View => "plan: whole (view)",
        }
    }
}

impl Fondo {
    /// The fondo of `view` drawn from `model` (the project as confirmed).
    pub fn new(model: &Model, view: ElementId, xray: bool) -> Option<Self> {
        let pre = crate::section::view_drawing_pre(model, view, xray)?;
        let mut at: HashMap<ElementId, Vec<usize>> = HashMap::new();
        for (i, it) in pre.items.iter().enumerate() {
            at.entry(it.id()).or_default().push(i);
        }
        Some(Self {
            view,
            xray,
            revision: model.drawing_revision(),
            pre,
            at,
            alone: HashMap::new(),
            marks: None,
            most: HashSet::new(),
        })
    }

    /// Whether this fondo was drawn from a model at drawing revision
    /// `revision`.
    pub fn is_from(&self, revision: u64) -> bool {
        self.revision == revision
    }

    /// The drawing of the view for `after`, `before` being the model the
    /// fondo was drawn from: see the module. `Err` when it cannot be told
    /// that it would be the whole plan's.
    pub fn compose(&mut self, before: &Model, after: &Model) -> Result<Drawing, Whole> {
        if !composable(after, self.view) {
            return Err(Whole::View);
        }
        let changed = crate::reach::changed(before, after);
        if changed.iter().any(|id| after.get(*id).is_none()) {
            return Err(Whole::AddedOrGone);
        }
        // added (the copies a command shows): only drafting and notes, the
        // last of the model, which a plan draws last, in the model's order
        // (its annotations come last): their items go at the end
        let added: BTreeSet<ElementId> = changed
            .iter()
            .filter(|id| before.get(**id).is_none())
            .copied()
            .collect();
        if added.iter().any(|id| {
            !on_its_own(after, *id)
                || matches!(
                    after.get(*id).map(|e| &e.kind),
                    Some(ElementKind::Sketch(_))
                )
                || after.order_of(*id).is_none_or(|k| k < before.len())
        }) {
            return Err(Whole::AddedOrGone);
        }
        // most of the plan drawn again, and the passes over it: as long as
        // the whole plan, with the checks on top (measured: 10,000 lines
        // of 10,000, 155 ms a frame against 139); looked at first, before
        // the checks
        let drawn_there: usize = changed
            .iter()
            .map(|id| self.at.get(id).map_or(0, Vec::len))
            .sum();
        if drawn_there * 2 > self.pre.items.len() {
            return Err(Whole::Most);
        }
        // B-2: lines, shapes, sketches and notes that nothing hangs on are
        // drawn again alone; B-3: anything else with what is near it
        let on_their_own = changed.iter().all(|id| on_its_own(after, *id))
            && [before, after].iter().all(|m| {
                changed
                    .iter()
                    .all(|id| m.dependents(*id).iter().all(|d| changed.contains(d)))
            });
        if on_their_own {
            return self.compose_set(before, after, &changed, &added, None);
        }
        let changed_key: Vec<ElementId> = changed.iter().copied().collect();
        if local() && self.most.contains(&changed_key) {
            return Err(Whole::Most);
        }
        if !local() {
            // as B-2: what is clear of the rest drawn again alone
            if let Some(why) = self.why_whole(before, after, &changed) {
                return Err(why);
            }
            return self.compose_set(before, after, &changed, &added, None);
        }
        // the marks, numbered by place across the project: the elements
        // numbered again are drawn again, and every part is drawn with
        // the whole project's marks
        let m0 = self
            .marks
            .get_or_insert_with(|| std::rc::Rc::new(creabim_core::marks::Given::of(before)))
            .clone();
        let m1 = std::rc::Rc::new(creabim_core::marks::Given::of(after));
        let t =
            crate::reach::drawn_reach(before, after, &self.pre, &changed, m0.marks(), m1.marks());
        if t.iter().any(|id| after.get(*id).is_none()) {
            return Err(Whole::AddedOrGone);
        }
        let drawn_there: usize = t.iter().map(|id| self.at.get(id).map_or(0, Vec::len)).sum();
        if drawn_there * 2 > self.pre.items.len() {
            self.most.insert(changed_key);
            return Err(Whole::Most);
        }
        self.compose_set(before, after, &t, &added, Some((m0, m1)))
    }

    /// With B-3 off (its switch), as B-2: why the elements `changed`
    /// (not all on their own) cannot be drawn again alone, if they cannot.
    fn why_whole(
        &self,
        before: &Model,
        after: &Model,
        changed: &BTreeSet<ElementId>,
    ) -> Option<Whole> {
        for m in [before, after] {
            for id in changed {
                if m.dependents(*id).iter().any(|d| !changed.contains(d)) {
                    return Some(Whole::Dependents);
                }
            }
        }
        // marks numbered by position: one element moved can number
        // others again, anywhere
        let (m0, m1) = (
            creabim_core::marks::marks(before),
            creabim_core::marks::marks(after),
        );
        if m0.len() != m1.len() || m0.iter().any(|(id, m)| m1.get(id) != Some(m)) {
            return Some(Whole::Marks);
        }
        self.near(before, after, changed)
            .then_some(Whole::Neighbours)
    }

    /// The drawing with the elements `t` drawn again (`added` of them new,
    /// put at the end), with the marks given (`None`: drawn alone, B-2).
    ///
    /// The items of an element stand in the drawing in runs (its cut,
    /// its lines, its label… each among those of the other elements in
    /// the same pass). Each run of `t` in the fondo is put back with the
    /// run drawn now, however many items it holds, where the drawing of
    /// `t` with its context shows the same runs in the same order as it
    /// did before; else the whole plan is drawn ([`Whole::Shape`]).
    fn compose_set(
        &mut self,
        before: &Model,
        after: &Model,
        t: &BTreeSet<ElementId>,
        added: &BTreeSet<ElementId>,
        marks: Option<(
            std::rc::Rc<creabim_core::marks::Given>,
            std::rc::Rc<creabim_core::marks::Given>,
        )>,
    ) -> Result<Drawing, Whole> {
        // where what is drawn again stands in the fondo, in order
        let was_there: BTreeSet<ElementId> = t.difference(added).copied().collect();
        let key: Vec<ElementId> = was_there.iter().copied().collect();
        let local = marks.is_some();
        // drawn as it was, with its context, it must draw as in the
        // fondo: then that context (and what is not drawn) is all it is
        // drawn from; and its runs, each in one piece of the fondo
        let checked = match self.alone.get(&key) {
            Some(c) => c.clone(),
            None => {
                let context = if local {
                    self.context(before, &was_there)
                } else {
                    HashSet::new()
                };
                let c = self
                    .drawn_with(
                        before,
                        &was_there,
                        &context,
                        marks.as_ref().map(|m| m.0.clone()),
                    )
                    .and_then(|was| {
                        let places = self.places(&was_there);
                        let mine: Vec<&PlanItem> = was
                            .iter()
                            .filter(|it| was_there.contains(&it.id()))
                            .collect();
                        let ok = mine.len() == places.len()
                            && mine
                                .iter()
                                .zip(&places)
                                .all(|(a, i)| same(a, &self.pre.items[*i]));
                        ok.then(|| {
                            std::rc::Rc::new(Checked {
                                context,
                                runs: self.runs_in_fondo(&was, &was_there, &places),
                                places,
                            })
                        })
                    });
                self.alone.insert(key, c.clone());
                c
            }
        };
        let Some(checked) = checked else {
            return Err(Whole::NotAlone);
        };
        let mut context = std::borrow::Cow::Borrowed(&checked.context);
        if local {
            // and what is near where it is now
            let near = self.context(after, t);
            if !near.is_subset(&context) {
                context.to_mut().extend(near);
            }
        }
        let now = self
            .drawn_with(after, t, &context, marks.map(|m| m.1))
            .ok_or(Whole::NotAlone)?;
        let new: Vec<PlanItem> = now
            .iter()
            .filter(|it| added.contains(&it.id()))
            .cloned()
            .collect();
        let now: Vec<PlanItem> = now
            .into_iter()
            .filter(|it| !added.contains(&it.id()))
            .collect();
        let mine: Vec<&PlanItem> = now
            .iter()
            .filter(|it| was_there.contains(&it.id()))
            .collect();
        let places = &checked.places;
        let mut items;
        if mine.len() == places.len()
            && mine.iter().zip(places).all(|(a, i)| {
                let b = &self.pre.items[*i];
                a.id() == b.id() && std::mem::discriminant(*a) == std::mem::discriminant(b)
            })
        {
            // as many items of each kind, each in its place (B-2)
            items = self.pre.items.clone();
            for (it, i) in mine.into_iter().zip(places) {
                items[*i] = it.clone();
            }
        } else {
            // runs grown or shrunk, each in place of the one it was
            let Some(there) = &checked.runs else {
                return Err(Whole::Shape);
            };
            let runs = runs(&now, &was_there);
            if runs.len() != there.len()
                || runs
                    .iter()
                    .zip(there)
                    .any(|(a, b)| now[a.start].id() != b.0)
            {
                return Err(Whole::Shape);
            }
            items = Vec::with_capacity(self.pre.items.len() + new.len());
            let mut k = 0;
            for (run, (_, at)) in runs.iter().zip(there) {
                items.extend_from_slice(&self.pre.items[k..at.start]);
                items.extend_from_slice(&now[run.clone()]);
                k = at.end;
            }
            items.extend_from_slice(&self.pre.items[k..]);
        }
        items.extend(new);
        crate::section::view_drawing_finish(after, self.view, self.xray, Drawing { items })
            .ok_or(Whole::View)
    }

    /// Where the items of the elements `t` stand in the fondo, in order.
    fn places(&self, t: &BTreeSet<ElementId>) -> Vec<usize> {
        let mut places: Vec<usize> = t
            .iter()
            .flat_map(|id| self.at.get(id).into_iter().flatten().copied())
            .collect();
        places.sort_unstable();
        places
    }

    /// For the drawing `was` of the elements `t` with their context as the
    /// project was (its items those of the fondo at `places`, checked):
    /// where each run of `t` (see [`runs`]) stands in the fondo, in order,
    /// when each is in one piece there; else `None`.
    fn runs_in_fondo(
        &self,
        was: &[PlanItem],
        t: &BTreeSet<ElementId>,
        places: &[usize],
    ) -> Option<Vec<(ElementId, std::ops::Range<usize>)>> {
        let mut out = vec![];
        let mut k = 0;
        for run in runs(was, t) {
            let at = places.get(k..k + run.len())?;
            // in one piece, and the same items
            if at.windows(2).any(|w| w[1] != w[0] + 1)
                || !was[run.clone()]
                    .iter()
                    .zip(at)
                    .all(|(a, i)| same(a, &self.pre.items[*i]))
            {
                return None;
            }
            out.push((was[run.start].id(), at[0]..at[0] + run.len()));
            k += run.len();
        }
        (k == places.len()).then_some(out)
    }

    /// What the elements `t` are drawn with in `model` (B-3): the elements
    /// drawn in the fondo within [`CONTEXT_MARGIN`] of where `t` is drawn
    /// in it, or stands in `model`.
    fn context(&self, model: &Model, t: &BTreeSet<ElementId>) -> HashSet<ElementId> {
        let mut region: Vec<(DVec2, DVec2)> = t
            .iter()
            .flat_map(|id| self.at.get(id).into_iter().flatten())
            .filter_map(|i| self.pre.items[*i].bounds())
            .collect();
        for id in t {
            if let Some(e) = model.get(*id) {
                region.extend(crate::reach::footprint(model, e));
            }
        }
        let grow = DVec2::splat(CONTEXT_MARGIN);
        let region: Vec<(DVec2, DVec2)> =
            region.iter().map(|(a, b)| (*a - grow, *b + grow)).collect();
        self.pre
            .items
            .iter()
            .filter(|it| {
                it.bounds().is_some_and(|(lo, hi)| {
                    region
                        .iter()
                        .any(|(a, b)| lo.x <= b.x && a.x <= hi.x && lo.y <= b.y && a.y <= hi.y)
                })
            })
            .map(|it| it.id())
            .filter(|id| !t.contains(id))
            .collect()
    }

    /// The drawing of the elements `t` in `model` with `context`, what is
    /// not drawn in the fondo and what nothing draws (the items of all of
    /// them, in order); with the whole project's `marks` when given.
    fn drawn_with(
        &self,
        model: &Model,
        t: &BTreeSet<ElementId>,
        context: &HashSet<ElementId>,
        marks: Option<std::rc::Rc<creabim_core::marks::Given>>,
    ) -> Option<Vec<PlanItem>> {
        let sub = model.subset(|e| {
            t.contains(&e.id)
                || context.contains(&e.id)
                || !self.at.contains_key(&e.id)
                || kept_always(&e.kind)
        });
        let draw = || crate::section::view_drawing_pre(&sub, self.view, self.xray);
        let d = match marks {
            Some(m) => creabim_core::marks::with_given(m, draw),
            None => draw(),
        }?;
        Some(d.items)
    }

    /// Is anything drawn in the fondo (not on its own) near where
    /// `changed` is drawn, or stands before or after (as
    /// [`crate::reach::reach`] finds its neighbours)?
    fn near(&self, before: &Model, after: &Model, changed: &BTreeSet<ElementId>) -> bool {
        let mut region: Vec<(DVec2, DVec2)> = changed
            .iter()
            .flat_map(|id| self.at.get(id).into_iter().flatten())
            .filter_map(|i| self.pre.items[*i].bounds())
            .collect();
        for id in changed {
            for m in [before, after] {
                if let Some(e) = m.get(*id) {
                    if let Some((lo, hi)) = creabim_core::parts::element_bounds(m, e) {
                        region.push((lo.truncate(), hi.truncate()));
                    }
                }
            }
        }
        let grow = DVec2::splat(crate::reach::NEIGHBOUR_MARGIN);
        let region: Vec<(DVec2, DVec2)> =
            region.iter().map(|(a, b)| (*a - grow, *b + grow)).collect();
        self.pre.items.iter().any(|it| {
            let id = it.id();
            if changed.contains(&id) || on_its_own(before, id) {
                return false;
            }
            it.bounds().is_some_and(|(lo, hi)| {
                region
                    .iter()
                    .any(|(a, b)| lo.x <= b.x && a.x <= hi.x && lo.y <= b.y && a.y <= hi.y)
            })
        })
    }
}

/// Whether `a` and `b` draw the same: equal, but for where a room's
/// outline starts (the walk round a room's walls starts at a corner of a
/// set of edges kept without order, so the whole plan itself starts it at
/// any corner from one drawing to the next: the equivalence tests compare
/// rooms from their lowest corner, P-7 E1).
fn same(a: &PlanItem, b: &PlanItem) -> bool {
    match (a, b) {
        (
            PlanItem::Room {
                id: ia,
                points: pa,
                rgb: ra,
            },
            PlanItem::Room {
                id: ib,
                points: pb,
                rgb: rb,
            },
        ) => {
            ia == ib
                && ra == rb
                && pa.len() == pb.len()
                && (pa.is_empty()
                    || (0..pb.len()).any(|k| {
                        pa.iter()
                            .zip(pb.iter().cycle().skip(k))
                            .all(|(p, q)| p == q)
                    }))
        }
        _ => a == b,
    }
}

/// Can `view` be drawn from a fondo: a plan, seen at its cut (not from
/// above, which hides what is under the roofs), with no shadows cast
/// (they fall on what is near).
pub fn composable(model: &Model, view: ElementId) -> bool {
    let Some(ElementKind::View(v)) = model.get(view).map(|e| &e.kind) else {
        return false;
    };
    let resolved = creabim_core::styles::resolved(model, v);
    let v = resolved.as_ref();
    matches!(v.kind, creabim_core::ViewKind::Plan { .. })
        && v.callout.is_none()
        && !v.graphics.range.from_above
        && v.look.cues.shadows_for(v.style, true).is_none()
        && v.look.cues.occlusion_for(v.style) <= 0.0
}

/// Drawn from itself only, and drawing nothing else otherwise: lines and
/// shapes of drafting, sketches, notes (a note is placed clear of the
/// rest by the passes over the whole drawing, run again).
fn on_its_own(model: &Model, id: ElementId) -> bool {
    matches!(
        model.get(id).map(|e| &e.kind),
        Some(ElementKind::Detail(_) | ElementKind::Sketch(_) | ElementKind::Note(_))
    )
}

/// What a drawing is drawn with though it may have items of its own: kept
/// in the copy of the model a few elements are drawn alone from.
fn kept_always(kind: &ElementKind) -> bool {
    matches!(
        kind,
        ElementKind::Level(_)
            | ElementKind::View(_)
            | ElementKind::Sheet(_)
            | ElementKind::Material(_)
            | ElementKind::TextStyle(_)
            | ElementKind::Cut(_)
            | ElementKind::Assembly(_)
            | ElementKind::Units(_)
            | ElementKind::Project(_)
            | ElementKind::MarkRules(_)
            | ElementKind::StylePack(_)
            | ElementKind::CropBox(_)
            | ElementKind::ElementType(_)
            | ElementKind::Join(_)
            | ElementKind::DraftLayers(_)
            | ElementKind::Symbol(_)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use creabim_core::{DetailItem, DetailKind, Document, DraftShape, Element, Transaction};

    fn plans(m: &Model) -> Vec<ElementId> {
        m.iter()
            .filter(|e| matches!(e.kind, ElementKind::View(_)) && composable(m, e.id))
            .map(|e| e.id)
            .collect()
    }

    /// A drawing with each room's outline starting at its lowest corner:
    /// rooms are found in no set order, so the same outline can start at
    /// any corner (as `plan_canon` in the app's benches).
    fn canon(d: &Drawing) -> Vec<PlanItem> {
        d.items
            .iter()
            .cloned()
            .map(|mut i| {
                if let PlanItem::Room { points, .. } = &mut i {
                    if let Some(k) = (0..points.len()).min_by(|&a, &b| {
                        let (p, q) = (points[a], points[b]);
                        p.x.total_cmp(&q.x).then(p.y.total_cmp(&q.y))
                    }) {
                        points.rotate_left(k);
                    }
                }
                i
            })
            .collect()
    }

    fn line(view: ElementId, a: DVec2, z: DVec2) -> Element {
        Element::new(
            "Line",
            ElementKind::Detail(DetailItem::new(
                view,
                DetailKind::draft(DraftShape::Line),
                vec![a, z],
            )),
        )
    }

    /// The drawing split in two (the fondo, then the passes over it) is
    /// the whole drawing, for every view of the sample projects.
    #[test]
    fn pre_then_finish_is_the_whole_drawing() {
        for m in [
            creabim_core::starter::starter_house(),
            creabim_core::sample::sample_house(),
        ] {
            let views: Vec<ElementId> = m
                .iter()
                .filter(|e| matches!(e.kind, ElementKind::View(_)))
                .map(|e| e.id)
                .collect();
            assert!(!views.is_empty());
            for v in views {
                let plan = composable(&m, v);
                for xray in [false, true] {
                    let whole = crate::section::view_drawing_with(&m, v, xray);
                    let split = crate::section::view_drawing_pre(&m, v, xray)
                        .and_then(|d| crate::section::view_drawing_finish(&m, v, xray, d));
                    if plan {
                        assert!(
                            whole.as_ref().map(canon) == split.as_ref().map(canon),
                            "view {v:?}, xray {xray}"
                        );
                    } else {
                        // sections and 3D views are not drawn the same
                        // twice already (hidden lines found in no set
                        // order): as many items
                        let n = |d: &Option<Drawing>| d.as_ref().map(|d| d.items.len());
                        assert_eq!(n(&whole), n(&split), "view {v:?}, xray {xray}");
                        break;
                    }
                }
            }
        }
    }

    /// A line moved over the house, and a line added: made from the
    /// fondo, the drawing is the whole plan's, item for item.
    #[test]
    fn a_line_moved_or_added_is_the_whole_plan() {
        let mut doc = Document::from_model(creabim_core::starter::starter_house());
        let views = plans(doc.model());
        assert!(!views.is_empty(), "the house has plans drawn so");
        let v = views[0];
        let l = line(v, DVec2::new(1.0, 1.0), DVec2::new(3.0, 2.0));
        let id = l.id;
        doc.commit(Transaction::new("line").insert(l)).unwrap();
        let before = doc.model().clone();
        let mut fondo = Fondo::new(&before, v, false).unwrap();
        for (k, d) in [(0.4, 0.0), (2.0, 1.5), (-3.0, 0.7)]
            .into_iter()
            .enumerate()
        {
            let e = before.get(id).unwrap().clone();
            let mut moved = e.clone();
            if let ElementKind::Detail(dt) = &mut moved.kind {
                for p in &mut dt.points {
                    *p += DVec2::new(d.0, d.1);
                }
            }
            let mut tx = Transaction::new("move").replace(e, moved);
            if k == 2 {
                tx = tx.insert(line(v, DVec2::new(5.0, 5.0), DVec2::new(6.0, 4.0)));
            }
            let mut d2 = Document::from_model(before.clone());
            d2.commit(tx).unwrap();
            let after = d2.model();
            let made = fondo.compose(&before, after);
            assert!(
                made.as_ref().ok().map(canon)
                    == crate::section::view_drawing_with(after, v, false)
                        .as_ref()
                        .map(canon),
                "move {k}: {:?}",
                made.err()
            );
        }
    }

    /// P-7 B-3: a wall of the house moved (its doors and windows with it,
    /// the rooms round it, the walls it was joined to): made from the
    /// fondo, the drawing is the whole plan's. In the small house what it
    /// reaches is most of the plan, which is drawn whole (in a large
    /// project it is drawn again with what is near it: see the tests of
    /// B-3 in the app). Until B-3 this test said only "the whole plan is
    /// drawn": changed on purpose with B-3; with B-3 off, it still is.
    #[test]
    fn a_wall_moved_draws_the_whole_plan() {
        let before = creabim_core::starter::starter_house();
        let v = plans(&before)[0];
        let wall = before
            .iter()
            .find(|e| matches!(e.kind, ElementKind::Wall(_)) && !before.dependents(e.id).is_empty())
            .unwrap()
            .clone();
        let mut moved = wall.clone();
        if let ElementKind::Wall(w) = &mut moved.kind {
            w.start.y += 0.3;
            w.end.y += 0.3;
        }
        let mut doc = Document::from_model(before.clone());
        doc.commit(Transaction::new("move").replace(wall, moved))
            .unwrap();
        let whole = crate::section::view_drawing_with(doc.model(), v, false).unwrap();
        let mut fondo = Fondo::new(&before, v, false).unwrap();
        match fondo.compose(&before, doc.model()) {
            Ok(d) => assert!(
                canon(&d) == canon(&whole),
                "made from the fondo, the whole plan"
            ),
            Err(why) => assert_eq!(why, Whole::Most),
        }
        TEST_LOCAL.with(|c| c.set(Some(false)));
        let mut fondo = Fondo::new(&before, v, false).unwrap();
        let off = fondo.compose(&before, doc.model());
        TEST_LOCAL.with(|c| c.set(None));
        assert!(off.is_err(), "B-3 off: the whole plan, as in B-2");
    }

    /// The elements of `model` drawn in plan `v` that `test` takes, each
    /// moved by `by` as the command Move moves it, alone: whenever the
    /// drawing is made from the fondo, it is the whole plan's (P-7 E1).
    /// How many were made from the fondo, of how many.
    fn each_moved(
        model: &Model,
        v: ElementId,
        by: glam::DVec3,
        test: impl Fn(&ElementKind) -> bool,
    ) -> (usize, usize, Vec<Whole>) {
        let mut fondo = Fondo::new(model, v, false).unwrap();
        let drawn: BTreeSet<ElementId> = fondo.at.keys().copied().collect();
        let (mut made, mut tried, mut whys) = (0, 0, vec![]);
        for e in model
            .iter()
            .filter(|e| drawn.contains(&e.id) && test(&e.kind))
        {
            let xf = creabim_core::transform::Xform::Move(by);
            let Some(moved) = creabim_core::transform::transformed(model, e, &xf) else {
                continue;
            };
            let mut doc = Document::from_model(model.clone());
            if doc
                .commit(Transaction::new("move").replace(e.clone(), moved))
                .is_err()
            {
                continue;
            }
            tried += 1;
            let after = doc.model();
            match fondo.compose(model, after) {
                Ok(d) => {
                    let whole = crate::section::view_drawing_with(after, v, false).unwrap();
                    let (a, b) = (canon(&d), canon(&whole));
                    assert!(
                        a == b,
                        "{} ({:?}) moved: made from the fondo, not the whole plan: {}",
                        e.name,
                        std::mem::discriminant(&e.kind),
                        first_difference(&a, &b)
                    );
                    made += 1;
                }
                Err(why) => whys.push(why),
            }
        }
        (made, tried, whys)
    }

    fn first_difference(a: &[PlanItem], b: &[PlanItem]) -> String {
        if a.len() != b.len() {
            return format!("{} items against {}", a.len(), b.len());
        }
        a.iter()
            .zip(b)
            .enumerate()
            .find(|(_, (x, y))| x != y)
            .map(|(k, (x, y))| format!("item {k}: {x:?}\n  against {y:?}"))
            .unwrap_or_default()
    }

    /// P-7 B-3, E1: every wall, opening, room, column, beam, slab, stair,
    /// railing, object and annotation of the house and of the layered house
    /// moved on its own: made from the fondo, the drawing is the whole
    /// plan's; and most of them are made from the fondo.
    #[test]
    fn every_bim_element_moved_draws_the_whole_plan() {
        for (name, model) in [
            ("house", creabim_core::starter::starter_house()),
            ("layered", creabim_core::sample::layered_house()),
        ] {
            for v in plans(&model) {
                for by in [
                    glam::DVec3::new(0.3, -0.2, 0.0),
                    glam::DVec3::new(-1.7, 0.9, 0.0),
                ] {
                    let (made, tried, whys) = each_moved(&model, v, by, |k| {
                        !matches!(
                            k,
                            ElementKind::Detail(_) | ElementKind::Sketch(_) | ElementKind::Note(_)
                        )
                    });
                    eprintln!("{name}, plan {v:?}, by {by:?}: {made} of {tried} made from the fondo; whole: {whys:?}");
                    assert!(tried > 0);
                }
            }
        }
    }

    /// A dimension kept on a sketched circle: moving the circle moves the
    /// dimension, which the move does not change. The drawing is still the
    /// whole plan's (inverse proof of the check of what hangs on what
    /// changed).
    #[test]
    fn a_dimension_on_a_moved_sketch_follows_it() {
        use creabim_core::{Dimension, HostPoint, Sketch, Workplane};
        let mut doc = Document::from_model(creabim_core::starter::starter_house());
        let v = plans(doc.model())[0];
        let Some(ElementKind::View(view)) = doc.model().get(v).map(|e| e.kind.clone()) else {
            unreachable!()
        };
        let creabim_core::ViewKind::Plan { level, .. } = view.kind else {
            unreachable!()
        };
        let z = doc.model().level(level).map_or(0.0, |l| l.elevation);
        let circle = Element::new(
            "Circle",
            ElementKind::Sketch(Sketch::circle(
                Some(level),
                Workplane::ground(z),
                DVec2::new(2.0, -4.0),
                0.5,
            )),
        );
        let cid = circle.id;
        doc.commit(Transaction::new("circle").insert(circle))
            .unwrap();
        let a = crate::annotate::attach(doc.model(), &view, Some(cid), DVec2::new(2.5, -4.0));
        assert!(a.host == Some(cid), "the dimension is kept on the circle");
        let dim = Element::new(
            "Dim",
            ElementKind::Dimension(Dimension::linear(
                v,
                a,
                HostPoint::free(DVec2::new(6.0, -4.0)),
                0.6,
            )),
        );
        doc.commit(Transaction::new("dim").insert(dim)).unwrap();
        let before = doc.model().clone();
        let mut fondo = Fondo::new(&before, v, false).unwrap();
        let e = before.get(cid).unwrap().clone();
        // as the command Move moves it
        let xf = creabim_core::transform::Xform::Move(glam::DVec3::new(0.0, -1.0, 0.0));
        let moved = creabim_core::transform::transformed(&before, &e, &xf).unwrap();
        let mut d2 = Document::from_model(before.clone());
        d2.commit(Transaction::new("move").replace(e, moved))
            .unwrap();
        let after = d2.model();
        let whole = crate::section::view_drawing_with(after, v, false);
        assert!(
            whole.as_ref().map(canon)
                != crate::section::view_drawing_with(&before, v, false)
                    .as_ref()
                    .map(canon),
            "the move changes the plan"
        );
        match fondo.compose(&before, after) {
            Ok(d) => assert!(
                Some(canon(&d)) == whole.as_ref().map(canon),
                "made from the fondo"
            ),
            Err(why) => assert_eq!(why, Whole::Dependents),
        }
    }

    /// A fondo is used only for the project it was drawn from: when what
    /// colours the lines (a drafting layer, not drawn itself) is not as it
    /// was, a line drawn again would not draw as in the fondo, and the
    /// other lines of the layer would keep the old colour. The check of
    /// what changed drawn alone as it was finds it (inverse proof of that
    /// check: the app draws a new fondo at each drawing revision).
    #[test]
    fn a_fondo_of_another_project_is_not_used() {
        use creabim_core::{DraftLayer, DraftLayers, LineType};
        let mut doc = Document::from_model(creabim_core::starter::starter_house());
        let v = plans(doc.model())[0];
        let layers = |rgb: [u8; 3]| DraftLayers {
            layers: vec![DraftLayer {
                name: "Axes".into(),
                color: Some(rgb),
                linetype: LineType::Continuous,
                hidden: false,
                parent: None,
                locked: false,
                pen: None,
            }],
        };
        let old = doc
            .model()
            .iter()
            .find(|e| matches!(e.kind, ElementKind::DraftLayers(_)))
            .cloned();
        let mut tx = Transaction::new("layers");
        let lid = match old {
            Some(e) => {
                let mut n = e.clone();
                n.kind = ElementKind::DraftLayers(layers([200, 0, 0]));
                tx = tx.replace(e.clone(), n);
                e.id
            }
            None => {
                let e = Element::new("Layers", ElementKind::DraftLayers(layers([200, 0, 0])));
                let id = e.id;
                tx = tx.insert(e);
                id
            }
        };
        let mut on_axes = |a: DVec2, z: DVec2| {
            let mut l = line(v, a, z);
            if let ElementKind::Detail(d) = &mut l.kind {
                d.layer = Some("Axes".into());
            }
            let id = l.id;
            tx = std::mem::replace(&mut tx, Transaction::new("x")).insert(l);
            id
        };
        let first = on_axes(DVec2::new(1.0, 1.0), DVec2::new(3.0, 2.0));
        on_axes(DVec2::new(1.0, 3.0), DVec2::new(3.0, 4.0));
        doc.commit(tx).unwrap();
        let drawn_from = doc.model().clone();
        let mut fondo = Fondo::new(&drawn_from, v, false).unwrap();
        // the layer blue now
        let e = drawn_from.get(lid).unwrap().clone();
        let mut blue = e.clone();
        blue.kind = ElementKind::DraftLayers(layers([0, 0, 200]));
        doc.commit(Transaction::new("blue").replace(e, blue))
            .unwrap();
        let before = doc.model().clone();
        let e = before.get(first).unwrap().clone();
        let xf = creabim_core::transform::Xform::Move(glam::DVec3::new(0.5, 0.0, 0.0));
        let moved = creabim_core::transform::transformed(&before, &e, &xf).unwrap();
        doc.commit(Transaction::new("move").replace(e, moved))
            .unwrap();
        let after = doc.model();
        let whole = crate::section::view_drawing_with(after, v, false);
        match fondo.compose(&before, after) {
            Ok(d) => assert!(
                Some(canon(&d)) == whole.as_ref().map(canon),
                "made from the fondo"
            ),
            Err(why) => assert_eq!(why, Whole::NotAlone),
        }
    }
    /// BIM too: a column standing clear of the rest, moved, is drawn
    /// again alone into the fondo, and the drawing is the whole plan's.
    #[test]
    fn a_column_clear_of_the_rest_is_drawn_again_alone() {
        use creabim_core::{Column, Profile};
        let mut doc = Document::from_model(creabim_core::starter::starter_house());
        let v = plans(doc.model())[0];
        let Some(ElementKind::View(view)) = doc.model().get(v).map(|e| e.kind.clone()) else {
            unreachable!()
        };
        let creabim_core::ViewKind::Plan { level, .. } = view.kind else {
            unreachable!()
        };
        let col = Element::new(
            "Column",
            ElementKind::Column(Column::new(
                level,
                DVec2::new(25.0, -12.0),
                Profile::Rectangle {
                    width: 0.3,
                    depth: 0.3,
                },
            )),
        );
        let id = col.id;
        doc.commit(Transaction::new("column").insert(col)).unwrap();
        let before = doc.model().clone();
        let mut fondo = Fondo::new(&before, v, false).unwrap();
        for (k, d) in [(0.4, 0.0), (1.0, -0.7), (-0.6, 0.3)]
            .into_iter()
            .enumerate()
        {
            let e = before.get(id).unwrap().clone();
            let xf = creabim_core::transform::Xform::Move(glam::DVec3::new(d.0, d.1, 0.0));
            let moved = creabim_core::transform::transformed(&before, &e, &xf).unwrap();
            let mut d2 = Document::from_model(before.clone());
            d2.commit(Transaction::new("move").replace(e, moved))
                .unwrap();
            let after = d2.model();
            let made = fondo.compose(&before, after);
            assert!(
                made.is_ok(),
                "move {k}: made from the fondo: {:?}",
                made.as_ref().err()
            );
            assert!(
                made.as_ref().ok().map(canon)
                    == crate::section::view_drawing_with(after, v, false)
                        .as_ref()
                        .map(canon),
                "move {k}: the whole plan"
            );
        }
    }
    /// Most of the plan moved (2,000 lines and the house): drawn whole,
    /// which is as quick (measured in B-2).
    #[test]
    fn most_of_the_plan_moved_is_drawn_whole() {
        let mut doc = Document::from_model(creabim_core::starter::starter_house());
        let v = plans(doc.model())[0];
        let mut tx = Transaction::new("lines");
        let mut ids = vec![];
        for i in 0..2000 {
            let p = DVec2::new((i % 50) as f64 * 0.2, (i / 50) as f64 * 0.2 - 12.0);
            let l = line(v, p, p + DVec2::new(0.1, 0.05));
            ids.push(l.id);
            tx = tx.insert(l);
        }
        doc.commit(tx).unwrap();
        let before = doc.model().clone();
        let mut fondo = Fondo::new(&before, v, false).unwrap();
        let xf = creabim_core::transform::Xform::Move(glam::DVec3::new(0.3, 0.0, 0.0));
        let mut tx = Transaction::new("move");
        for id in &ids {
            let e = before.get(*id).unwrap().clone();
            let moved = creabim_core::transform::transformed(&before, &e, &xf).unwrap();
            tx = tx.replace(e, moved);
        }
        doc.commit(tx).unwrap();
        assert_eq!(fondo.compose(&before, doc.model()).err(), Some(Whole::Most));
    }
}
