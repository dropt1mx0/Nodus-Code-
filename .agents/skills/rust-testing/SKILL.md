---
name: rust-testing
description: Comprehensive testing, regression prevention, property-based testing, and test harness engineering for CodeX native Rust codebase.
risk: safe
source: https://github.com/proptest-rs/proptest
date_added: "2026-10-30"
---

# Rust Testing Skill for CodeX

This skill establishes testing rigor, invariant verification, property-based testing, and regression protection across all CodeX crates.

## Use This Skill When
- Writing unit and integration tests for core subsystems (buffer, editor, syntax, indexing, lsp).
- Verifying complex invariants with property-based tests (`proptest`).
- Validating syntax tree outputs and UI state representations with snapshot testing (`insta`).
- Writing regression tests for reported bugs before applying fixes.
- Stress testing buffers with large files and boundary conditions (Unicode, emojis, surrogate pairs, huge lines).

## Do Not Use This Skill When
- Writing JavaScript or web browser test suites (use native Cargo test framework).

---

## Testing Disciplines & Invariants for CodeX

### 1. Invariant Property-Based Testing
Text buffers and editor state must never panic or enter an inconsistent state regardless of random input:
```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_buffer_random_edits_never_panic(
        initial_text in "\\PC*",
        edits in prop::collection::vec(
            (0usize..1000, 0usize..1000, "[a-zA-Z0-9 \n\t]*"),
            1..50
        )
    ) {
        let mut buffer = TextBuffer::from_str(&initial_text);
        for (start, end, insert) in edits {
            let len = buffer.len_chars();
            let s = start % (len + 1);
            let e = (s + (end % (len - s + 1))).min(len);
            buffer.edit(s..e, &insert);
            
            // Assert core invariants:
            prop_assert_eq!(buffer.rope().len_chars(), buffer.len_chars());
            prop_assert!(buffer.verify_invariants());
        }
    }
}
```

### 2. Undo / Redo Symmetry Testing
A fundamental property of the editor engine is reversible symmetry:
```rust
#[test]
fn test_undo_redo_reversibility() {
    let mut editor = EditorState::new("fn main() {\n    println!(\"hello\");\n}\n");
    let original = editor.text().to_string();
    
    // Apply arbitrary edits
    editor.insert_text("let x = 42;\n");
    editor.delete_backward();
    
    // Undo all
    while editor.can_undo() {
        editor.undo();
    }
    assert_eq!(editor.text(), original);
    
    // Redo all
    while editor.can_redo() {
        editor.redo();
    }
    assert_ne!(editor.text(), original);
}
```

### 3. Coordinate Conversion Edge Cases
Test boundary conditions rigorously:
- Cursor at beginning of file (0, 0)
- Cursor at end of file
- Blank lines and trailing newlines
- Multibyte UTF-8 characters (e.g. `🦀`, `ñ`, `こんにちは`)
- Multi-codepoint grapheme clusters (flags, skin tones, emojis with zero-width joiners)

### 4. Running the Verification Suite
Before any commit or feature sign-off:
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace -- --nocapture
```

---

## Practical Checklist
- [ ] Are all buffer edge cases (empty file, single char, single line, no trailing newline) covered?
- [ ] Is every reported bug accompanied by a reproducing regression test?
- [ ] Do property tests run without failure across thousands of random iterations?
- [ ] Do all tests run fast (< 10s for the whole workspace)?
- [ ] Are tests deterministic with no flaky timing dependencies?
