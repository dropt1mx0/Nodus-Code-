//! Codex Editor — Unified editor state model, multi-cursor navigation, coordinate resolution, and editing operations.

pub mod selection;

use codex_buffer::TextBuffer;
use codex_config::EditorConfig;
use codex_core::{EditorId, Position};
pub use selection::Selection;
use std::ops::Range;

/// Motions for moving cursor positions across buffer text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorMotion {
    Left,
    Right,
    Up,
    Down,
    LineStart,
    LineEnd,
    WordLeft,
    WordRight,
    FileStart,
    FileEnd,
}

/// The authoritative editor state model combining text buffer, cursors, and viewport.
#[derive(Debug)]
pub struct EditorState {
    id: EditorId,
    buffer: TextBuffer,
    selections: Vec<Selection>,
    config: EditorConfig,
    scroll_top_line: usize,
    viewport_lines: usize,
}

impl Default for EditorState {
    fn default() -> Self {
        Self::new(TextBuffer::new(), EditorConfig::default())
    }
}

impl EditorState {
    /// Creates a new `EditorState` wrapping a `TextBuffer`.
    pub fn new(buffer: TextBuffer, config: EditorConfig) -> Self {
        Self {
            id: EditorId::next(),
            buffer,
            selections: vec![Selection::point(0)],
            config,
            scroll_top_line: 0,
            viewport_lines: 30,
        }
    }

    /// Creates an `EditorState` with initial text.
    pub fn from_str(text: &str) -> Self {
        Self::new(TextBuffer::from_str(text), EditorConfig::default())
    }

    /// Editor ID.
    pub fn id(&self) -> EditorId {
        self.id
    }

    /// Access to the underlying text buffer.
    pub fn buffer(&self) -> &TextBuffer {
        &self.buffer
    }

    /// Mutable access to the underlying text buffer.
    pub fn buffer_mut(&mut self) -> &mut TextBuffer {
        &mut self.buffer
    }

    /// Access to the editor configuration.
    pub fn config(&self) -> &EditorConfig {
        &self.config
    }

    /// Mutable access to the editor configuration.
    pub fn config_mut(&mut self) -> &mut EditorConfig {
        &mut self.config
    }

    /// Access to active selections.
    pub fn selections(&self) -> &[Selection] {
        &self.selections
    }

    /// Primary cursor selection (first selection).
    pub fn primary_selection(&self) -> Selection {
        self.selections.first().copied().unwrap_or(Selection::point(0))
    }

    /// Primary cursor character offset.
    pub fn cursor_offset(&self) -> usize {
        self.primary_selection().cursor
    }

    /// Primary cursor (line, column) position.
    pub fn cursor_position(&self) -> Position {
        self.buffer.char_to_position(self.cursor_offset())
    }

    /// Sets selections, ensuring at least one selection exists and all are clamped to buffer bounds.
    pub fn set_selections(&mut self, mut selections: Vec<Selection>) {
        if selections.is_empty() {
            selections.push(Selection::point(0));
        }
        let max_len = self.buffer.len_chars();
        for sel in &mut selections {
            sel.anchor = sel.anchor.min(max_len);
            sel.cursor = sel.cursor.min(max_len);
        }
        self.selections = selections;
        self.scroll_to_cursor();
    }

    /// Viewport scroll top line index.
    pub fn scroll_top_line(&self) -> usize {
        self.scroll_top_line
    }

    /// Sets the viewport height in visible lines.
    pub fn set_viewport_lines(&mut self, lines: usize) {
        self.viewport_lines = lines.max(1);
        self.scroll_to_cursor();
    }

    /// Returns the currently visible line range `[start_line..end_line]`.
    pub fn visible_line_range(&self) -> Range<usize> {
        let total = self.buffer.len_lines();
        let start = self.scroll_top_line.min(total);
        let end = (start + self.viewport_lines).min(total);
        start..end
    }

    /// Scrolls viewport vertically.
    pub fn scroll_by(&mut self, delta_lines: isize) {
        let total = self.buffer.len_lines();
        if delta_lines < 0 {
            self.scroll_top_line = self.scroll_top_line.saturating_sub((-delta_lines) as usize);
        } else {
            self.scroll_top_line = (self.scroll_top_line + delta_lines as usize).min(total.saturating_sub(1));
        }
    }

