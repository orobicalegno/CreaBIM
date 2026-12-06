//! P-7 B-4 (docs/prestazioni/p7-piano.md, 3.5 and B-4): the 3D scene of a
//! model while a command or a grip changes some of its elements, made
//! from the scene of the project as it was (the *fondo*, built once)
//! instead of building the whole scene again at every frame:
//! - the elements the change reaches (*T*): those that changed, what
//!   hangs on them (doors and windows in a wall, what they cut), what
//!   stands near them before or after (walls trimmed at a join, slabs and
//!   roofs cut by walls, what cuts or is cut by them), and the neighbours
//!   of those (see [`reach3d`]);
//! - those elements are built again, with the same function as the whole
//!   scene ([`crate::scene::build_scene_of`], the whole model as context),
//!   and their items put where they stood in the fondo, element by
//!   element;
//! - built as the project was, they must give the items of the fondo,
//!   bit for bit: then nothing they are built from is missing from *T*.
//!
//! The scene is then the one [`crate::build_scene`] gives, item for item,
//! in the same order (checked by the tests of equivalence). Whenever that
//! cannot be told for sure, [`Fondo3::compose`] gives `Err` and the whole
//! scene is built as before.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

use creabim_core::{ElementId, ElementKind, Model};
use glam::Vec3;

use crate::scene::SceneItem;

/// How far round what changes a neighbour is looked for, in metres:
/// walls, slabs and roofs that meet trim or cut each other where they
/// touch or overlap.
pub const NEIGHBOUR_MARGIN_3D: f32 = 0.05;

static LOCAL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

thread_local! {
    static TEST_LOCAL: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// P-7 B-4: whether the 3D view, while a command or a grip changes some
/// elements, builds again only what the change reaches (on by default);
/// off, it builds the whole scene again as before (the switch of the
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

/// Why [`Fondo3::compose`] built nothing: the whole scene is built
/// instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whole3 {
    /// An element added or taken away (a copy following the pointer).
    AddedOrGone,
    /// The fondo has an element's items in more than one place.
    Scattered,
    /// What the change reaches, built as it was, does not give the fondo.
    NotAlone,
    /// An element without items in the fondo has some now (or the items
    /// came in another order).
    Shape,
    /// Most of the scene: built whole, it is as quick.
    Most,
}

impl Whole3 {
    /// The name of the diagnostics' section that counts it.
    pub fn section(self) -> &'static str {
        match self {
            Whole3::AddedOrGone => "3d whole: added or taken away",
            Whole3::Scattered => "3d whole: scattered in the fondo",
            Whole3::NotAlone => "3d whole: not alone",
            Whole3::Shape => "3d whole: shape",
            Whole3::Most => "3d whole: most of the scene",
        }
    }
}

/// The scene of a project as it was when a command started, with where
/// each element's items stand in it.
pub struct Fondo3 {
    revision: u64,
    scene: Arc<Vec<SceneItem>>,
    /// Where each element's items are, one after the other; `None` when
    /// some element's are not.
    runs: Option<HashMap<ElementId, Range<usize>>>,
    /// Each item's box (`None` for empty meshes).
    boxes: Vec<Option<(Vec3, Vec3)>>,
    /// The sets of elements built again already checked against the
    /// fondo.
    checked: HashMap<Vec<ElementId>, bool>,
    /// Sets of changed elements found to reach most of the scene: built
    /// whole for the rest of the command without working *T* out again.
    most: HashSet<Vec<ElementId>>,
    /// Whether *T* reaching most of the scene builds it whole (off for
    /// the tests that compare every case).
    whole_when_most: bool,
}

/// What [`Fondo3::compose`] gives: for each element built again that has
/// items in the fondo, in the fondo's order, its items now (perhaps
/// none).
#[derive(Clone, Debug, Default)]
pub struct Composed {
    pub runs: Vec<(ElementId, Vec<SceneItem>)>,
    /// *T*: every element built again.
    pub reach: BTreeSet<ElementId>,
}

/// Are two scene items the same, bit for bit?
pub fn same_item(a: &SceneItem, b: &SceneItem) -> bool {
    let bits =
        |v: &[[f32; 3]]| -> Vec<[u32; 3]> { v.iter().map(|p| p.map(f32::to_bits)).collect() };
    a.id == b.id
        && a.ghost == b.ghost
        && a.layer == b.layer
        && a.finish == b.finish
        && a.color.map(f32::to_bits) == b.color.map(f32::to_bits)
        && a.surface.map(f32::to_bits) == b.surface.map(f32::to_bits)
        && a.mesh.indices == b.mesh.indices
        && bits(&a.mesh.positions) == bits(&b.mesh.positions)
        && bits(&a.mesh.normals) == bits(&b.mesh.normals)
}

