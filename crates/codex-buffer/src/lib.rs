//! Codex Buffer — High-performance text buffer built on Ropey with transactional history.

pub mod history;

use codex_core::{BufferId, CodexError, Position};
pub use history::{Edit, History, Transaction};
use ropey::{Rope, RopeSlice};
use std::ops::Range;
use std::path::{Path, PathBuf};

/// A high-performance text buffer backed by a balanced rope data structure.
#[derive(Debug)]
pub struct TextBuffer {
    id: BufferId,
    rope: Rope,
    history: History,
    file_path: Option<PathBuf>,
    is_dirty: bool,
}

impl Default for TextBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl TextBuffer {
    /// Creates a new empty `TextBuffer`.
    pub fn new() -> Self {
        Self {
            id: BufferId::next(),
            rope: Rope::new(),
            history: History::new(),
            file_path: None,
            is_dirty: false,
        }
    }

    /// Creates a `TextBuffer` initialized from a string slice.
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(text: &str) -> Self {
        Self {
            id: BufferId::next(),
            rope: Rope::from_str(text),
            history: History::new(),
            file_path: None,
            is_dirty: false,
        }
    }

    /// Loads a `TextBuffer` from a file on disk.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, CodexError> {
        let path = path.as_ref();
        let content = std::fs::read_to_string(path).map_err(|e| CodexError::Io {
            path: path.to_path_buf(),
            source: e,
        })?;

        Ok(Self {
            id: BufferId::next(),
            rope: Rope::from_str(&content),
            history: History::new(),
            file_path: Some(path.to_path_buf()),
            is_dirty: false,
        })
    }

    /// Saves the current buffer content to disk.
    pub fn save(&mut self) -> Result<(), CodexError> {
        if let Some(path) = &self.file_path {
            let path_clone = path.clone();
            std::fs::write(&path_clone, self.to_string()).map_err(|e| CodexError::Io {
                path: path_clone,
                source: e,
            })?;
            self.is_dirty = false;
            Ok(())
        } else {
            Err(CodexError::Buffer(
                "Buffer has no associated file path".to_string(),
            ))
        }
    }

    /// Buffer identifier.
    pub fn id(&self) -> BufferId {
        self.id
    }

    /// Associated file path.
    pub fn file_path(&self) -> Option<&Path> {
        self.file_path.as_deref()
    }

    /// Sets the file path.
    pub fn set_file_path(&mut self, path: impl Into<PathBuf>) {
        self.file_path = Some(path.into());
    }

    /// Returns `true` if the buffer contains unsaved changes.
    pub fn is_dirty(&self) -> bool {
        self.is_dirty
    }

    /// Returns the length of the buffer in Unicode characters (codepoints).
    pub fn len_chars(&self) -> usize {
        self.rope.len_chars()
    }

    /// Returns the length of the buffer in UTF-8 bytes.
    pub fn len_bytes(&self) -> usize {
        self.rope.len_bytes()
    }

    /// Returns the number of lines in the buffer.
    pub fn len_lines(&self) -> usize {
        self.rope.len_lines()
    }

    /// Returns `true` if the buffer is empty.
    pub fn is_empty(&self) -> bool {
        self.rope.len_chars() == 0
    }

    /// Converts a character index to a line and column `Position`.
    pub fn char_to_position(&self, char_idx: usize) -> Position {
        let char_idx = char_idx.min(self.len_chars());
        let line = self.rope.char_to_line(char_idx);
        let line_start_char = self.rope.line_to_char(line);
        let column = char_idx.saturating_sub(line_start_char);
        Position::new(line, column)
    }

    /// Converts a `Position` to a character index.
    pub fn position_to_char(&self, pos: Position) -> usize {
        if self.len_lines() == 0 {
            return 0;
        }
        let line = pos.line.min(self.len_lines().saturating_sub(1));
        let line_start = self.rope.line_to_char(line);
        let line_len = self.line_len_chars(line);
        let col = pos.column.min(line_len);
        (line_start + col).min(self.len_chars())
    }

    /// Converts a byte offset to a character index.
    pub fn byte_to_char(&self, byte_idx: usize) -> usize {
        let byte_idx = byte_idx.min(self.len_bytes());
        self.rope.byte_to_char(byte_idx)
    }

    /// Converts a character index to a byte offset.
    pub fn char_to_byte(&self, char_idx: usize) -> usize {
        let char_idx = char_idx.min(self.len_chars());
        self.rope.char_to_byte(char_idx)
    }

    /// Returns the character at the specified index.
    pub fn char_at(&self, char_idx: usize) -> Option<char> {
        if char_idx < self.len_chars() {
            Some(self.rope.char(char_idx))
        } else {
            None
        }
    }

    /// Returns the length in characters of the specified line (excluding trailing newline if requested).
    pub fn line_len_chars(&self, line_idx: usize) -> usize {
        if line_idx >= self.len_lines() {
            return 0;
        }
        let line = self.rope.line(line_idx);
        let mut len = line.len_chars();
        if len > 0 && line.char(len - 1) == '\n' {
            len -= 1;
            if len > 0 && line.char(len - 1) == '\r' {
                len -= 1;
            }
        }
        len
    }

    /// Slices a line from the buffer.
    pub fn line(&self, line_idx: usize) -> Option<RopeSlice<'_>> {
        if line_idx < self.len_lines() {
            Some(self.rope.line(line_idx))
        } else {
            None
        }
    }

    /// Extracts a string from a character range.
    pub fn slice_to_string(&self, range: Range<usize>) -> String {
        let start = range.start.min(self.len_chars());
        let end = range.end.min(self.len_chars());
        if start >= end {
            return String::new();
        }
        self.rope.slice(start..end).to_string()
    }

    /// Applies an atomic edit to the buffer and records it in history.
    pub fn edit(&mut self, range: Range<usize>, new_text: &str) -> Edit {
        let start = range.start.min(self.len_chars());
        let end = range.end.min(self.len_chars());
        let deleted = self.slice_to_string(start..end);

        if start < end {
            self.rope.remove(start..end);
        }
        if !new_text.is_empty() {
            self.rope.insert(start, new_text);
        }

        let edit = Edit::new(start..end, new_text, deleted);
        self.history.push(Transaction::single(edit.clone()));
        self.is_dirty = true;
        edit
    }

    /// Direct insertion without pushing to undo (used by undo/redo application).
    fn apply_edit_direct(&mut self, edit: &Edit) {
        let start = edit.range.start.min(self.len_chars());
        let end = edit.range.end.min(self.len_chars());
        if start < end {
            self.rope.remove(start..end);
        }
        if !edit.inserted.is_empty() {
            self.rope.insert(start, &edit.inserted);
        }
        self.is_dirty = true;
    }

    /// Undoes the last transaction. Returns `true` if an undo was performed.
    pub fn undo(&mut self) -> bool {
        if let Some(inv_tx) = self.history.pop_undo() {
            for edit in &inv_tx.edits {
                self.apply_edit_direct(edit);
            }
            true
        } else {
            false
        }
    }

    /// Redoes the previously undone transaction. Returns `true` if a redo was performed.
    pub fn redo(&mut self) -> bool {
        if let Some(redo_tx) = self.history.pop_redo() {
            for edit in &redo_tx.edits {
                self.apply_edit_direct(edit);
            }
            true
        } else {
            false
        }
    }

    /// Returns `true` if undo is available.
    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    /// Returns `true` if redo is available.
    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    /// Access to internal rope for read-only inspections.
    pub fn rope(&self) -> &Rope {
        &self.rope
    }
}

