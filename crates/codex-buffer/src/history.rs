//! Reversible transactional undo/redo history for text buffers.

use std::ops::Range;
use std::time::Instant;

/// A single atomic text modification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    /// Character range replaced.
    pub range: Range<usize>,
    /// Text inserted into the range.
    pub inserted: String,
    /// Text deleted from the range (stored to enable clean undo).
    pub deleted: String,
}

impl Edit {
    /// Creates a new `Edit`.
    pub fn new(
        range: Range<usize>,
        inserted: impl Into<String>,
        deleted: impl Into<String>,
    ) -> Self {
        Self {
            range,
            inserted: inserted.into(),
            deleted: deleted.into(),
        }
    }

    /// Computes the inverse of this edit (swapping inserted and deleted).
    pub fn inverse(&self) -> Self {
        let new_end = self.range.start + self.inserted.chars().count();
        Self {
            range: self.range.start..new_end,
            inserted: self.deleted.clone(),
            deleted: self.inserted.clone(),
        }
    }
}

/// A transaction containing one or more edits that must be applied and undone atomically.
#[derive(Debug, Clone)]
pub struct Transaction {
    /// Ordered edits in this transaction.
    pub edits: Vec<Edit>,
    /// Timestamp when this transaction was created.
    pub timestamp: Instant,
}

impl Transaction {
    /// Creates a transaction with a single edit.
    pub fn single(edit: Edit) -> Self {
        Self {
            edits: vec![edit],
            timestamp: Instant::now(),
        }
    }

    /// Creates an inverted transaction to reverse all changes in reverse order.
    pub fn inverse(&self) -> Self {
        let mut inverted_edits = Vec::with_capacity(self.edits.len());
        for edit in self.edits.iter().rev() {
            inverted_edits.push(edit.inverse());
        }
        Self {
            edits: inverted_edits,
            timestamp: Instant::now(),
        }
    }
}

/// Transactional history managing undo and redo stacks.
#[derive(Debug, Default)]
pub struct History {
    undo_stack: Vec<Transaction>,
    redo_stack: Vec<Transaction>,
}

impl History {
    /// Creates an empty history.
    pub fn new() -> Self {
        Self::default()
    }

    /// Pushes a new transaction onto the undo stack and clears the redo stack.
    pub fn push(&mut self, transaction: Transaction) {
        // Simple typing batching: if last edit was a single character append within 300ms, could batch
        self.undo_stack.push(transaction);
        self.redo_stack.clear();
    }

    /// Pops the last transaction from the undo stack and returns it.
    pub fn pop_undo(&mut self) -> Option<Transaction> {
        let tx = self.undo_stack.pop()?;
        let inverse = tx.inverse();
        self.redo_stack.push(tx);
        Some(inverse)
    }

    /// Pops the last transaction from the redo stack and returns it.
    pub fn pop_redo(&mut self) -> Option<Transaction> {
        let tx = self.redo_stack.pop()?;
        self.undo_stack.push(tx.clone());
        Some(tx)
    }

    /// Returns `true` if undo is available.
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// Returns `true` if redo is available.
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    /// Clears both undo and redo stacks.
    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }
}