/// Where each element's items are in `items`, when each element's are
/// one after the other.
pub fn element_runs(items: &[SceneItem]) -> Option<HashMap<ElementId, Range<usize>>> {
    let mut out: HashMap<ElementId, Range<usize>> = HashMap::new();
    let mut k = 0;
    while k < items.len() {
        let id = items[k].id;
        let start = k;
        while k < items.len() && items[k].id == id {
            k += 1;
        }
        if out.insert(id, start..k).is_some() {
            return None;
        }
    }
    Some(out)
}

fn grown(b: (Vec3, Vec3), m: f32) -> (Vec3, Vec3) {
    (b.0 - Vec3::splat(m), b.1 + Vec3::splat(m))
}

fn meet(a: (Vec3, Vec3), b: (Vec3, Vec3)) -> bool {
    a.0.cmple(b.1).all() && b.0.cmple(a.1).all()
}

/// `id` and what references it, directly or through others, in either
/// model.
fn with_dependents(before: &Model, after: &Model, id: ElementId, t: &mut BTreeSet<ElementId>) {
    let mut todo = vec![id];
    while let Some(id) = todo.pop() {
        if !t.insert(id) {
            continue;
        }
        for m in [before, after] {
            if m.get(id).is_some() {
                todo.extend(m.dependents(id));
            }
        }
    }
}

/// Is `id` a ceiling or a slab, which what is hung from the ceiling hangs
/// under (see `creabim_core::objects::ceiling_at`)?
fn overhead(model: &Model, id: ElementId) -> bool {
    matches!(
        model.get(id).map(|e| &e.kind),
        Some(ElementKind::Ceiling(_) | ElementKind::Slab(_))
    )
}

/// Do walls, slabs and roofs that touch join or cut each other in the
/// scene (see `apply_joins`)?
fn joinable(model: &Model, id: ElementId) -> bool {
    matches!(
        model.get(id).map(|e| &e.kind),
        Some(ElementKind::Wall(_) | ElementKind::Slab(_) | ElementKind::Roof(_))
    )
}

impl Fondo3 {
    /// The fondo of `model`, whose scene is `scene` (as
    /// [`crate::build_scene`] gives it).
    pub fn new(model: &Model, scene: Arc<Vec<SceneItem>>) -> Self {
        let runs = element_runs(&scene);
        // cutters too: a shaft moved changes the slabs it holes
        let boxes = scene.iter().map(|i| i.mesh.bounds()).collect();
        Self {
            revision: model.revision(),
            scene,
            runs,
            boxes,
            checked: HashMap::new(),
            most: HashSet::new(),
            whole_when_most: true,
        }
    }

    /// Compose even when *T* is most of the scene (for the tests: every
    /// case compared with the whole scene).
    pub fn never_whole_when_most(&mut self) {
        self.whole_when_most = false;
    }

