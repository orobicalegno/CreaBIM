//! What is selected: one active element (the one Properties shows and
//! handles grab) and any others picked with it. Edits that make sense for
//! many elements (delete, move, rotate, scale, copy, hide) take them all.

use creabim_core::ElementId;
use indexmap::IndexSet;

/// The selection keeps its order (what was picked first comes first, the
/// active element last in [`Selection::all`]) and answers "is it
/// selected?" at once, however many are selected: the others are an
/// ordered set, not a list searched through (P-2 in docs/prestazioni).
#[derive(Clone, Debug, Default)]
pub struct Selection {
    /// The element Properties shows and handles act on.
    pub active: Option<ElementId>,
    /// Everything else selected with it, oldest first, each once, never
    /// the active one.
    others: IndexSet<ElementId>,
}

/// Two selections are the same with the same active element and the same
/// others in the same order, as when the others were a list.
impl PartialEq for Selection {
    fn eq(&self, other: &Self) -> bool {
        self.active == other.active && self.others.iter().eq(other.others.iter())
    }
}

impl Eq for Selection {}

impl Selection {
    /// Select only `id`.
    pub fn only(&mut self, id: ElementId) {
        self.active = Some(id);
        self.others.clear();
    }

    /// Select only `id`, or nothing.
    pub fn set(&mut self, id: Option<ElementId>) {
        self.active = id;
        self.others.clear();
    }

    pub fn clear(&mut self) {
        self.set(None);
    }

    pub fn is_empty(&self) -> bool {
        self.active.is_none()
    }

    pub fn is_some(&self) -> bool {
        self.active.is_some()
    }

    pub fn len(&self) -> usize {
        self.active.map_or(0, |_| 1 + self.others.len())
    }

    /// Is `id` selected? At once, however many are.
    pub fn contains(&self, id: ElementId) -> bool {
        self.active == Some(id) || self.others.contains(&id)
    }

