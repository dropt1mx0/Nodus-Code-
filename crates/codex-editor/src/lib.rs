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
    PageUp,
    PageDown,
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
    preferred_column: Option<usize>,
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
            preferred_column: None,
        }
    }

    /// Creates an `EditorState` with initial text.
    #[allow(clippy::should_implement_trait)]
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
        self.selections
            .first()
            .copied()
            .unwrap_or(Selection::point(0))
    }

    /// Primary cursor character offset.
    pub fn cursor_offset(&self) -> usize {
        self.primary_selection().cursor
    }

    /// Primary cursor (line, column) position.
    pub fn cursor_position(&self) -> Position {
        self.buffer.char_to_position(self.cursor_offset())
    }

    /// Returns the preferred horizontal column (if active).
    pub fn preferred_column(&self) -> Option<usize> {
        self.preferred_column
    }

    /// Sets the preferred horizontal column.
    pub fn set_preferred_column(&mut self, col: Option<usize>) {
        self.preferred_column = col;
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

    /// Returns the viewport height in lines.
    pub fn viewport_lines(&self) -> usize {
        self.viewport_lines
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
            self.scroll_top_line =
                (self.scroll_top_line + delta_lines as usize).min(total.saturating_sub(1));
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

    /// Inserts text at each selection (replacing any selected range).
    pub fn insert_text(&mut self, text: &str) {
        self.preferred_column = None;
        let mut new_selections = Vec::with_capacity(self.selections.len());
        let text_char_count = text.chars().count();

        // Sort selections by start offset descending so earlier offsets remain valid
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

    /// Inserts a newline preserving leading indentation of the current line.
    pub fn insert_newline_with_indent(&mut self) {
        let pos = self.cursor_position();
        let mut indent = String::new();
        if let Some(line) = self.buffer.line(pos.line) {
            for c in line.chars() {
                if c == ' ' || c == '\t' {
                    indent.push(c);
                } else {
                    break;
                }
            }
        }
        let text = format!("\n{}", indent);
        self.insert_text(&text);
    }

    /// Deletes text backward (Backspace).
    pub fn backspace(&mut self) {
        self.preferred_column = None;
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
        self.preferred_column = None;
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

    /// Returns the selected text of the primary selection (or empty if none).
    pub fn selected_text(&self) -> String {
        let sel = self.primary_selection();
        if sel.is_empty() {
            String::new()
        } else {
            self.buffer.slice_to_string(sel.range())
        }
    }

    /// Deletes the currently selected text.
    pub fn delete_selection(&mut self) {
        let sel = self.primary_selection();
        if !sel.is_empty() {
            let range = sel.range();
            self.buffer.edit(range.clone(), "");
            self.preferred_column = None;
            self.set_selections(vec![Selection::point(range.start)]);
        }
    }

    /// Prepares text to be copied to the clipboard.
    /// If text is selected, returns that text. If selection is empty, returns the current line.
    pub fn copy_selection(&self) -> Option<String> {
        let sel = self.primary_selection();
        if !sel.is_empty() {
            Some(self.buffer.slice_to_string(sel.range()))
        } else {
            let pos = self.cursor_position();
            let line_start = self.buffer.position_to_char(Position::new(pos.line, 0));
            let line_end = if pos.line + 1 < self.buffer.len_lines() {
                self.buffer.position_to_char(Position::new(pos.line + 1, 0))
            } else {
                self.buffer.len_chars()
            };
            if line_start < line_end {
                let mut text = self.buffer.slice_to_string(line_start..line_end);
                if !text.ends_with('\n') {
                    text.push('\n');
                }
                Some(text)
            } else {
                None
            }
        }
    }

    /// Cuts the selected text (or current line if no selection), updating buffer and history.
    pub fn cut_selection(&mut self) -> Option<String> {
        let sel = self.primary_selection();
        if !sel.is_empty() {
            let text = self.buffer.slice_to_string(sel.range());
            self.delete_selection();
            Some(text)
        } else {
            let pos = self.cursor_position();
            let line_start = self.buffer.position_to_char(Position::new(pos.line, 0));
            let line_end = if pos.line + 1 < self.buffer.len_lines() {
                self.buffer.position_to_char(Position::new(pos.line + 1, 0))
            } else {
                self.buffer.len_chars()
            };
            if line_start < line_end {
                let text = self.buffer.slice_to_string(line_start..line_end);
                self.buffer.edit(line_start..line_end, "");
                self.preferred_column = None;
                self.set_selections(vec![Selection::point(line_start)]);
                Some(text)
            } else {
                None
            }
        }
    }

    /// Pastes text at cursor positions, replacing active selections.
    pub fn paste_text(&mut self, text: &str) {
        self.insert_text(text);
    }

    /// Moves cursors according to the specified motion.
    pub fn move_cursors(&mut self, motion: CursorMotion, select: bool) {
        let is_vertical = matches!(
            motion,
            CursorMotion::Up | CursorMotion::Down | CursorMotion::PageUp | CursorMotion::PageDown
        );

        if !is_vertical {
            self.preferred_column = None;
        }

        let current_selections = self.selections.clone();
        let mut new_selections = Vec::with_capacity(current_selections.len());
        for sel in current_selections {
            // When moving Left/Right without Shift while a selection is active, collapse to selection boundary
            if !select && !sel.is_empty() {
                match motion {
                    CursorMotion::Left => {
                        let target = sel.range().start;
                        new_selections.push(Selection::point(target));
                        continue;
                    }
                    CursorMotion::Right => {
                        let target = sel.range().end;
                        new_selections.push(Selection::point(target));
                        continue;
                    }
                    _ => {}
                }
            }

            let target_cursor = self.resolve_motion(sel.cursor, motion);
            let anchor = if select { sel.anchor } else { target_cursor };
            new_selections.push(Selection::new(anchor, target_cursor));
        }

        self.set_selections(new_selections);
    }

    /// Selects all text in the buffer.
    pub fn select_all(&mut self) {
        self.preferred_column = None;
        self.set_selections(vec![Selection::new(0, self.buffer.len_chars())]);
    }

    /// Selects the word at the given character offset.
    pub fn select_word_at(&mut self, char_idx: usize) {
        self.preferred_column = None;
        let range = self.word_range_at(char_idx);
        self.set_selections(vec![Selection::new(range.start, range.end)]);
    }

    /// Selects the entire line at `line_idx`.
    pub fn select_line_at(&mut self, line_idx: usize) {
        self.preferred_column = None;
        if self.buffer.len_lines() == 0 {
            self.set_selections(vec![Selection::point(0)]);
            return;
        }
        let line = line_idx.min(self.buffer.len_lines().saturating_sub(1));
        let start = self.buffer.position_to_char(Position::new(line, 0));
        let end = if line + 1 < self.buffer.len_lines() {
            self.buffer.position_to_char(Position::new(line + 1, 0))
        } else {
            self.buffer.len_chars()
        };
        self.set_selections(vec![Selection::new(start, end)]);
    }

    /// Calculates the word range around `char_idx`.
    pub fn word_range_at(&self, char_idx: usize) -> Range<usize> {
        let len = self.buffer.len_chars();
        if len == 0 {
            return 0..0;
        }
        let idx = char_idx.min(len.saturating_sub(1));
        let c = match self.buffer.char_at(idx) {
            Some(c) => c,
            None => return 0..0,
        };

        if c.is_alphanumeric() || c == '_' {
            let mut start = idx;
            while start > 0 {
                if let Some(prev) = self.buffer.char_at(start - 1) {
                    if prev.is_alphanumeric() || prev == '_' {
                        start -= 1;
                        continue;
                    }
                }
                break;
            }
            let mut end = idx + 1;
            while end < len {
                if let Some(next) = self.buffer.char_at(end) {
                    if next.is_alphanumeric() || next == '_' {
                        end += 1;
                        continue;
                    }
                }
                break;
            }
            start..end
        } else if c.is_whitespace() {
            let mut start = idx;
            while start > 0 {
                if let Some(prev) = self.buffer.char_at(start - 1) {
                    if prev.is_whitespace() && prev != '\n' && prev != '\r' {
                        start -= 1;
                        continue;
                    }
                }
                break;
            }
            let mut end = idx + 1;
            while end < len {
                if let Some(next) = self.buffer.char_at(end) {
                    if next.is_whitespace() && next != '\n' && next != '\r' {
                        end += 1;
                        continue;
                    }
                }
                break;
            }
            start..end
        } else {
            // Punctuation
            let mut start = idx;
            while start > 0 {
                if let Some(prev) = self.buffer.char_at(start - 1) {
                    if !prev.is_alphanumeric() && prev != '_' && !prev.is_whitespace() {
                        start -= 1;
                        continue;
                    }
                }
                break;
            }
            let mut end = idx + 1;
            while end < len {
                if let Some(next) = self.buffer.char_at(end) {
                    if !next.is_alphanumeric() && next != '_' && !next.is_whitespace() {
                        end += 1;
                        continue;
                    }
                }
                break;
            }
            start..end
        }
    }

    /// Undoes the last edit and clamps cursors to buffer length.
    pub fn undo(&mut self) -> bool {
        self.preferred_column = None;
        let result = self.buffer.undo();
        if result {
            self.set_selections(self.selections.clone());
        }
        result
    }

    /// Redoes the previously undone edit.
    pub fn redo(&mut self) -> bool {
        self.preferred_column = None;
        let result = self.buffer.redo();
        if result {
            self.set_selections(self.selections.clone());
        }
        result
    }

    /// Resolves target character offset for a motion from a starting offset.
    fn resolve_motion(&mut self, cursor: usize, motion: CursorMotion) -> usize {
        let len = self.buffer.len_chars();
        let pos = self.buffer.char_to_position(cursor);

        match motion {
            CursorMotion::Left => cursor.saturating_sub(1),
            CursorMotion::Right => (cursor + 1).min(len),
            CursorMotion::Up => {
                let col = self.preferred_column.get_or_insert(pos.column);
                if pos.line == 0 {
                    0
                } else {
                    let prev_line = pos.line - 1;
                    let line_len = self.buffer.line_len_chars(prev_line);
                    let target_col = (*col).min(line_len);
                    self.buffer
                        .position_to_char(Position::new(prev_line, target_col))
                }
            }
            CursorMotion::Down => {
                let col = self.preferred_column.get_or_insert(pos.column);
                if pos.line + 1 >= self.buffer.len_lines() {
                    len
                } else {
                    let next_line = pos.line + 1;
                    let line_len = self.buffer.line_len_chars(next_line);
                    let target_col = (*col).min(line_len);
                    self.buffer
                        .position_to_char(Position::new(next_line, target_col))
                }
            }
            CursorMotion::PageUp => {
                let col = self.preferred_column.get_or_insert(pos.column);
                let target_line = pos.line.saturating_sub(self.viewport_lines);
                let line_len = self.buffer.line_len_chars(target_line);
                let target_col = (*col).min(line_len);
                self.buffer
                    .position_to_char(Position::new(target_line, target_col))
            }
            CursorMotion::PageDown => {
                let col = self.preferred_column.get_or_insert(pos.column);
                let max_line = self.buffer.len_lines().saturating_sub(1);
                let target_line = (pos.line + self.viewport_lines).min(max_line);
                let line_len = self.buffer.line_len_chars(target_line);
                let target_col = (*col).min(line_len);
                self.buffer
                    .position_to_char(Position::new(target_line, target_col))
            }
            CursorMotion::LineStart => self.buffer.position_to_char(Position::new(pos.line, 0)),
            CursorMotion::LineEnd => {
                let line_len = self.buffer.line_len_chars(pos.line);
                self.buffer
                    .position_to_char(Position::new(pos.line, line_len))
            }
            CursorMotion::FileStart => 0,
            CursorMotion::FileEnd => len,
            CursorMotion::WordLeft => self.find_word_boundary_left(cursor),
            CursorMotion::WordRight => self.find_word_boundary_right(cursor),
        }
    }

    /// Finds previous word boundary offset.
    pub fn find_word_boundary_left(&self, start: usize) -> usize {
        if start == 0 {
            return 0;
        }
        let len = self.buffer.len_chars();
        let mut idx = start.min(len);

        // If cursor is at end of line, step over newline
        if idx > 0
            && self
                .buffer
                .char_at(idx - 1)
                .is_some_and(|c| c == '\n' || c == '\r')
        {
            idx -= 1;
            if idx > 0 && self.buffer.char_at(idx - 1) == Some('\r') {
                idx -= 1;
            }
            return idx;
        }

        // Skip whitespace backward
        while idx > 0
            && self
                .buffer
                .char_at(idx - 1)
                .is_some_and(|c| c.is_whitespace() && c != '\n')
        {
            idx -= 1;
        }

        if idx == 0 {
            return 0;
        }

        // Check category of character before cursor
        let is_word = self
            .buffer
            .char_at(idx - 1)
            .is_some_and(|c| c.is_alphanumeric() || c == '_');
        if is_word {
            while idx > 0
                && self
                    .buffer
                    .char_at(idx - 1)
                    .is_some_and(|c| c.is_alphanumeric() || c == '_')
            {
                idx -= 1;
            }
        } else {
            while idx > 0
                && self
                    .buffer
                    .char_at(idx - 1)
                    .is_some_and(|c| !c.is_alphanumeric() && c != '_' && !c.is_whitespace())
            {
                idx -= 1;
            }
        }

        idx
    }

    /// Finds next word boundary offset.
    pub fn find_word_boundary_right(&self, start: usize) -> usize {
        let len = self.buffer.len_chars();
        if start >= len {
            return len;
        }
        let mut idx = start;

        // Step over newline if positioned on one
        if self
            .buffer
            .char_at(idx)
            .is_some_and(|c| c == '\r' || c == '\n')
        {
            if self.buffer.char_at(idx) == Some('\r')
                && idx + 1 < len
                && self.buffer.char_at(idx + 1) == Some('\n')
            {
                return idx + 2;
            }
            return idx + 1;
        }

        // Skip leading whitespace (except newline)
        while idx < len
            && self
                .buffer
                .char_at(idx)
                .is_some_and(|c| c.is_whitespace() && c != '\n')
        {
            idx += 1;
        }

        if idx >= len {
            return len;
        }

        let is_word = self
            .buffer
            .char_at(idx)
            .is_some_and(|c| c.is_alphanumeric() || c == '_');
        if is_word {
            while idx < len
                && self
                    .buffer
                    .char_at(idx)
                    .is_some_and(|c| c.is_alphanumeric() || c == '_')
            {
                idx += 1;
            }
        } else {
            while idx < len
                && self
                    .buffer
                    .char_at(idx)
                    .is_some_and(|c| !c.is_alphanumeric() && c != '_' && !c.is_whitespace())
            {
                idx += 1;
            }
        }

        // Skip trailing whitespace (except newline)
        while idx < len
            && self
                .buffer
                .char_at(idx)
                .is_some_and(|c| c.is_whitespace() && c != '\n')
        {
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

    #[test]
    fn test_preferred_column_memory() {
        // Line 0: length 20
        // Line 1: length 5
        // Line 2: length 25
        let text = "01234567890123456789\nshort\n0123456789012345678901234";
        let mut ed = EditorState::from_str(text);
        // Place cursor at line 0, column 15
        ed.set_selections(vec![Selection::point(15)]);
        assert_eq!(ed.cursor_position(), Position::new(0, 15));

        // Move Down to line 1 (clamped to line 1 length: 5)
        ed.move_cursors(CursorMotion::Down, false);
        assert_eq!(ed.cursor_position(), Position::new(1, 5));
        assert_eq!(ed.preferred_column(), Some(15));

        // Move Down to line 2 (restores column 15!)
        ed.move_cursors(CursorMotion::Down, false);
        assert_eq!(ed.cursor_position(), Position::new(2, 15));
        assert_eq!(ed.preferred_column(), Some(15));

        // Move Up to line 1 (clamped back to 5)
        ed.move_cursors(CursorMotion::Up, false);
        assert_eq!(ed.cursor_position(), Position::new(1, 5));
        assert_eq!(ed.preferred_column(), Some(15));

        // Move Up to line 0 (restores 15!)
        ed.move_cursors(CursorMotion::Up, false);
        assert_eq!(ed.cursor_position(), Position::new(0, 15));

        // Moving horizontally clears preferred column
        ed.move_cursors(CursorMotion::Left, false);
        assert_eq!(ed.cursor_position(), Position::new(0, 14));
        assert_eq!(ed.preferred_column(), None);
    }

    #[test]
    fn test_word_navigation_and_boundaries() {
        let text = "hello_world 123 ::foo::bar()   final_token";
        let mut ed = EditorState::from_str(text);
        ed.set_selections(vec![Selection::point(0)]);

        // WordRight
        ed.move_cursors(CursorMotion::WordRight, false);
        assert_eq!(ed.cursor_offset(), 12); // at "123"

        ed.move_cursors(CursorMotion::WordRight, false);
        assert_eq!(ed.cursor_offset(), 16); // at "::"

        ed.move_cursors(CursorMotion::WordRight, false);
        assert_eq!(ed.cursor_offset(), 18); // at "foo"

        // WordLeft
        ed.move_cursors(CursorMotion::WordLeft, false);
        assert_eq!(ed.cursor_offset(), 16); // back to "::"

        ed.move_cursors(CursorMotion::WordLeft, false);
        assert_eq!(ed.cursor_offset(), 12); // back to "123"

        ed.move_cursors(CursorMotion::WordLeft, false);
        assert_eq!(ed.cursor_offset(), 0); // back to start
    }

    #[test]
    fn test_unicode_and_utf8_safety() {
        let text = "Привет, мир! 🦀 Rust 世界\nВторая строка ✨";
        let mut ed = EditorState::from_str(text);
        ed.set_selections(vec![Selection::point(0)]);

        // WordRight through Cyrillic stops at comma (offset 6)
        ed.move_cursors(CursorMotion::WordRight, false);
        assert_eq!(ed.cursor_offset(), 6); // at ","
                                           // Next WordRight skips ", " to "мир" (offset 8)
        ed.move_cursors(CursorMotion::WordRight, false);
        assert_eq!(ed.cursor_offset(), 8); // at "мир"

        // Navigate to crab emoji
        let crab_idx = text.chars().position(|c| c == '🦀').unwrap();
        ed.set_selections(vec![Selection::point(crab_idx)]);
        assert_eq!(ed.buffer().char_at(ed.cursor_offset()), Some('🦀'));

        // Move Right over emoji (1 codepoint)
        ed.move_cursors(CursorMotion::Right, false);
        assert_eq!(ed.cursor_offset(), crab_idx + 1);

        // Backspace deletes emoji cleanly without corrupting UTF-8
        ed.backspace();
        assert!(!ed.buffer().to_string().contains('🦀'));
    }

    #[test]
    fn test_clipboard_operations() {
        let mut ed = EditorState::from_str("line one\nline two\nline three");
        // Select "line two"
        ed.set_selections(vec![Selection::new(9, 17)]);
        assert_eq!(ed.selected_text(), "line two");

        // Copy
        let copied = ed.copy_selection();
        assert_eq!(copied, Some("line two".to_string()));

        // Cut
        let cut = ed.cut_selection();
        assert_eq!(cut, Some("line two".to_string()));
        assert_eq!(ed.buffer().to_string(), "line one\n\nline three");

        // Paste
        ed.paste_text("REPLACED");
        assert_eq!(ed.buffer().to_string(), "line one\nREPLACED\nline three");

        // Undo cut + paste
        assert!(ed.undo()); // undo paste
        assert_eq!(ed.buffer().to_string(), "line one\n\nline three");
        assert!(ed.undo()); // undo cut
        assert_eq!(ed.buffer().to_string(), "line one\nline two\nline three");
    }

    #[test]
    fn test_selection_collapse_on_arrow_keys() {
        let mut ed = EditorState::from_str("0123456789");
        ed.set_selections(vec![Selection::new(3, 7)]); // selected "3456"

        // Left without shift collapses to 3
        ed.move_cursors(CursorMotion::Left, false);
        assert_eq!(ed.cursor_offset(), 3);
        assert!(ed.primary_selection().is_empty());

        // Select again and Right without shift collapses to 7
        ed.set_selections(vec![Selection::new(3, 7)]);
        ed.move_cursors(CursorMotion::Right, false);
        assert_eq!(ed.cursor_offset(), 7);
        assert!(ed.primary_selection().is_empty());
    }

    #[test]
    fn test_word_and_line_selection() {
        let mut ed = EditorState::from_str("let my_variable = 42;\nsecond line;");
        // Select word at "my_variable"
        ed.select_word_at(6);
        assert_eq!(ed.selected_text(), "my_variable");

        // Select line at line 0
        ed.select_line_at(0);
        assert_eq!(ed.selected_text(), "let my_variable = 42;\n");
    }

    #[test]
    fn test_auto_indent_on_enter() {
        let mut ed = EditorState::from_str("    fn test() {");
        ed.set_selections(vec![Selection::point(15)]); // end of line
        ed.insert_newline_with_indent();
        assert_eq!(ed.buffer().to_string(), "    fn test() {\n    ");
        assert_eq!(ed.cursor_position(), Position::new(1, 4));
    }

    #[test]
    fn test_cursor_movement_across_empty_lines_and_eof() {
        // Line 0: "first" (5 chars)
        // Line 1: "" (empty, length 0)
        // Line 2: "third" (5 chars)
        let mut ed = EditorState::from_str("first\n\nthird");
        ed.set_selections(vec![Selection::point(0)]);

        // Move right through line 0 to newline
        for _ in 0..5 {
            ed.move_cursors(CursorMotion::Right, false);
        }
        assert_eq!(ed.cursor_position(), Position::new(0, 5));

        // Step over newline to empty line 1
        ed.move_cursors(CursorMotion::Right, false);
        assert_eq!(ed.cursor_position(), Position::new(1, 0));

        // Step over newline to line 2
        ed.move_cursors(CursorMotion::Right, false);
        assert_eq!(ed.cursor_position(), Position::new(2, 0));

        // Move to EOF
        ed.move_cursors(CursorMotion::FileEnd, false);
        assert_eq!(ed.cursor_offset(), ed.buffer().len_chars());
        assert_eq!(ed.cursor_position(), Position::new(2, 5));

        // Moving right at EOF stays at EOF
        ed.move_cursors(CursorMotion::Right, false);
        assert_eq!(ed.cursor_offset(), ed.buffer().len_chars());

        // Moving down at EOF stays at EOF
        ed.move_cursors(CursorMotion::Down, false);
        assert_eq!(ed.cursor_offset(), ed.buffer().len_chars());

        // Moving Up from line 2 to empty line 1
        ed.move_cursors(CursorMotion::Up, false);
        assert_eq!(ed.cursor_position(), Position::new(1, 0));

        // Moving Up from empty line 1 to line 0
        ed.move_cursors(CursorMotion::Up, false);
        assert_eq!(ed.cursor_position(), Position::new(0, 5)); // restored preferred column 5!
    }

    #[test]
    fn test_multiline_selection_and_deletion() {
        let mut ed = EditorState::from_str("line 1\nline 2\nline 3\nline 4");
        // Select from middle of line 1 to middle of line 3
        let start = ed.buffer().position_to_char(Position::new(0, 4)); // after "line"
        let end = ed.buffer().position_to_char(Position::new(2, 4));
        ed.set_selections(vec![Selection::new(start, end)]);

        assert_eq!(ed.selected_text(), " 1\nline 2\nline");

        // Backspace deletes the entire multi-line selection
        ed.backspace();
        assert_eq!(ed.buffer().to_string(), "line 3\nline 4");
        assert_eq!(ed.cursor_offset(), 4);

        // Undo restores original buffer
        assert!(ed.undo());
        assert_eq!(ed.buffer().to_string(), "line 1\nline 2\nline 3\nline 4");
    }

    #[test]
    fn test_delete_forward_and_backspace_boundaries() {
        let mut ed = EditorState::from_str("ab\ncd");
        ed.set_selections(vec![Selection::point(2)]); // on '\n'

        // delete_forward deletes the newline, joining lines
        ed.delete_forward();
        assert_eq!(ed.buffer().to_string(), "abcd");
        assert_eq!(ed.cursor_offset(), 2);

        // backspace at beginning of buffer does nothing
        ed.set_selections(vec![Selection::point(0)]);
        ed.backspace();
        assert_eq!(ed.buffer().to_string(), "abcd");
        assert_eq!(ed.cursor_offset(), 0);

        // delete_forward at EOF does nothing
        ed.set_selections(vec![Selection::point(4)]);
        ed.delete_forward();
        assert_eq!(ed.buffer().to_string(), "abcd");
        assert_eq!(ed.cursor_offset(), 4);
    }
}