    /// The revision of the model the fondo was built from.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn scene(&self) -> &Arc<Vec<SceneItem>> {
        &self.scene
    }

    /// Where `id`'s items stand in the fondo.
    pub fn run(&self, id: ElementId) -> Option<Range<usize>> {
        self.runs.as_ref()?.get(&id).cloned()
    }

    /// The box of the fondo items of `id`.
    fn element_box(&self, id: ElementId) -> Option<(Vec3, Vec3)> {
        let r = self.run(id)?;
        self.boxes[r]
            .iter()
            .flatten()
            .copied()
            .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
    }

    /// The elements of the fondo with an item whose box meets one of
    /// `region`, grown by [`NEIGHBOUR_MARGIN_3D`].
    fn near(&self, region: &[(Vec3, Vec3)]) -> BTreeSet<ElementId> {
        let grown: Vec<(Vec3, Vec3)> = region
            .iter()
            .map(|b| grown(*b, NEIGHBOUR_MARGIN_3D))
            .collect();
        self.scene
            .iter()
            .zip(&self.boxes)
            .filter(|(_, b)| b.is_some_and(|b| grown.iter().any(|g| meet(*g, b))))
            .map(|(i, _)| i.id)
            .collect()
    }

    /// The objects hung from the ceiling (in `model`) whose items stand,
    /// seen from above, within one of `over`, grown by
    /// [`NEIGHBOUR_MARGIN_3D`]: they hang at the height of what is over
    /// them, however far below it.
    fn hanging(&self, model: &Model, over: &[(Vec3, Vec3)]) -> Vec<ElementId> {
        if over.is_empty() {
            return vec![];
        }
        let flat = |b: (Vec3, Vec3)| {
            let b = grown(b, NEIGHBOUR_MARGIN_3D);
            (b.0.truncate(), b.1.truncate())
        };
        let over: Vec<_> = over.iter().map(|b| flat(*b)).collect();
        let mut out = vec![];
        for (i, b) in self.scene.iter().zip(&self.boxes) {
            let Some(b) = b else { continue };
            let (lo, hi) = (b.0.truncate(), b.1.truncate());
            if !over
                .iter()
                .any(|(a, c)| a.cmple(hi).all() && lo.cmple(*c).all())
            {
                continue;
            }
            if model
                .get(i.id)
                .is_some_and(|e| creabim_core::objects::hung(model, e))
            {
                out.push(i.id);
            }
        }
        out
    }

    /// *T* for `before` (the fondo's model) becoming `after`: what changed
    /// (`changed`), what hangs on it, what stands near it before and
    /// after (its items in the fondo, the box the model gives it), what
    /// cuts or is cut by any of those, and the neighbours of the walls,
    /// slabs and roofs among them, with what hangs on each.
    pub fn reach3d(
        &self,
        before: &Model,
        after: &Model,
        changed: &BTreeSet<ElementId>,
    ) -> BTreeSet<ElementId> {
        let mut t = BTreeSet::new();
        for id in changed {
            with_dependents(before, after, *id, &mut t);
            // what it stands in and shapes: the wall a door or a window
            // is cut into (the scene elements it refers to)
            for m in [before, after] {
                for r in m.get(*id).map(|e| e.references()).unwrap_or_default() {
                    if self.run(r).is_some() {
                        with_dependents(before, after, r, &mut t);
                    }
                }
            }
        }
        let mut region: Vec<(Vec3, Vec3)> = vec![];
        for id in changed {
            region.extend(self.element_box(*id));
            for m in [before, after] {
                if let Some((lo, hi)) = m
                    .get(*id)
                    .and_then(|e| creabim_core::parts::element_bounds(m, e))
                {
                    region.push((lo.as_vec3(), hi.as_vec3()));
                }
            }
        }
        for id in self.near(&region) {
            with_dependents(before, after, id, &mut t);
        }
        self.close(before, after, &mut t);
        t
    }

    /// Grow `t` with what the scene builds its elements with: what cuts
    /// them and what they cut (explicit cuts, voids), and the walls,
    /// slabs and roofs that touch those of `t`, until nothing more comes
    /// in.
    fn close(&self, before: &Model, after: &Model, t: &mut BTreeSet<ElementId>) {
        let cuts: Vec<(ElementId, ElementId)> = [before, after]
            .iter()
            .flat_map(|m| crate::scene::all_cuts(m))
            .map(|(a, b, _)| (a, b))
            .collect();
        loop {
            let n = t.len();
            for (a, b) in &cuts {
                if t.contains(a) || t.contains(b) {
                    for id in [*a, *b] {
                        if !t.contains(&id) {
                            with_dependents(before, after, id, t);
                        }
                    }
                }
            }
            let region: Vec<(Vec3, Vec3)> = t
                .iter()
                .filter(|id| joinable(before, **id) || joinable(after, **id))
                .filter_map(|id| self.element_box(*id))
                .collect();
            let near: Vec<ElementId> = self
                .near(&region)
                .into_iter()
                .filter(|id| !t.contains(id) && joinable(before, *id))
                .collect();
            for id in near {
                with_dependents(before, after, id, t);
            }
            // what hangs from a ceiling finds it where it stands, without
            // a reference: lights, diffusers, detectors under it
            let over: Vec<(Vec3, Vec3)> = t
                .iter()
                .filter(|id| overhead(before, **id) || overhead(after, **id))
                .filter_map(|id| self.element_box(*id))
                .collect();
            for id in self.hanging(before, &over) {
                if !t.contains(&id) {
                    with_dependents(before, after, id, t);
                }
            }
            if t.len() == n {
                break;
            }
        }
    }

    /// The scene of `after` as the fondo's items with those of *T* built
    /// again from `after` (`before` is the model the fondo was built
    /// from), or why it cannot be made so.
    pub fn compose(&mut self, before: &Model, after: &Model) -> Result<Composed, Whole3> {
        let Some(runs) = &self.runs else {
            return Err(Whole3::Scattered);
        };
        let changed = crate::reach::changed(before, after);
        if changed.is_empty() {
            return Ok(Composed::default());
        }
        if changed
            .iter()
            .any(|id| before.get(*id).is_none() || after.get(*id).is_none())
        {
            return Err(Whole3::AddedOrGone);
        }
        let key: Vec<ElementId> = changed.iter().copied().collect();
        if self.most.contains(&key) {
            return Err(Whole3::Most);
        }
        let mut t = self.reach3d(before, after, &changed);
        // built again, items of T are at least those of the fondo: when
        // that is most of the scene, the whole is as quick
        let items: usize = t
            .iter()
            .filter_map(|id| runs.get(id))
            .map(|r| r.len())
            .sum();
        if self.whole_when_most && items * 2 > self.scene.len() {
            self.most.insert(key);
            return Err(Whole3::Most);
        }
        // what changed may come to touch walls, slabs and roofs it did
        // not touch before (a column, a beam, an object have no box but
        // their items): those are taken in, and T built again
        let mut built;
        loop {
            let only: HashSet<ElementId> = t.iter().copied().collect();
            built = crate::scene::build_scene_of(after, Some(&only));
            let region: Vec<(Vec3, Vec3)> = built
                .iter()
                .filter(|i| changed.contains(&i.id))
                .filter_map(|i| i.mesh.bounds())
                .collect();
            // and what hangs under a ceiling or a slab where it stands now
            let over: Vec<(Vec3, Vec3)> = built
                .iter()
                .filter(|i| overhead(after, i.id))
                .filter_map(|i| i.mesh.bounds())
                .collect();
            let mut more: Vec<ElementId> = self.near(&region).into_iter().collect();
            more.extend(self.hanging(before, &over));
            more.retain(|id| !t.contains(id));
            if more.is_empty() {
                break;
            }
            let n = t.len();
            for id in more {
                with_dependents(before, after, id, &mut t);
            }
            self.close(before, after, &mut t);
            if t.len() == n {
                break;
            }
        }
        // T built as it was must give the fondo: then what it is built
        // from is all there
        let tkey: Vec<ElementId> = t.iter().copied().collect();
        let alone = match self.checked.get(&tkey) {
            Some(ok) => *ok,
            None => {
                let only: HashSet<ElementId> = t.iter().copied().collect();
                let was = crate::scene::build_scene_of(before, Some(&only));
                let ok = self.gives_fondo(&was, &t);
                self.checked.insert(tkey, ok);
                ok
            }
        };
        if !alone {
            return Err(Whole3::NotAlone);
        }
        let runs = self.runs.as_ref().expect("looked at above");
        let Some(now) = element_runs(&built) else {
            return Err(Whole3::Shape);
        };
        // in the fondo's order
        let mut placed: Vec<(usize, ElementId)> = vec![];
        for id in &t {
            match (runs.get(id), now.get(id)) {
                (Some(r), _) => placed.push((r.start, *id)),
                (None, Some(_)) => return Err(Whole3::Shape),
                (None, None) => {}
            }
        }
        placed.sort();
        let mut out = Composed {
            runs: vec![],
            reach: t,
        };
        // the elements built come in the model's order, as in the fondo
        let mut last = 0;
        for (_, id) in placed {
            let items = match now.get(&id) {
                Some(r) => {
                    if r.start < last {
                        return Err(Whole3::Shape);
                    }
                    last = r.end;
                    built[r.clone()].to_vec()
                }
                None => vec![],
            };
            out.runs.push((id, items));
        }
        Ok(out)
    }

    /// Do `was` (the elements `t` built from the fondo's model) give the
    /// fondo's items of `t`, bit for bit, in the same order?
    fn gives_fondo(&self, was: &[SceneItem], t: &BTreeSet<ElementId>) -> bool {
        let Some(runs) = &self.runs else {
            return false;
        };
        let Some(was_runs) = element_runs(was) else {
            return false;
        };
        t.iter().all(|id| match (runs.get(id), was_runs.get(id)) {
            (None, None) => true,
            (Some(a), Some(b)) => {
                a.len() == b.len()
                    && self.scene[a.clone()]
                        .iter()
                        .zip(&was[b.clone()])
                        .all(|(x, y)| same_item(x, y))
            }
            _ => false,
        })
    }
}