    /// The others, oldest first (without the active element).
    pub fn others(&self) -> impl Iterator<Item = ElementId> + '_ {
        self.others.iter().copied()
    }

    /// Anything selected besides the active element?
    pub fn has_others(&self) -> bool {
        !self.others.is_empty()
    }

    /// Everything selected, the active element last.
    pub fn all(&self) -> Vec<ElementId> {
        let mut v: Vec<ElementId> = self.others.iter().copied().collect();
        v.extend(self.active);
        v
    }

    /// Shift+click: add `id` and make it active, or take it out if it was
    /// already selected.
    pub fn toggle(&mut self, id: ElementId) {
        if self.active == Some(id) {
            self.active = self.others.pop();
        } else if self.others.shift_remove(&id) {
            // taken out, the order of the rest kept
        } else {
            if let Some(a) = self.active {
                self.others.insert(a);
            }
            self.active = Some(id);
        }
    }

    /// Select `ids` (from a box), adding to what is selected when `add`.
    /// The last one becomes active unless something already was.
    pub fn extend(&mut self, ids: impl IntoIterator<Item = ElementId>, add: bool) {
        if !add {
            self.clear();
        }
        for id in ids {
            if self.contains(id) {
                continue;
            }
            match self.active {
                None => self.active = Some(id),
                Some(_) => {
                    self.others.insert(id);
                }
            }
        }
    }

    /// Drop ids that are no longer in the model.
    pub fn retain(&mut self, keep: impl Fn(ElementId) -> bool) {
        self.others.retain(|id| keep(*id));
        if self.active.is_some_and(|a| !keep(a)) {
            self.active = self.others.pop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The selection as it was before P-2, its others a list: what the
    /// ordered set must behave exactly as.
    #[derive(Default)]
    struct ListSelection {
        active: Option<ElementId>,
        others: Vec<ElementId>,
    }

    impl ListSelection {
        fn contains(&self, id: ElementId) -> bool {
            self.active == Some(id) || self.others.contains(&id)
        }
        fn all(&self) -> Vec<ElementId> {
            let mut v = self.others.clone();
            v.extend(self.active);
            v
        }
        fn toggle(&mut self, id: ElementId) {
            if self.active == Some(id) {
                self.active = self.others.pop();
            } else if let Some(i) = self.others.iter().position(|o| *o == id) {
                self.others.remove(i);
            } else {
                self.others.extend(self.active);
                self.active = Some(id);
            }
        }
        fn extend(&mut self, ids: &[ElementId], add: bool) {
            if !add {
                self.active = None;
                self.others.clear();
            }
            for id in ids {
                if self.contains(*id) {
                    continue;
                }
                match self.active {
                    None => self.active = Some(*id),
                    Some(_) => self.others.push(*id),
                }
            }
        }
        fn retain(&mut self, keep: impl Fn(ElementId) -> bool) {
            self.others.retain(|id| keep(*id));
            if self.active.is_some_and(|a| !keep(a)) {
                self.active = self.others.pop();
            }
        }
    }

    #[test]
    fn the_ordered_set_behaves_exactly_as_the_list_did() {
        // thousands of clicks, Shift+clicks, boxes, deletions, in a
        // pseudo-random order: after each, the same selection, the same
        // order, the same active element, the same answers
        let ids: Vec<ElementId> = (0..40).map(|_| ElementId::new()).collect();
        let (mut new, mut old) = (Selection::default(), ListSelection::default());
        let mut seed = 12345u64;
        let mut next = |n: usize| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) as usize % n
        };
        for step in 0..5000 {
            match next(6) {
                0 => {
                    let id = ids[next(ids.len())];
                    new.only(id);
                    old.active = Some(id);
                    old.others.clear();
                }
                1 | 2 => {
                    let id = ids[next(ids.len())];
                    new.toggle(id);
                    old.toggle(id);
                }
                3 => {
                    let k = next(12);
                    let from = next(ids.len() - k);
                    let add = next(2) == 0;
                    new.extend(ids[from..from + k].iter().copied(), add);
                    old.extend(&ids[from..from + k], add);
                }
                4 => {
                    let gone = ids[next(ids.len())];
                    new.retain(|id| id != gone);
                    old.retain(|id| id != gone);
                }
                _ => {
                    new.clear();
                    old.active = None;
                    old.others.clear();
                }
            }
            assert_eq!(new.active, old.active, "step {step}: the active one");
            assert_eq!(new.all(), old.all(), "step {step}: the order");
            assert_eq!(new.len(), old.all().len(), "step {step}: how many");
            assert_eq!(new.others().collect::<Vec<_>>(), old.others, "step {step}");
            assert_eq!(new.has_others(), !old.others.is_empty());
            for id in &ids {
                assert_eq!(new.contains(*id), old.contains(*id), "step {step}");
            }
        }
    }

    #[test]
    fn two_selections_differ_in_their_order() {
        let (a, b, c) = (ElementId::new(), ElementId::new(), ElementId::new());
        let mut x = Selection::default();
        x.extend([a, b, c], false);
        let mut y = Selection::default();
        y.extend([a, c, b], false);
        assert!(
            x != y,
            "the same elements in another order differ, as before"
        );
        let mut z = Selection::default();
        z.extend([a, b, c], false);
        assert!(x == z);
    }

    #[test]
    fn shift_clicks_add_and_remove() {
        let (a, b, c) = (ElementId::new(), ElementId::new(), ElementId::new());
        let mut s = Selection::default();
        s.only(a);
        s.toggle(b);
        s.toggle(c);
        assert_eq!(s.active, Some(c));
        assert_eq!(s.all(), vec![a, b, c]);
        s.toggle(c);
        assert_eq!(s.active, Some(b));
        s.toggle(a);
        assert_eq!(s.all(), vec![b]);
        s.extend([a, b, c], true);
        assert_eq!(s.len(), 3);
        s.extend([c], false);
        assert_eq!(s.all(), vec![c]);
    }
}
