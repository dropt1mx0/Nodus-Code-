---
name: tree-sitter-engineering
description: Incremental syntax tree parsing, query execution, and language grammar management for CodeX using Tree-sitter.
risk: safe
source: https://github.com/tree-sitter/tree-sitter
date_added: "2026-10-30"
---

# Tree-sitter Engineering Skill for CodeX

This skill covers incremental AST parsing, syntax highlighting queries, language grammar lifecycles, and edit coordinate synchronization for CodeX.

## Use This Skill When
- Integrating language grammars into `codex-syntax`.
- Performing incremental re-parsing upon buffer edits.
- Running Tree-sitter queries (`highlights.scm`, `locals.scm`, `folds.scm`).
- Generating syntax highlight spans for viewport rendering.
- Implementing code folding ranges and bracket pair detection.

## Do Not Use This Skill When
- Implementing LSP semantic tokens (use `lsp-engineering`).
- Managing core text buffers (use `editor-engineering`).

---

## Core Tree-sitter Architecture in CodeX

### 1. Incremental Parsing with Ropey
Never convert the entire Rope into a contiguous String for parsing. Provide an incremental text reader callback:
```rust
use tree_sitter::{InputEdit, Parser, Point, Tree};
use ropey::Rope;

pub fn parse_rope(parser: &mut Parser, rope: &Rope, old_tree: Option<&Tree>) -> Option<Tree> {
    parser.parse_with(
        &mut |byte_offset, _point| {
            if byte_offset >= rope.len_bytes() {
                return "";
            }
            let (chunk, chunk_byte_idx, _, _) = rope.chunk_at_byte(byte_offset);
            &chunk[byte_offset - chunk_byte_idx..]
        },
        old_tree,
    )
}
```

### 2. Updating Syntax Trees on Buffer Edits
When the user edits the buffer, transform the edit into an `InputEdit` and apply it to the existing `Tree` before re-parsing:
```rust
let edit = InputEdit {
    start_byte,
    old_end_byte,
    new_end_byte,
    start_position: Point { row: start_pos.line, column: start_pos.column },
    old_end_position: Point { row: old_end_pos.line, column: old_end_pos.column },
    new_end_position: Point { row: new_end_pos.line, column: new_end_pos.column },
};

tree.edit(&edit);
let updated_tree = parser.parse_with(&mut callback, Some(&tree));
```

### 3. Syntax Query Execution & Viewport Highlighting
- Compile queries once per language grammar (`Query::new(language, query_source)`).
- Execute `QueryCursor::new()` scoped to the visible byte range `[viewport_start_byte..viewport_end_byte]`.
- Map capture names (e.g. `@keyword`, `@function`, `@variable`, `@string`, `@comment`) to CodeX theme color tokens.

### 4. Lazy Grammar Loading
- Do not link or initialize all 20+ grammars at startup.
- Load grammars on demand when a file of that extension is first opened.
- Cache loaded parsers and compiled queries in a `GrammarRegistry`.

---

## Practical Checklist
- [ ] Does incremental parsing update within < 1ms on typical keystrokes?
- [ ] Are query cursors bounded to visible screen ranges to avoid whole-file traversals?
- [ ] Are edits synchronized with exact byte and row/column coordinates?
- [ ] Does parsing gracefully recover from syntax errors without panic?
- [ ] Are language grammars loaded on demand?