impl std::fmt::Display for TextBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for chunk in self.rope.chunks() {
            f.write_str(chunk)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_buffer_creation_and_coordinates() {
        let buf = TextBuffer::from_str("hello\nworld\n");
        assert_eq!(buf.len_lines(), 3);
        assert_eq!(buf.char_to_position(0), Position::new(0, 0));
        assert_eq!(buf.char_to_position(5), Position::new(0, 5));
        assert_eq!(buf.char_to_position(6), Position::new(1, 0));
        assert_eq!(buf.char_to_position(11), Position::new(1, 5));

        assert_eq!(buf.position_to_char(Position::new(0, 0)), 0);
        assert_eq!(buf.position_to_char(Position::new(1, 0)), 6);
        assert_eq!(buf.position_to_char(Position::new(1, 5)), 11);
    }

    #[test]
    fn test_buffer_edits_and_undo_redo() {
        let mut buf = TextBuffer::from_str("fn main() {\n}\n");
        let orig = buf.to_string();

        buf.edit(12..12, "    println!(\"hello\");\n");
        assert_ne!(buf.to_string(), orig);
        assert!(buf.can_undo());

        assert!(buf.undo());
        assert_eq!(buf.to_string(), orig);
        assert!(buf.can_redo());

        assert!(buf.redo());
        assert_eq!(
            buf.to_string(),
            "fn main() {\n    println!(\"hello\");\n}\n"
        );
        assert!(buf.undo());
        assert_eq!(buf.to_string(), orig);
    }

    #[test]
    fn test_unicode_handling() {
        let buf = TextBuffer::from_str("🦀 Rust 世界\n");
        assert_eq!(buf.char_to_position(0), Position::new(0, 0));
        assert_eq!(buf.char_to_position(1), Position::new(0, 1));
        assert_eq!(buf.char_at(0), Some('🦀'));
        assert_eq!(buf.char_at(2), Some('R'));
    }
}