    /// Ensures the primary cursor is visible within the viewport.
    pub fn scroll_to_cursor(&mut self) {
        let cursor_line = self.cursor_position().line;
        if cursor_line < self.scroll_top_line {
            self.scroll_top_line = cursor_line;
        } else if cursor_line >= self.scroll_top_line + self.viewport_lines {
            self.scroll_top_line = cursor_line.saturating_sub(self.viewport_lines - 1);
        }
    }

    /// Inserts text at each selection.
    pub fn insert_text(&mut self, text: &str) {
        // Process selections in reverse order so character offsets do not invalidate upcoming edits
        let mut new_selections = Vec::with_capacity(self.selections.len());
        let text_char_count = text.chars().count();

        // Sort selections by start offset descending
        let mut sorted_sels = self.selections.clone();
        sorted_sels.sort_by_key(|s| std::cmp::Reverse(s.range().start));

        for sel in sorted_sels {
            let range = sel.range();
            self.buffer.edit(range.clone(), text);
            let new_cursor = range.start + text_char_count;
            new_selections.push(Selection::point(new_cursor));
        }

        new_selections.reverse();
        self.set_selections(new_selections);
    }

    /// Deletes text backward (Backspace).
    pub fn backspace(&mut self) {
        let mut new_selections = Vec::with_capacity(self.selections.len());
        let mut sorted_sels = self.selections.clone();
        sorted_sels.sort_by_key(|s| std::cmp::Reverse(s.range().start));

        for sel in sorted_sels {
            if sel.is_empty() {
                if sel.cursor > 0 {
                    let prev = sel.cursor - 1;
                    self.buffer.edit(prev..sel.cursor, "");
                    new_selections.push(Selection::point(prev));
                } else {
                    new_selections.push(sel);
                }
            } else {
                let range = sel.range();
                self.buffer.edit(range.clone(), "");
                new_selections.push(Selection::point(range.start));
            }
        }

        new_selections.reverse();
        self.set_selections(new_selections);
    }

    /// Deletes text forward (Delete).
    pub fn delete_forward(&mut self) {
        let mut new_selections = Vec::with_capacity(self.selections.len());
        let mut sorted_sels = self.selections.clone();
        sorted_sels.sort_by_key(|s| std::cmp::Reverse(s.range().start));

        for sel in sorted_sels {
            if sel.is_empty() {
                if sel.cursor < self.buffer.len_chars() {
                    self.buffer.edit(sel.cursor..sel.cursor + 1, "");
                    new_selections.push(sel);
                } else {
                    new_selections.push(sel);
                }
            } else {
                let range = sel.range();
                self.buffer.edit(range.clone(), "");
                new_selections.push(Selection::point(range.start));
            }
        }

        new_selections.reverse();
        self.set_selections(new_selections);
    }

    /// Moves cursors according to the specified motion.
    pub fn move_cursors(&mut self, motion: CursorMotion, select: bool) {
        let mut new_selections = Vec::with_capacity(self.selections.len());
        for sel in &self.selections {
            let target_cursor = self.resolve_motion(sel.cursor, motion);
            let anchor = if select { sel.anchor } else { target_cursor };
            new_selections.push(Selection::new(anchor, target_cursor));
        }
        self.set_selections(new_selections);
    }

    /// Selects all text in the buffer.
    pub fn select_all(&mut self) {
        self.set_selections(vec![Selection::new(0, self.buffer.len_chars())]);
    }

    /// Undoes the last edit and clamps cursors to buffer length.
    pub fn undo(&mut self) -> bool {
        let result = self.buffer.undo();
        if result {
            self.set_selections(self.selections.clone());
        }
        result
    }

    /// Redoes the previously undone edit.
    pub fn redo(&mut self) -> bool {
        let result = self.buffer.redo();
        if result {
            self.set_selections(self.selections.clone());
        }
        result
    }

    /// Resolves target character offset for a motion from a starting offset.
    fn resolve_motion(&self, cursor: usize, motion: CursorMotion) -> usize {
        let len = self.buffer.len_chars();
        let pos = self.buffer.char_to_position(cursor);

        match motion {
            CursorMotion::Left => cursor.saturating_sub(1),
            CursorMotion::Right => (cursor + 1).min(len),
            CursorMotion::Up => {
                if pos.line == 0 {
                    0
                } else {
                    let prev_line = pos.line - 1;
                    self.buffer.position_to_char(Position::new(prev_line, pos.column))
                }
            }
            CursorMotion::Down => {
                if pos.line + 1 >= self.buffer.len_lines() {
                    len
                } else {
                    let next_line = pos.line + 1;
                    self.buffer.position_to_char(Position::new(next_line, pos.column))
                }
            }
            CursorMotion::LineStart => {
                self.buffer.position_to_char(Position::new(pos.line, 0))
            }
            CursorMotion::LineEnd => {
                let line_len = self.buffer.line_len_chars(pos.line);
                self.buffer.position_to_char(Position::new(pos.line, line_len))
            }
            CursorMotion::FileStart => 0,
            CursorMotion::FileEnd => len,
            CursorMotion::WordLeft => self.find_word_boundary_left(cursor),
            CursorMotion::WordRight => self.find_word_boundary_right(cursor),
        }
    }

