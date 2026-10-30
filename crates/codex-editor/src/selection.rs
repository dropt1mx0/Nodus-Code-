//! Selection and cursor primitives for CodeX editor engine.

use std::ops::Range;

/// Represents a cursor position or text selection range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    /// Character offset where the selection started (anchor).
    pub anchor: usize,
    /// Character offset where the active cursor currently is (head).
    pub cursor: usize,
}

impl Selection {
    /// Creates a point selection (cursor with no selected text).
    pub const fn point(offset: usize) -> Self {
        Self {
            anchor: offset,
            cursor: offset,
        }
    }

    /// Creates a selection range with explicit anchor and cursor.
    pub const fn new(anchor: usize, cursor: usize) -> Self {
        Self { anchor, cursor }
    }

    /// Returns `true` if this selection is a single cursor with no selected text.
    pub fn is_empty(&self) -> bool {
        self.anchor == self.cursor
    }

    /// Returns the normalized [start, end) character range of this selection.
    pub fn range(&self) -> Range<usize> {
        let start = self.anchor.min(self.cursor);
        let end = self.anchor.max(self.cursor);
        start..end
    }

    /// Returns `true` if the selection direction is reversed (cursor is before anchor).
    pub fn is_reversed(&self) -> bool {
        self.cursor < self.anchor
    }

    /// Collapses this selection to a point at the cursor.
    pub fn collapse(&self) -> Self {
        Self::point(self.cursor)
    }

    /// Collapses this selection to its start boundary.
    pub fn collapse_to_start(&self) -> Self {
        Self::point(self.anchor.min(self.cursor))
    }

    /// Collapses this selection to its end boundary.
    pub fn collapse_to_end(&self) -> Self {
        Self::point(self.anchor.max(self.cursor))
    }
}
