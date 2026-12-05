use crate::{Element, ElementId, ElementKind, Level, ModelError};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

/// The single source of truth every view reads from.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(from = "ModelData")]
pub struct Model {
    elements: IndexMap<ElementId, Element>,
    /// Who refers to each element (see [`RefIndex`]): kept up to date by
    /// every change, never saved. Shared between clones until one of them
    /// changes its references.
    #[serde(skip)]
    index: Arc<RefIndex>,
    /// Bumped by every change to what refers to what (an element in or
    /// out, or one whose references changed), and only by those: what is
    /// worked out from the references alone can key on it.
    #[serde(skip)]
    refs_revision: u64,
    /// Bumped on every change so views know when to rebuild. Revisions
    /// are unique across every model in the process (a clone shares its
    /// original's until either changes), so caches can key on the
    /// revision alone; 0 is a model never changed through these methods.
    #[serde(skip)]
    revision: u64,
    /// The revision of the last change a view's drawing could show: a
    /// note, a north arrow or a scale bar on a sheet, or a view moved on
    /// one, leaves it (MU23), so sheets don't redraw their views for them.
    #[serde(skip)]
    drawn: u64,
    /// The revision of the last change to how elements are listed (see
    /// [`Model::listing_revision`]).
    #[serde(skip)]
    listed: u64,
}

/// Who refers to each element: for every element referred to, the
/// elements whose [`Element::references`] name it, each once, in the
/// model's order. What [`Model::dependents`] reads, instead of looking
/// through the whole model.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RefIndex {
    by: HashMap<ElementId, Vec<ElementId>>,
}

impl RefIndex {
    /// Built from scratch from `elements`, in their order.
    fn of(elements: &IndexMap<ElementId, Element>) -> Self {
        let mut by: HashMap<ElementId, Vec<ElementId>> = HashMap::new();
        for e in elements.values() {
            for r in e.references() {
                let list = by.entry(r).or_default();
                // an element naming the same one twice is one dependent
                if list.last() != Some(&e.id) {
                    list.push(e.id);
                }
            }
        }
        Self { by }
    }

    /// Built from scratch for `model` (what [`Model::check_index`] compares
    /// with; for measuring).
    pub fn of_model(model: &Model) -> Self {
        Self::of(&model.elements)
    }

    /// How big it is: elements referred to, references in all, and an
    /// estimate of its memory in bytes.
    pub fn size(&self) -> (usize, usize, usize) {
        let refs: usize = self.by.values().map(Vec::len).sum();
        let lists: usize = self.by.values().map(Vec::capacity).sum();
        let entry = std::mem::size_of::<(ElementId, Vec<ElementId>)>() + 1;
        let bytes = self.by.capacity() * entry + lists * std::mem::size_of::<ElementId>();
        (self.by.len(), refs, bytes)
    }
}

#[cfg(any(test, feature = "verify-index"))]
static VERIFY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Turn the reference index's checks off or on again. They are compiled in
/// for tests only (`verify-index`), and on there by default; benchmarks
/// turn them off to measure the program as it ships.
#[cfg(any(test, feature = "verify-index"))]
pub fn set_verify_index(on: bool) {
    VERIFY.store(on, std::sync::atomic::Ordering::Relaxed);
}