/// The fondo's items with the runs of `composed` in place of theirs: the
/// scene `composed` stands for, whole (for the tests, and where a whole
/// scene is wanted).
pub fn spliced(fondo: &Fondo3, composed: &Composed) -> Vec<SceneItem> {
    let mut by_start: Vec<(Range<usize>, &Vec<SceneItem>)> = composed
        .runs
        .iter()
        .filter_map(|(id, items)| Some((fondo.run(*id)?, items)))
        .collect();
    by_start.sort_by_key(|(r, _)| r.start);
    let mut out = Vec::with_capacity(fondo.scene.len());
    let mut k = 0;
    for (r, items) in by_start {
        out.extend(fondo.scene[k..r.start].iter().cloned());
        out.extend(items.iter().cloned());
        k = r.end;
    }
    out.extend(fondo.scene[k..].iter().cloned());
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use creabim_core::transform::{transformed, Xform};
    use creabim_core::Transaction;
    use glam::DVec3;

    /// The first difference between two scenes, if any.
    fn first_difference(a: &[SceneItem], b: &[SceneItem]) -> Option<String> {
        if a.len() != b.len() {
            return Some(format!("{} items against {}", a.len(), b.len()));
        }
        a.iter()
            .zip(b)
            .position(|(x, y)| !same_item(x, y))
            .map(|k| format!("item {k}: {:?} against {:?}", a[k].id, b[k].id))
    }

    /// `id` of `model` moved by `d`, as Move moves it (committed, so what
    /// keeps walls in place settles round it); `None` when it cannot be.
    fn moved(model: &Model, id: ElementId, d: DVec3) -> Option<Model> {
        let e = model.get(id)?;
        let m = transformed(model, e, &Xform::Move(d))?;
        let mut doc = creabim_core::Document::from_model(model.clone());
        doc.commit(Transaction::new("move").replace(e.clone(), m))
            .ok()?;
        Some(doc.model().clone())
    }

    /// Every element with a body in `model`, moved alone by `d`: the scene
    /// made from the fondo is the whole scene of the model moved, bit for
    /// bit; how many were made from the fondo, and why the others were
    /// not.
    fn each_moved(model: &Model, d: DVec3) -> (usize, Vec<(String, Whole3)>) {
        set_local_here(Some(true));
        let scene = Arc::new(crate::build_scene(model));
        let mut fondo = Fondo3::new(model, scene.clone());
        fondo.never_whole_when_most();
        let ids: BTreeSet<ElementId> = scene.iter().map(|i| i.id).collect();
        let (mut made, mut whole) = (0, vec![]);
        for id in ids {
            let Some(after) = moved(model, id, d) else {
                continue;
            };
            let want = crate::build_scene(&after);
            let name = model.get(id).map(|e| e.name.clone()).unwrap_or_default();
            match fondo.compose(model, &after) {
                Ok(c) => {
                    let got = spliced(&fondo, &c);
                    if let Some(diff) = first_difference(&got, &want) {
                        let k = got
                            .iter()
                            .zip(&want)
                            .position(|(x, y)| !same_item(x, y))
                            .unwrap_or(0);
                        let other = got.get(k).map(|i| i.id);
                        let what = other
                            .and_then(|o| model.get(o))
                            .map(|e| format!("{} {:?}", e.name, std::mem::discriminant(&e.kind)));
                        let all: BTreeSet<String> = got
                            .iter()
                            .zip(&want)
                            .filter(|(x, y)| !same_item(x, y))
                            .filter_map(|(x, _)| model.get(x.id).map(|e| e.name.clone()))
                            .collect();
                        let t: Vec<String> = c
                            .reach
                            .iter()
                            .filter_map(|i| model.get(*i).map(|e| e.name.clone()))
                            .collect();
                        panic!(
                            "{name} ({id:?}) moved by {d}: {diff}; {what:?}, in T: {}; all differing: {all:?}; T: {t:?}",
                            other.is_some_and(|o| c.reach.contains(&o))
                        );
                    }
                    made += 1;
                }
                Err(w) => whole.push((name, w)),
            }
        }
        set_local_here(None);
        (made, whole)
    }

    #[test]
    fn every_element_moved_gives_the_whole_scene() {
        for (what, model) in [
            ("house", creabim_core::starter::starter_house()),
            ("layered house", creabim_core::sample::layered_house()),
        ] {
            for d in [DVec3::new(0.4, -0.25, 0.0), DVec3::new(-1.3, 0.7, 0.0)] {
                let (made, whole) = each_moved(&model, d);
                eprintln!(
                    "{what}, {d}: {made} made from the fondo, {} whole: {whole:?}",
                    whole.len()
                );
                // every element moved alone, in both houses, is made from
                // the fondo (none is refused)
                assert!(made > 0, "{what}: something made from the fondo");
                assert!(whole.is_empty(), "{what}, {d}: made whole: {whole:?}");
            }
        }
    }

    #[test]
    fn nothing_changed_is_the_fondo() {
        let model = creabim_core::starter::starter_house();
        let scene = Arc::new(crate::build_scene(&model));
        let mut fondo = Fondo3::new(&model, scene.clone());
        let c = fondo.compose(&model, &model).unwrap();
        assert!(c.runs.is_empty());
        assert!(first_difference(&spliced(&fondo, &c), &scene).is_none());
    }
}
