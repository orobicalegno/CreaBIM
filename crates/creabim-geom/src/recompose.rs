//! P-7 B-2 (docs/prestazioni/p7-piano.md, 3.2 and B-2): a plan's drawing
//! while a command or a grip moves some elements, made from the drawing
//! of the project as it was (the *fondo*, drawn once when the command
//! starts) instead of drawing the whole plan again at every frame:
//! - the elements the change touches (*T*, see [`crate::reach`]) must be
//!   only those it changed: nothing hangs on them, nothing near them is
//!   drawn otherwise because of them;
//! - those elements are drawn again, with the same functions as the whole
//!   plan, from a copy of the model holding them and what is not drawn
//!   (levels, materials, types, styles...), and put where they stood in
//!   the fondo;
//! - the passes over the whole drawing (labels placed clear of the lines,
//!   dimensions broken round them, the drawing style) run again over it.
//!
//! The drawing is then the one the whole plan would give, item for item,
//! in the same order (checked by the tests of equivalence, P-7 E1).
//! Whenever that cannot be told for sure, [`Fondo::compose`] gives `None`
//! and the whole plan is drawn as before (M3).

use std::collections::{BTreeSet, HashMap};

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
    /// The sets of elements changed already looked at: whether, drawn
    /// alone with what is not drawn, they draw as in `pre`.
    alone: HashMap<Vec<ElementId>, bool>,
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
        // nothing hangs on what changed but what changed
        for m in [before, after] {
            for id in &changed {
                if m.dependents(*id).iter().any(|d| !changed.contains(d)) {
                    return Err(Whole::Dependents);
                }
            }
        }
        let alone = changed.iter().all(|id| on_its_own(after, *id));
        if !alone {
            // marks numbered by position: one element moved can number
            // others again, anywhere
            let (m0, m1) = (
                creabim_core::marks::marks(before),
                creabim_core::marks::marks(after),
            );
            if m0.len() != m1.len() || m0.iter().any(|(id, m)| m1.get(id) != Some(m)) {
                return Err(Whole::Marks);
            }
            if self.near(before, after, &changed) {
                return Err(Whole::Neighbours);
            }
        }
        // where what changed stands in the fondo, in order
        let was_there: BTreeSet<ElementId> = changed.difference(&added).copied().collect();
        let mut places: Vec<usize> = was_there
            .iter()
            .flat_map(|id| self.at.get(id).into_iter().flatten().copied())
            .collect();
        places.sort_unstable();
        let key: Vec<ElementId> = was_there.iter().copied().collect();
        // drawn alone, as it was, it must draw as in the fondo: then what
        // it stands on (and nothing drawn) is all it is drawn from
        let ok = match self.alone.get(&key) {
            Some(ok) => *ok,
            None => {
                let was = self.drawn_alone(before, &was_there);
                let ok = was.is_some_and(|was| {
                    was.len() == places.len()
                        && was
                            .iter()
                            .zip(&places)
                            .all(|(a, i)| *a == self.pre.items[*i])
                });
                self.alone.insert(key, ok);
                ok
            }
        };
        if !ok {
            return Err(Whole::NotAlone);
        }
        let (now, new): (Vec<PlanItem>, Vec<PlanItem>) = self
            .drawn_alone(after, &changed)
            .ok_or(Whole::NotAlone)?
            .into_iter()
            .partition(|it| !added.contains(&it.id()));
        if now.len() != places.len()
            || now.iter().zip(&places).any(|(a, i)| {
                let b = &self.pre.items[*i];
                a.id() != b.id() || std::mem::discriminant(a) != std::mem::discriminant(b)
            })
        {
            return Err(Whole::Shape);
        }
        let mut items = self.pre.items.clone();
        for (it, i) in now.into_iter().zip(places) {
            items[i] = it;
        }
        items.extend(new);
        crate::section::view_drawing_finish(after, self.view, self.xray, Drawing { items })
            .ok_or(Whole::View)
    }

    /// The items `changed` draw in `model` drawn alone: with what is not
    /// drawn in the fondo, and what nothing draws.
    fn drawn_alone(&self, model: &Model, changed: &BTreeSet<ElementId>) -> Option<Vec<PlanItem>> {
        let sub = model.subset(|e| {
            changed.contains(&e.id) || !self.at.contains_key(&e.id) || kept_always(&e.kind)
        });
        let d = crate::section::view_drawing_pre(&sub, self.view, self.xray)?;
        Some(
            d.items
                .into_iter()
                .filter(|it| changed.contains(&it.id()))
                .collect(),
        )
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

    /// A wall moved: its doors and its neighbours hang on it, the whole
    /// plan is drawn.
    #[test]
    fn a_wall_moved_is_drawn_whole() {
        let before = creabim_core::starter::starter_house();
        let v = plans(&before)[0];
        let mut fondo = Fondo::new(&before, v, false).unwrap();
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
        assert!(fondo.compose(&before, doc.model()).is_err());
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