#[cfg(any(test, feature = "verify-index"))]
thread_local! {
    static CHECKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many lookups of dependents this thread has made with the checks on:
/// a test reads it to show that the code it runs goes through the index.
#[cfg(any(test, feature = "verify-index"))]
pub fn checked_lookups() -> usize {
    CHECKED.with(|c| c.get())
}

/// Are the reference index's checks running? Never outside tests.
#[inline]
pub fn verifying_index() -> bool {
    #[cfg(any(test, feature = "verify-index"))]
    {
        VERIFY.load(std::sync::atomic::Ordering::Relaxed)
    }
    #[cfg(not(any(test, feature = "verify-index")))]
    {
        false
    }
}

/// What a saved model holds: its elements. The rest is worked out on load.
#[derive(Deserialize)]
struct ModelData {
    elements: IndexMap<ElementId, Element>,
}

impl From<ModelData> for Model {
    fn from(d: ModelData) -> Self {
        let m = Model {
            index: Arc::new(RefIndex::of(&d.elements)),
            elements: d.elements,
            ..Default::default()
        };
        m.verify_index("loading");
        m
    }
}

/// The references of `e`, each once.
fn refs_of(e: &Element) -> Vec<ElementId> {
    let mut v = e.references();
    let mut seen = Vec::with_capacity(v.len());
    v.retain(|r| {
        let new = !seen.contains(r);
        seen.push(*r);
        new
    });
    v
}

/// Is `b` listed as `a` was: the same name, mark, type, class and
/// numbering class, in a kind whose other fields only place or shape it?
/// What orders or names other elements (levels, views, sheets, crop
/// boxes, numbering rules, types, materials, assemblies, styles…) never
/// is. The marks numbered by place are not looked at: lists check those
/// apart ([`Model::listing_revision`]).
pub fn listed_alike(a: &Element, b: &Element) -> bool {
    use ElementKind as K;
    a.name == b.name
        && a.mark == b.mark
        && a.of_type == b.of_type
        && std::mem::discriminant(&a.kind) == std::mem::discriminant(&b.kind)
        && a.ifc_class() == b.ifc_class()
        && crate::marks::MarkClass::of(&a.kind) == crate::marks::MarkClass::of(&b.kind)
        && matches!(
            b.kind,
            K::Grid(_)
                | K::Wall(_)
                | K::Slab(_)
                | K::Opening(_)
                | K::FreeMesh(_)
                | K::Dimension(_)
                | K::Tag(_)
                | K::Sketch(_)
                | K::Note(_)
                | K::Cut(_)
                | K::Guide(_)
                | K::Column(_)
                | K::Beam(_)
                | K::Roof(_)
                | K::Stair(_)
                | K::Railing(_)
                | K::Shaft(_)
                | K::Object(_)
                | K::Footing(_)
                | K::Part(_)
                | K::Room(_)
                | K::RoomSeparator(_)
                | K::Ceiling(_)
                | K::Detail(_)
                | K::Symbol(_)
        )
}

/// The next revision handed out, to any model.
static NEXT_REVISION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn next_revision() -> u64 {
    NEXT_REVISION.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// Two models are equal when they hold the same elements in the same order;
/// the revision counter is bookkeeping, not content.
impl PartialEq for Model {
    fn eq(&self, other: &Self) -> bool {
        self.elements.len() == other.elements.len() && self.iter().eq(other.iter())
    }
}

impl Model {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// As [`Model::revision`], but unchanged by what is only on a sheet's
    /// paper: what views' drawings are cached by.
    pub fn drawing_revision(&self) -> u64 {
        self.drawn
    }

    /// Written on a sheet's paper only: no view draws it.
    fn paper_only(&self, e: &Element) -> bool {
        match &e.kind {
            ElementKind::Viewport(_) => true,
            // a north arrow can be drawn in a plan view as well as on a sheet
            ElementKind::PaperMark(m) => !matches!(
                self.get(m.sheet).map(|v| &v.kind),
                Some(ElementKind::View(_))
            ),
            ElementKind::Note(n) => {
                matches!(
                    self.get(n.view).map(|v| &v.kind),
                    Some(ElementKind::Sheet(_))
                )
            }
            _ => false,
        }
    }

    fn bump(&mut self, drawn: bool) {
        self.revision = next_revision();
        if drawn {
            self.drawn = self.revision;
        }
    }

    /// As [`Model::revision`], but left by a change that only places or
    /// shapes an element (see [`listed_alike`]): an element in or out,
    /// renamed, marked, typed, of another class, and any change to an
    /// element that orders or names others (a level, a view, a sheet, a
    /// crop box, the numbering rules, a type…) moves it. Lists of the
    /// elements (the browser's tree) key on it, with the marks numbered
    /// by place (which a move can change) checked apart. 0 is a model
    /// never changed through these methods.
    pub fn listing_revision(&self) -> u64 {
        self.listed
    }

    pub fn len(&self) -> usize {
        self.elements.len()
    }

    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    /// Where `id` stands in the order the elements were made: later ones
    /// higher (a change keeps an element's place).
    pub fn order_of(&self, id: ElementId) -> Option<usize> {
        self.elements.get_index_of(&id)
    }

    pub fn get(&self, id: ElementId) -> Option<&Element> {
        self.elements.get(&id)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Element> {
        self.elements.values()
    }

    pub fn levels(&self) -> impl Iterator<Item = (&Element, &Level)> {
        self.iter().filter_map(|e| match &e.kind {
            ElementKind::Level(l) => Some((e, l)),
            _ => None,
        })
    }

    pub fn level(&self, id: ElementId) -> Option<&Level> {
        match self.get(id).map(|e| &e.kind) {
            Some(ElementKind::Level(l)) => Some(l),
            _ => None,
        }
    }

    /// The project's information element, if it has one.
    pub fn project_info(&self) -> Option<(crate::ElementId, &crate::ProjectInfo)> {
        self.iter().find_map(|e| match &e.kind {
            ElementKind::Project(p) => Some((e.id, p)),
            _ => None,
        })
    }

    /// The project's units: from its units element, millimetres when it
    /// has none (as every file from before units were added).
    pub fn units(&self) -> crate::Units {
        self.iter()
            .find_map(|e| match e.kind {
                ElementKind::Units(u) => Some(u),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// Keep only the elements `keep` accepts, without checking references:
    /// for read-only copies such as a view's model with what it hides left
    /// out ([`crate::visibility::without`]). Never commit edits from one.
    pub fn retain(&mut self, mut keep: impl FnMut(&Element) -> bool) {
        self.elements.retain(|_, e| keep(e));
        self.index = Arc::new(RefIndex::of(&self.elements));
        self.refs_changed();
        self.bump(true);
        self.listed = self.revision;
        self.verify_index("retain");
    }

    /// A read-only copy with only the elements `keep` accepts, in the same
    /// order, references not checked (see [`Model::retain`]); only those
    /// are copied (P-7 B-2: a few elements drawn with what they stand on,
    /// out of a large project). Never commit edits from one.
    pub fn subset(&self, mut keep: impl FnMut(&Element) -> bool) -> Model {
        let elements: IndexMap<ElementId, Element> = self
            .elements
            .iter()
            .filter(|(_, e)| keep(e))
            .map(|(id, e)| (*id, e.clone()))
            .collect();
        let mut m = Model {
            index: Arc::new(RefIndex::of(&elements)),
            elements,
            ..Model::default()
        };
        m.refs_changed();
        m.bump(true);
        m.listed = m.revision;
        m.verify_index("subset");
        m
    }

    /// Elements that directly reference `id`, in the model's order.
    pub fn dependents(&self, id: ElementId) -> Vec<ElementId> {
        let found = self.index.by.get(&id).cloned().unwrap_or_default();
        if verifying_index() {
            #[cfg(any(test, feature = "verify-index"))]
            CHECKED.with(|c| c.set(c.get() + 1));
            assert_eq!(
                found,
                self.dependents_by_search(id),
                "the reference index disagrees with a search of the model"
            );
        }
        found
    }

    /// How many elements directly reference `id`.
    pub fn dependents_count(&self, id: ElementId) -> usize {
        let n = self.index.by.get(&id).map_or(0, Vec::len);
        if verifying_index() {
            assert_eq!(n, self.dependents_by_search(id).len());
        }
        n
    }

    /// [`Model::dependents`] the slow way, looking through every element:
    /// what the index is checked against.
    pub fn dependents_by_search(&self, id: ElementId) -> Vec<ElementId> {
        self.iter()
            .filter(|e| e.references().contains(&id))
            .map(|e| e.id)
            .collect()
    }

    /// See the field: changes only when what refers to what changes.
    pub fn refs_revision(&self) -> u64 {
        self.refs_revision
    }

    /// The reference index (for its size).
    pub fn ref_index(&self) -> &RefIndex {
        &self.index
    }

    /// The index as it is against one built from scratch now: `Err` says
    /// where they differ.
    pub fn check_index(&self) -> Result<(), String> {
        let fresh = RefIndex::of(&self.elements);
        if *self.index == fresh {
            return Ok(());
        }
        let mut differ: Vec<String> = vec![];
        for (k, v) in &fresh.by {
            if self.index.by.get(k) != Some(v) {
                differ.push(format!(
                    "{k:?}: kept {:?}, should be {v:?}",
                    self.index.by.get(k)
                ));
            }
        }
        for (k, v) in &self.index.by {
            if !fresh.by.contains_key(k) {
                differ.push(format!("{k:?}: kept {v:?}, should be none"));
            }
        }
        differ.truncate(5);
        Err(differ.join("; "))
    }

    /// In tests (and with the `verify-index` feature, which every crate's
    /// tests turn on), the index is checked against one built from scratch
    /// after every change: a change that left it out of date fails there.
    #[inline]
    pub(crate) fn verify_index(&self, after: &str) {
        if verifying_index() {
            if let Err(e) = self.check_index() {
                panic!("the reference index is out of date after {after}: {e}");
            }
        }
    }

    fn refs_changed(&mut self) {
        self.refs_revision = next_revision();
    }

    /// `id` now refers to `r`: into `r`'s list at `id`'s place in the
    /// model's order.
    fn index_add(&mut self, r: ElementId, id: ElementId) {
        let elements = &self.elements;
        let at = elements.get_index_of(&id);
        let list = Arc::make_mut(&mut self.index).by.entry(r).or_default();
        // the common case, a new element: last
        if list.last().is_none_or(|l| elements.get_index_of(l) < at) {
            list.push(id);
            return;
        }
        let pos = list.partition_point(|x| elements.get_index_of(x) < at);
        list.insert(pos, id);
    }

    /// `id` no longer refers to `r`.
    fn index_drop(&mut self, r: ElementId, id: ElementId) {
        let index = Arc::make_mut(&mut self.index);
        if let Some(list) = index.by.get_mut(&r) {
            list.retain(|x| *x != id);
            if list.is_empty() {
                index.by.remove(&r);
            }
        }
    }

    fn check_refs(&self, e: &Element) -> Result<(), ModelError> {
        e.validate().map_err(|m| ModelError::Invalid(e.id, m))?;
        for r in e.references() {
            if !self.elements.contains_key(&r) {
                return Err(ModelError::DanglingReference {
                    element: e.id,
                    missing: r,
                });
            }
        }
        if let ElementKind::Opening(o) = &e.kind {
            match self.get(o.host).map(|h| &h.kind) {
                Some(ElementKind::Wall(_)) => {}
                _ => {
                    return Err(ModelError::Invalid(
                        e.id,
                        "opening host must be a wall".into(),
                    ))
                }
            }
        }
        Ok(())
    }

    pub(crate) fn insert(&mut self, e: Element) -> Result<(), ModelError> {
        if self.elements.contains_key(&e.id) {
            return Err(ModelError::Duplicate(e.id));
        }
        self.check_refs(&e)?;
        let drawn = !self.paper_only(&e);
        let (id, refs) = (e.id, refs_of(&e));
        self.elements.insert(e.id, e);
        for r in refs {
            self.index_add(r, id);
        }
        self.refs_changed();
        self.bump(drawn);
        self.listed = self.revision;
        Ok(())
    }

    pub(crate) fn remove(&mut self, id: ElementId) -> Result<Element, ModelError> {
        if let Some(by) = self.dependents(id).first() {
            return Err(ModelError::StillReferenced {
                element: id,
                by: *by,
            });
        }
        let drawn = self.get(id).is_none_or(|e| !self.paper_only(e));
        let e = self
            .elements
            .shift_remove(&id)
            .ok_or(ModelError::NotFound(id))?;
        for r in refs_of(&e) {
            self.index_drop(r, id);
        }
        self.refs_changed();
        self.bump(drawn);
        self.listed = self.revision;
        Ok(e)
    }

    pub(crate) fn replace(&mut self, e: Element) -> Result<Element, ModelError> {
        if !self.elements.contains_key(&e.id) {
            return Err(ModelError::NotFound(e.id));
        }
        self.check_refs(&e)?;
        let drawn = !self.paper_only(&e) || self.get(e.id).is_some_and(|o| !self.paper_only(o));
        let (id, now) = (e.id, refs_of(&e));
        let old = self.elements.insert(e.id, e).expect("checked above");
        // the index changes only when the references do (a move, a new
        // height, a material: they don't)
        let was = refs_of(&old);
        if was != now {
            for r in was.iter().filter(|r| !now.contains(r)) {
                self.index_drop(*r, id);
            }
            for r in now.iter().filter(|r| !was.contains(r)) {
                self.index_add(*r, id);
            }
            self.refs_changed();
        }
        self.bump(drawn);
        if !listed_alike(&old, self.elements.get(&id).expect("just put")) {
            self.listed = self.revision;
        }
        Ok(old)
    }

    /// Build a model from elements in the given order, checking references
    /// once all are present. Unlike [`Model::from_json`] this keeps the order
    /// exactly, which matters because an element may legitimately reference
    /// one inserted after it (a wall moved to a newer level).
    pub fn from_elements(elements: impl IntoIterator<Item = Element>) -> Result<Self, ModelError> {
        let mut m = Model::new();
        for e in elements {
            if m.elements.contains_key(&e.id) {
                return Err(ModelError::Duplicate(e.id));
            }
            m.elements.insert(e.id, e);
        }
        for e in m.elements.values() {
            m.check_refs(e)?;
        }
        m.index = Arc::new(RefIndex::of(&m.elements));
        m.refs_changed();
        m.bump(true);
        m.verify_index("building a model");
        Ok(m)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("model is always serializable")
    }

    /// Load a saved model, re-checking every reference.
    pub fn from_json(s: &str) -> Result<Self, String> {
        let raw: Model = serde_json::from_str(s).map_err(|e| e.to_string())?;
        let mut m = Model::new();
        // Insert in dependency order: an element goes in once its references exist.
        let mut pending: Vec<Element> = raw.elements.into_values().collect();
        while !pending.is_empty() {
            let before = pending.len();
            let mut rest = Vec::new();
            for e in pending {
                if e.references().iter().all(|r| m.elements.contains_key(r)) {
                    m.insert(e).map_err(|e| e.to_string())?;
                } else {
                    rest.push(e);
                }
            }
            if rest.len() == before {
                return Err(format!("{} elements have missing references", rest.len()));
            }
            pending = rest;
        }
        m.drawn = m.revision;
        m.verify_index("loading a model");
        Ok(m)
    }
}

#[cfg(test)]
mod index_tests {
    //! The reference index against a search of the whole model: in every
    //! sample project, through every kind of change, undo and redo, copies
    //! of the model, loading, and an index spoiled on purpose.
    use super::*;
    use crate::{transform, Document, Transaction};

    /// For every element, the index and a search give the same dependents,
    /// in the same order; and the index is the one built from scratch.
    #[track_caller]
    fn agrees(m: &Model, when: &str) {
        m.check_index().unwrap_or_else(|e| panic!("{when}: {e}"));
        for e in m.iter() {
            assert_eq!(
                m.index.by.get(&e.id).cloned().unwrap_or_default(),
                m.dependents_by_search(e.id),
                "{when}: the dependents of {}",
                e.name
            );
        }
    }

    fn houses() -> Vec<(&'static str, Model)> {
        vec![
            ("sample", crate::sample::sample_house()),
            ("layered", crate::sample::layered_house()),
            ("typed", crate::sample::typed_house()),
            ("furnished", crate::sample::furnished_house()),
            ("starter", crate::starter::starter_house()),
            ("garden", crate::garden::garden_house()),
        ]
    }

    /// The same elements, each equal, whatever their order (Undo of a
    /// removal puts the elements back at the end of the order, as it did
    /// before the index: the index follows the order the model has).
    #[track_caller]
    fn same_elements(a: &Model, b: &Model, when: &str) {
        assert_eq!(a.len(), b.len(), "{when}: as many elements");
        for e in b.iter() {
            assert!(a.get(e.id) == Some(e), "{when}: {} the same", e.name);
        }
    }

    fn first(m: &Model, pick: impl Fn(&ElementKind) -> bool) -> ElementId {
        m.iter().find(|e| pick(&e.kind)).unwrap().id
    }

    #[test]
    fn the_index_agrees_with_a_search_in_every_sample_project() {
        for (name, m) in houses() {
            agrees(&m, name);
            let (referred, refs, bytes) = m.ref_index().size();
            assert!(referred > 0 && refs >= referred && bytes > 0, "{name}");
        }
    }

    #[test]
    fn creating_changing_copying_and_deleting_keep_the_index_right() {
        let mut doc = Document::from_model(crate::starter::starter_house());
        let mut states = vec![doc.model().clone()];
        let walls: Vec<ElementId> = doc
            .model()
            .iter()
            .filter(|e| matches!(e.kind, ElementKind::Wall(_)))
            .map(|e| e.id)
            .collect();
        let opening = first(doc.model(), |k| matches!(k, ElementKind::Opening(_)));
        let tag = first(doc.model(), |k| matches!(k, ElementKind::Tag(_)));
        // copied: a wall with its doors and windows and what cuts it
        let set = transform::copy_set(doc.model(), &walls[..3]);
        let originals: Vec<Element> = set
            .iter()
            .map(|id| doc.model().get(*id).unwrap().clone())
            .collect();
        let (copies, dropped) = transform::fresh_copies(doc.model(), &originals);
        assert_eq!(dropped, 0);
        let mut tx = Transaction::new("copy");
        for c in copies {
            tx = tx.insert(c);
        }
        let r0 = doc.model().refs_revision();
        doc.commit(tx).unwrap();
        assert_ne!(
            doc.model().refs_revision(),
            r0,
            "elements in: references changed"
        );
        agrees(doc.model(), "after a copy");
        states.push(doc.model().clone());
        // moved, a new height: the same references, the index untouched
        let r1 = doc.model().refs_revision();
        doc.edit(walls[0], "Move", |e| {
            if let ElementKind::Wall(w) = &mut e.kind {
                w.start.x += 0.5;
                w.end.x += 0.5;
                w.height += 0.1;
            }
        })
        .unwrap();
        assert_eq!(
            doc.model().refs_revision(),
            r1,
            "a move changes no reference"
        );
        agrees(doc.model(), "after a move");
        states.push(doc.model().clone());
        // a door to another wall, a tag to another element: references
        // change, each goes into its new list at its place in the order
        let other = walls
            .iter()
            .copied()
            .find(|w| {
                Some(*w)
                    != match &doc.model().get(opening).unwrap().kind {
                        ElementKind::Opening(o) => Some(o.host),
                        _ => None,
                    }
            })
            .unwrap();
        doc.edit(opening, "Rehost", |e| {
            if let ElementKind::Opening(o) = &mut e.kind {
                o.host = other;
                o.offset = 0.2;
            }
        })
        .unwrap();
        assert_ne!(doc.model().refs_revision(), r1, "a new host");
        agrees(doc.model(), "after a door changed wall");
        assert!(doc.model().dependents(other).contains(&opening));
        states.push(doc.model().clone());
        doc.edit(tag, "Retag", |e| {
            if let ElementKind::Tag(t) = &mut e.kind {
                t.host = other;
            }
        })
        .unwrap();
        agrees(doc.model(), "after a tag changed host");
        states.push(doc.model().clone());
        // deleted, with what hangs on it
        let tx = Transaction::new("delete").remove_cascade(doc.model(), other);
        doc.commit(tx).unwrap();
        assert!(doc.model().get(other).is_none());
        agrees(doc.model(), "after a delete");
        states.push(doc.model().clone());
        // undo every step, then redo every step: each state exact, the
        // index right each time
        for want in states.iter().rev().skip(1) {
            assert!(doc.undo());
            same_elements(doc.model(), want, "after an undo");
            agrees(doc.model(), "after an undo");
        }
        for want in states.iter().skip(1) {
            assert!(doc.redo());
            same_elements(doc.model(), want, "after a redo");
            agrees(doc.model(), "after a redo");
        }
    }

    #[test]
    fn a_failed_transaction_leaves_the_index_as_it_was() {
        let mut doc = Document::from_model(crate::sample::sample_house());
        let before = doc.model().clone();
        let wall = first(doc.model(), |k| matches!(k, ElementKind::Wall(_)));
        // a door on the wall, then the wall's removal without the door:
        // refused, rolled back
        let door = doc
            .model()
            .iter()
            .find(|e| matches!(&e.kind, ElementKind::Opening(o) if o.host == wall))
            .cloned();
        let mut tx = Transaction::new("half");
        let copy = transform::fresh_copies(doc.model(), &[doc.model().get(wall).unwrap().clone()])
            .0
            .remove(0);
        tx = tx.insert(copy);
        tx.ops.push(crate::ops::Op::Remove(
            doc.model().get(wall).unwrap().clone(),
        ));
        assert!(door.is_some(), "the wall has a door");
        assert!(doc.commit(tx).is_err());
        assert!(doc.model() == &before);
        agrees(doc.model(), "after a refused transaction");
    }

    #[test]
    fn a_copy_of_the_model_keeps_its_own_index() {
        let original = crate::starter::starter_house();
        let mut copy = original.clone();
        let wall = first(&copy, |k| matches!(k, ElementKind::Wall(_)));
        let tx = Transaction::new("delete").remove_cascade(&copy, wall);
        tx.apply(&mut copy).unwrap();
        agrees(&copy, "the changed copy");
        agrees(&original, "the original, untouched");
        assert!(!original.dependents(wall).is_empty());
    }

    #[test]
    fn loading_a_saved_model_builds_its_index() {
        for (name, m) in houses() {
            let json = m.to_json();
            let loaded = Model::from_json(&json).unwrap();
            agrees(&loaded, name);
            let raw: Model = serde_json::from_str(&json).unwrap();
            agrees(&raw, name);
            // the same elements in the same order (a float can come back a
            // last digit apart from JSON, as before the index)
            assert!(
                raw.iter().map(|e| e.id).eq(m.iter().map(|e| e.id)),
                "{name}"
            );
            assert!(
                !json.contains("refs_revision") && !json.contains("\"index\""),
                "the index is never saved"
            );
        }
    }

    #[test]
    fn retain_builds_the_index_again() {
        let mut m = crate::starter::starter_house();
        m.retain(|e| !matches!(e.kind, ElementKind::Opening(_) | ElementKind::Tag(_)));
        agrees(&m, "after retain");
    }

    #[test]
    fn an_element_naming_the_same_one_twice_is_one_dependent() {
        let m = crate::sample::sample_house();
        let wall = first(&m, |k| matches!(k, ElementKind::Wall(_)));
        let mut elements = m.elements.clone();
        let join = Element::new(
            "twice",
            ElementKind::Join(crate::joins::JoinRule {
                a: wall,
                b: wall,
                winner: Default::default(),
                cleanup: true,
                corner: Default::default(),
            }),
        );
        elements.insert(join.id, join.clone());
        let index = RefIndex::of(&elements);
        let list = &index.by[&wall];
        assert_eq!(list.iter().filter(|x| **x == join.id).count(), 1);
    }

    #[test]
    fn an_index_out_of_date_is_found() {
        let mut m = crate::starter::starter_house();
        let wall = first(&m, |k| matches!(k, ElementKind::Wall(_)));
        assert!(!m.dependents(wall).is_empty());
        // a dependent forgotten
        Arc::make_mut(&mut m.index).by.get_mut(&wall).unwrap().pop();
        assert!(m.check_index().is_err(), "a forgotten dependent");
        let spoiled = m.clone();
        let looked_up = std::panic::catch_unwind(|| spoiled.dependents(wall));
        assert!(looked_up.is_err(), "a lookup with the index wrong fails");
        let changed = std::panic::catch_unwind(move || {
            let mut m = m;
            let level = first(&m, |k| matches!(k, ElementKind::Level(_)));
            Transaction::new("touch")
                .insert(Element::new(
                    "Level",
                    ElementKind::Level(crate::Level {
                        elevation: 9.0,
                        height: 3.0,
                    }),
                ))
                .apply(&mut m)
                .ok();
            let _ = level;
        });
        assert!(changed.is_err(), "a change with the index wrong fails");
        // in the wrong order
        let mut m = crate::starter::starter_house();
        let (k, list) = m
            .index
            .by
            .iter()
            .find(|(_, v)| v.len() > 2)
            .map(|(k, v)| (*k, v.clone()))
            .unwrap();
        let mut swapped = list.clone();
        swapped.swap(0, 1);
        Arc::make_mut(&mut m.index).by.insert(k, swapped);
        assert!(m.check_index().is_err(), "the order counts");
        // one too many
        let mut m = crate::starter::starter_house();
        Arc::make_mut(&mut m.index)
            .by
            .entry(wall)
            .or_default()
            .push(ElementId::new());
        assert!(m.check_index().is_err(), "a dependent that is not there");
    }
}

#[cfg(test)]
mod listing_tests {
    use super::*;
    use crate::{Document, Transaction};

    /// W-1: moving or reshaping an element leaves how elements are listed;
    /// a new name, a new mark, another class, a level's height, an element
    /// in or out each move the listing revision, and so does undoing them.
    #[test]
    fn the_listing_revision_moves_only_for_what_lists_show() {
        let mut doc = Document::from_model(crate::sample::sample_house());
        let listed = |d: &Document| d.model().listing_revision();
        let first = |d: &Document, f: &dyn Fn(&ElementKind) -> bool| {
            d.model().iter().find(|e| f(&e.kind)).unwrap().clone()
        };
        let wall = first(&doc, &|k| matches!(k, ElementKind::Wall(_)));
        let change = |doc: &mut Document, e: &Element, f: &dyn Fn(&mut Element)| {
            let mut n = e.clone();
            f(&mut n);
            doc.commit(Transaction::new("Change").replace(e.clone(), n))
                .unwrap();
            let r = doc.model().revision();
            (doc.model().get(e.id).unwrap().clone(), r)
        };
        let l0 = listed(&doc);
        let (wall, r) = change(&mut doc, &wall, &|e| {
            if let ElementKind::Wall(w) = &mut e.kind {
                w.start.x += 1.0;
                w.end.x += 1.0;
                w.height += 0.5;
            }
        });
        assert_ne!(r, l0, "the model changed");
        assert_eq!(
            listed(&doc),
            l0,
            "a wall moved and raised: listed as it was"
        );
        let (wall, _) = change(&mut doc, &wall, &|e| e.name.push('!'));
        let l1 = listed(&doc);
        assert_ne!(l1, l0, "renamed");
        let (wall, _) = change(&mut doc, &wall, &|e| e.mark = Some("X1".into()));
        let l2 = listed(&doc);
        assert_ne!(l2, l1, "marked");
        let (_, _) = change(&mut doc, &wall, &|e| {
            if let ElementKind::Wall(w) = &mut e.kind {
                w.curtain = Some(Default::default());
            }
        });
        let l3 = listed(&doc);
        assert_ne!(l3, l2, "a curtain wall now: another class");
        let level = first(&doc, &|k| matches!(k, ElementKind::Level(_)));
        change(&mut doc, &level, &|e| {
            if let ElementKind::Level(l) = &mut e.kind {
                l.elevation += 0.1;
            }
        });
        let l4 = listed(&doc);
        assert_ne!(l4, l3, "a level raised: levels are listed by height");
        assert!(doc.undo());
        assert_ne!(listed(&doc), l4, "undone");
        let e = Element::new("Mark numbering", ElementKind::MarkRules(Default::default()));
        doc.commit(Transaction::new("Add").insert(e)).unwrap();
        assert_ne!(listed(&doc), l4, "an element in");
    }
}
