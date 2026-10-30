---
name: editor-engineering
description: High-performance native code editor engine design for CodeX, implementing Rope data structures, multi-cursor navigation, coordinate spaces, selection math, and undo/redo transaction logs.
risk: safe
source: https://github.com/cessen/ropey
date_added: "2026-10-30"
---

# Editor Engineering Skill for CodeX

This skill governs the core text buffer, cursor mechanics, coordinate conversions, and editing primitives in CodeX.

## Use This Skill When
- Implementing or modifying text buffer storage (`ropey::Rope`).
- Managing single and multi-cursor positions, selections, and motions.
- Converting between byte offsets, char indices, UTF-16 code units (LSP), and screen display coordinates.
- Implementing reversible undo/redo stacks with transactional history.
- Calculating visible line ranges for virtualized text rendering.

## Do Not Use This Skill When
- Parsing AST or highlighting tokens (use `tree-sitter-engineering`).
- Handling native window creation or GPU rendering (use `gpui-development`).

---

## Core Editor Engine Architecture

### 1. Unified Buffer & Selection State
The visual cursor must NEVER be detached from the buffer state. Every editing action flows through a single transactional state model:

```rust
use ropey::Rope;
use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    pub line: usize,   // 0-indexed line number
    pub column: usize, // 0-indexed character offset within line
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    pub anchor: usize, // Char offset where selection started
    pub cursor: usize, // Char offset of active cursor (head)
}

impl Selection {
    pub fn point(offset: usize) -> Self {
        Self { anchor: offset, cursor: offset }
    }

    pub fn is_empty(&self) -> bool {
        self.anchor == self.cursor
    }

    pub fn range(&self) -> Range<usize> {
        let start = self.anchor.min(self.cursor);
        let end = self.anchor.max(self.cursor);
        start..end
    }

    pub fn is_reversed(&self) -> bool {
        self.cursor < self.anchor
    }
}
```

### 2. Coordinate Conversion Discipline
Never guess coordinate spaces. Explicitly implement conversions on the buffer:
- **Char Index <-> Byte Offset**: Required for UTF-8 string slicing vs Ropey character indices.
- **Char Index <-> Position (Line, Column)**:
  ```rust
  pub fn char_to_position(rope: &Rope, char_idx: usize) -> Position {
      let line = rope.char_to_line(char_idx);
      let line_start_char = rope.line_to_char(line);
      let column = char_idx - line_start_char;
      Position { line, column }
  }

  pub fn position_to_char(rope: &Rope, pos: Position) -> usize {
      let line_start = rope.line_to_char(pos.line);
      line_start + pos.column
  }
  ```
- **UTF-16 Code Units (LSP)**: LSP positions use UTF-16 code units. Convert with accurate surrogate pair accounting.

### 3. Undo / Redo Transaction System
- Every user edit creates an `Edit` transaction recording:
  - Range replaced (start char, end char)
  - Deleted text (for undo)
  - Inserted text (for redo)
  - Pre-edit and post-edit cursor selections
- Merge consecutive typing operations within a short time threshold into a single undo step.
- Structural edits (indent, paste, delete selection) always form distinct transactions.

### 4. Viewport Virtualization
- Never render the entire file. Render only lines in `[visible_start_line, visible_end_line]` with a small overscan buffer (e.g. 5 lines above/below).
- Line height is constant per font metrics; calculate visible bounds in O(1) time.

---

## Practical Checklist
- [ ] Are all cursor movements (left, right, up, down, word boundaries, line start/end) tested on UTF-8 text?
- [ ] Does backspace/delete properly handle Unicode grapheme clusters (e.g. emoji, combining accents)?
- [ ] Is undo/redo symmetrical and tested against random fuzz sequences?
- [ ] Does multi-cursor typing maintain sorted, non-overlapping selections?
- [ ] Is large-file editing (100k+ lines) responsive without lag?
