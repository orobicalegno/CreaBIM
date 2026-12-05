use crate::{Element, ElementId, Model, ModelError, Transaction};
use std::sync::atomic::{AtomicU64, Ordering};

/// Identity of one undo step's content. A new id is issued whenever a step is
/// committed or amended, so a persistence layer can tell which steps changed
/// since it last looked by comparing ids instead of whole transactions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StepId(u64);

impl StepId {
    /// Ids are unique across every document in the process, so a store
    /// mirroring one document never confuses its steps with another's.
    fn next() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        StepId(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

/// One entry of the undo or redo stack.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub id: StepId,
    pub tx: Transaction,
}

impl Step {
    fn new(tx: Transaction) -> Self {
        Self {
            id: StepId::next(),
            tx,
        }
    }
}

/// Identity of one open document (one project), unique in the process:
/// an edit in progress belongs to the document it started in, and never
/// touches another one, even a copy with the same elements and the same
/// step names (V-10).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DocId(u64);

impl DocId {
    fn next() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        DocId(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

/// What a command shows before it is confirmed (P-7 B-1): a copy of the
/// project with the command's change in it. The views draw it; the
/// project, its history, its revision and every copy saved stay as they
/// were until it is kept (one undo step) or dropped.
#[derive(Debug)]
struct Preview {
    id: StepId,
    model: Model,
    tx: Transaction,
}

/// A model plus its edit history. All edits go through [`Document::commit`].
#[derive(Debug)]
pub struct Document {
    id: DocId,
    model: Model,
    undo: Vec<Step>,
    redo: Vec<Step>,
    preview: Option<Preview>,
}

impl Default for Document {
    fn default() -> Self {
        Self {
            id: DocId::next(),
            model: Model::default(),
            undo: vec![],
            redo: vec![],
            preview: None,
        }
    }
}

impl Document {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_model(model: Model) -> Self {
        Self {
            model,
            ..Self::default()
        }
    }

    /// Rebuild a document with its history, e.g. when loading a saved project.
    /// `undo` and `redo` are ordered like the live stacks: the next step to
    /// undo (or redo) is last. Every step is replayed on a scratch copy of the
    /// model first, so a damaged history is reported here rather than making a
    /// later [`Document::undo`] panic.
    pub fn from_parts(
        model: Model,
        undo: Vec<Transaction>,
        redo: Vec<Transaction>,
    ) -> Result<Self, ModelError> {
        let mut scratch = model.clone();
        for tx in undo.iter().rev() {
            tx.inverse().apply(&mut scratch)?;
        }
        for tx in undo.iter().chain(redo.iter().rev()) {
            tx.apply(&mut scratch)?;
        }
        Ok(Self {
            id: DocId::next(),
            model,
            undo: undo.into_iter().map(Step::new).collect(),
            redo: redo.into_iter().map(Step::new).collect(),
            preview: None,
        })
    }

    /// Take the document apart into what [`Document::from_parts`] accepts:
    /// the project as confirmed, without a preview.
    pub fn into_parts(self) -> (Model, Vec<Transaction>, Vec<Transaction>) {
        let txs = |v: Vec<Step>| v.into_iter().map(|s| s.tx).collect();
        (self.model, txs(self.undo), txs(self.redo))
    }

    /// The model as shown: with the preview of a command in progress,
    /// when there is one (see [`Document::preview`]). What the views draw
    /// and the commands work from.
    pub fn model(&self) -> &Model {
        self.preview.as_ref().map_or(&self.model, |p| &p.model)
    }

    /// The project as confirmed, without any preview: what is saved, and
    /// what the history undoes and redoes.
    pub fn confirmed(&self) -> &Model {
        &self.model
    }

    /// Show `tx` applied to the confirmed project (with what keeps walls
    /// in place around it, as [`Document::commit`] does), in place of any
    /// preview shown before. Nothing is committed: no undo step, the
    /// confirmed project untouched. The id names this preview, for
    /// [`Document::keep_preview`] and [`Document::drop_preview`]. Refused,
    /// showing no preview, when `tx` does not apply.
    pub fn preview(&mut self, tx: Transaction) -> Result<StepId, ModelError> {
        self.preview = None;
        let mut model = self.model.clone();
        let mut tx = tx;
        Self::apply_settled_to(&mut model, &mut tx)?;
        let id = StepId::next();
        self.preview = Some(Preview { id, model, tx });
        Ok(id)
    }

    /// The preview shown, if any.
    pub fn preview_id(&self) -> Option<StepId> {
        self.preview.as_ref().map(|p| p.id)
    }

    /// Take back the preview `id`: true when it was the one shown. Any
    /// other preview is left alone.
    pub fn drop_preview(&mut self, id: StepId) -> bool {
        if self.preview_id() != Some(id) {
            return false;
        }
        self.preview = None;
        true
    }

    /// Confirm the preview `id`: the project becomes exactly the model
    /// shown, and the change one undo step (the redo list is cleared, as
    /// by any commit). False, changing nothing, when `id` is not the
    /// preview shown.
    pub fn keep_preview(&mut self, id: StepId) -> bool {
        if self.preview_id() != Some(id) {
            return false;
        }
        let p = self.preview.take().expect("the preview shown");
        if p.tx.ops.is_empty() {
            return true;
        }
        self.model = p.model;
        self.undo.push(Step { id: p.id, tx: p.tx });
        self.redo.clear();
        true
    }

    /// This document's identity (see [`DocId`]).
    pub fn id(&self) -> DocId {
        self.id
    }

    /// The step the next undo takes back, if any.
    pub fn last_step_id(&self) -> Option<StepId> {
        self.undo.last().map(|s| s.id)
    }

    /// The undo stack, oldest first; the next step to undo is last.
    pub fn undo_steps(&self) -> &[Step] {
        &self.undo
    }

    /// The redo stack; the next step to redo is last.
    pub fn redo_steps(&self) -> &[Step] {
        &self.redo
    }

    pub fn commit(&mut self, tx: Transaction) -> Result<(), ModelError> {
        if tx.ops.is_empty() {
            return Ok(());
        }
        // a preview was built on the project as it was
        self.preview = None;
        let mut tx = tx;
        self.apply_settled(&mut tx)?;
        self.undo.push(Step::new(tx));
        self.redo.clear();
        Ok(())
    }

    /// Apply `tx`, then what keeps walls in place around it (location
    /// lines, heights tied to levels; see [`crate::walls`]), added to `tx`
    /// so it all undoes as one step.
    fn apply_settled(&mut self, tx: &mut Transaction) -> Result<(), ModelError> {
        Self::apply_settled_to(&mut self.model, tx)
    }

    /// [`Document::apply_settled`] on `model`: the same for a preview.
    fn apply_settled_to(model: &mut Model, tx: &mut Transaction) -> Result<(), ModelError> {
        let kept = crate::walls::lines_kept(model, tx);
        tx.apply(model)?;
        let levels = crate::walls::touches_walls(tx);
        if !kept.is_empty() || levels {
            let extra = crate::walls::settle(model, &kept, levels);
            if !extra.ops.is_empty() && extra.apply(model).is_ok() {
                tx.ops.extend(extra.ops);
            }
        }
        // instances mark what they now set for themselves (see crate::types)
        if crate::types::touches_instances(tx) {
            let extra = crate::types::settle(model, tx);
            if !extra.ops.is_empty() && extra.apply(model).is_ok() {
                tx.ops.extend(extra.ops);
            }
        }
        // held dimensions move the other end of what moved (the padlock)
        for round in crate::holds::settle(model, tx) {
            if round.apply(model).is_ok() {
                tx.ops.extend(round.ops);
            }
        }
        Ok(())
    }

    /// Convenience: change one element through a closure, as one undo step.
    pub fn edit(
        &mut self,
        id: ElementId,
        label: &str,
        f: impl FnOnce(&mut Element),
    ) -> Result<(), ModelError> {
        let before = self.model.get(id).ok_or(ModelError::NotFound(id))?.clone();
        let mut after = before.clone();
        f(&mut after);
        if after == before {
            return Ok(());
        }
        self.commit(Transaction::new(label).replace(before, after))
    }

    /// Like [`Document::edit`], but merges into the previous undo step when it
    /// edited the same element under the same label. Dragging a value in the
    /// properties panel then undoes in one step, not one per frame.
    pub fn edit_merged(
        &mut self,
        id: ElementId,
        label: &str,
        f: impl FnOnce(&mut Element),
    ) -> Result<(), ModelError> {
        // (walls kept in place by the last edit come after its own op)
        let mergeable = self.redo.is_empty()
            && matches!(self.undo.last(), Some(Step { tx: t, .. }) if t.label == label
                && matches!(t.ops.first(), Some(crate::Op::Replace { after, .. }) if after.id == id)
                && t.ops.iter().all(|o| matches!(o, crate::Op::Replace { .. })));
        if !mergeable {
            return self.edit(id, label, f);
        }
        let current = self.model.get(id).ok_or(ModelError::NotFound(id))?.clone();
        let mut after = current.clone();
        f(&mut after);
        if after == current {
            return Ok(());
        }
        self.commit_merged(Transaction::new(label).replace(current, after))
    }

    /// Commit `tx`, folding it into the last step when that has the same
    /// label and both only replace elements: dragging a value in a field
    /// is then one undo step, even when it changes several elements.
    pub fn commit_merged(&mut self, tx: Transaction) -> Result<(), ModelError> {
        let replaces =
            |t: &Transaction| t.ops.iter().all(|o| matches!(o, crate::Op::Replace { .. }));
        let mergeable = self.redo.is_empty()
            && replaces(&tx)
            && matches!(self.undo.last(), Some(Step { tx: t, .. }) if t.label == tx.label && replaces(t));
        if !mergeable {
            return self.commit(tx);
        }
        if tx.ops.is_empty() {
            return Ok(());
        }
        self.preview = None;
        let mut tx = tx;
        self.apply_settled(&mut tx)?;
        let step = self.undo.last_mut().expect("a step to merge into");
        // what each element was before the first edit, and is now
        let mut befores: Vec<Element> = vec![];
        for o in step.tx.ops.iter().chain(&tx.ops) {
            if let crate::Op::Replace { before, .. } = o {
                if !befores.iter().any(|b| b.id == before.id) {
                    befores.push(before.clone());
                }
            }
        }
        step.tx.ops = befores
            .into_iter()
            .filter_map(|before| {
                let after = self.model.get(before.id)?.clone();
                (after != before).then_some(crate::Op::Replace { before, after })
            })
            .collect();
        step.id = StepId::next();
        if step.tx.ops.is_empty() {
            self.undo.pop();
        }
        Ok(())
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo_label(&self) -> Option<&str> {
        self.undo.last().map(|s| s.tx.label.as_str())
    }

    pub fn redo_label(&self) -> Option<&str> {
        self.redo.last().map(|s| s.tx.label.as_str())
    }

    pub fn undo(&mut self) -> bool {
        let Some(step) = self.undo.pop() else {
            return false;
        };
        self.preview = None;
        step.tx
            .inverse()
            .apply(&mut self.model)
            .expect("undoing a committed transaction cannot fail");
        self.redo.push(step);
        true
    }

    /// Take back step `step` for good, without offering it for redo, only
    /// if it is the last step: an edit in progress removes its own preview
    /// this way, and never a step made by anything else, whatever its name
    /// (V-01). False, and nothing changes, when `step` is not the last.
    pub fn discard_step(&mut self, step: StepId) -> bool {
        if self.last_step_id() != Some(step) {
            return false;
        }
        self.discard_last()
    }

    /// Take back the last edit for good, without offering it for redo: for
    /// a drag or a keyboard move that was cancelled.
    pub fn discard_last(&mut self) -> bool {
        let Some(tx) = self.undo.pop() else {
            return false;
        };
        self.preview = None;
        tx.tx
            .inverse()
            .apply(&mut self.model)
            .expect("undoing a committed transaction cannot fail");
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(step) = self.redo.pop() else {
            return false;
        };
        self.preview = None;
        step.tx
            .apply(&mut self.model)
            .expect("redoing an undone transaction cannot fail");
        self.undo.push(step);
        true
    }
}