    fn find_word_boundary_left(&self, start: usize) -> usize {
        if start == 0 {
            return 0;
        }
        let mut idx = start - 1;
        // Skip leading whitespace if starting on whitespace
        while idx > 0 && self.buffer.char_at(idx).map_or(false, |c| c.is_whitespace()) {
            idx -= 1;
        }
        // Move backward through word or punctuation
        let is_alphanumeric = self.buffer.char_at(idx).map_or(false, |c| c.is_alphanumeric() || c == '_');
        while idx > 0 {
            let prev_c = self.buffer.char_at(idx - 1);
            if is_alphanumeric {
                if !prev_c.map_or(false, |c| c.is_alphanumeric() || c == '_') {
                    break;
                }
            } else {
                if prev_c.map_or(false, |c| c.is_alphanumeric() || c == '_' || c.is_whitespace()) {
                    break;
                }
            }
            idx -= 1;
        }
        idx
    }

    fn find_word_boundary_right(&self, start: usize) -> usize {
        let len = self.buffer.len_chars();
        if start >= len {
            return len;
        }
        let mut idx = start;
        let is_alphanumeric = self.buffer.char_at(idx).map_or(false, |c| c.is_alphanumeric() || c == '_');
        while idx < len {
            let c = self.buffer.char_at(idx);
            if is_alphanumeric {
                if !c.map_or(false, |c| c.is_alphanumeric() || c == '_') {
                    break;
                }
            } else {
                if c.map_or(false, |c| c.is_alphanumeric() || c == '_' || c.is_whitespace()) {
                    break;
                }
            }
            idx += 1;
        }
        // Skip trailing whitespace
        while idx < len && self.buffer.char_at(idx).map_or(false, |c| c.is_whitespace() && c != '\n') {
            idx += 1;
        }
        idx
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_editor_typing_and_backspace() {
        let mut ed = EditorState::from_str("hello");
        ed.set_selections(vec![Selection::point(5)]);

        ed.insert_text(" world");
        assert_eq!(ed.buffer().to_string(), "hello world");
        assert_eq!(ed.cursor_offset(), 11);

        ed.backspace();
        assert_eq!(ed.buffer().to_string(), "hello worl");
        assert_eq!(ed.cursor_offset(), 10);
    }

    #[test]
    fn test_editor_motions() {
        let mut ed = EditorState::from_str("line 1\nline 2\nline 3");
        ed.set_selections(vec![Selection::point(0)]);

        ed.move_cursors(CursorMotion::Down, false);
        assert_eq!(ed.cursor_position(), Position::new(1, 0));

        ed.move_cursors(CursorMotion::LineEnd, false);
        assert_eq!(ed.cursor_position(), Position::new(1, 6));

        ed.move_cursors(CursorMotion::Up, false);
        assert_eq!(ed.cursor_position(), Position::new(0, 6));
    }

    #[test]
    fn test_editor_selection_and_replacement() {
        let mut ed = EditorState::from_str("The quick brown fox");
        ed.set_selections(vec![Selection::new(4, 9)]); // "quick"
        assert!(!ed.primary_selection().is_empty());

        ed.insert_text("slow");
        assert_eq!(ed.buffer().to_string(), "The slow brown fox");
        assert_eq!(ed.cursor_offset(), 8);
    }

    #[test]
    fn test_editor_undo_redo() {
        let mut ed = EditorState::from_str("original");
        ed.set_selections(vec![Selection::point(8)]);
        ed.insert_text(" text");
        assert_eq!(ed.buffer().to_string(), "original text");

        assert!(ed.undo());
        assert_eq!(ed.buffer().to_string(), "original");

        assert!(ed.redo());
        assert_eq!(ed.buffer().to_string(), "original text");
    }
}
