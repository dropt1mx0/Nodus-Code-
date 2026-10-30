# Project CodeX — Current Status & Roadmap

**Date**: 2026-10-31  
**Phase**: Phase 1 Complete (Foundation & Core Engines) -> Phase 2 Starting (Subsystems)  
**Status**: Stable, 100% Passing Tests, Zero Compiler Warnings  

---

## 1. Current Project Structure

```text
CodeX/
├── .agents/
│   └── skills/                   # 12 specialized engineering skills installed
│       ├── architecture-review/
│       ├── code-review/
│       ├── editor-engineering/
│       ├── gpui-development/
│       ├── lsp-engineering/
│       ├── performance-engineering/
│       ├── rust-async-runtime/
│       ├── rust-engineering/
│       ├── rust-testing/
│       ├── security-auditor/
│       ├── terminal-engineering/
│       └── tree-sitter-engineering/
├── .cargo/
│   ├── config.toml               # Native library linker search path config
│   └── lib/                      # Linux system library symlinks for headless/dev linking
├── crates/
│   ├── codex-core/               # Level 0: IDs, coordinates, errors, traits
│   ├── codex-buffer/             # Level 1: Balanced rope buffer, coordinate mapping, atomic history
│   ├── codex-syntax/             # Level 1: Highlighting spans, token categorization, bracket matching
│   ├── codex-config/             # Level 1: TOML settings, themes, RGBA palettes
│   ├── codex-editor/             # Level 2: Authoritative editor state, multi-cursor, motions, undo/redo
│   ├── codex-ui/                 # Level 3: GPUI presentation layer, rendering, canvas, input dispatch
│   └── codex-app/                # Level 4: Application binary entrypoint, GPUI window bootstrap
├── docs/
│   └── PROJECT_STATUS.md         # Current status, components, roadmap
├── ARCHITECTURE.md               # Strict architectural tenets and crate hierarchy
├── Cargo.lock                    # Dependency lockfile (libc pinned to 0.2.189 for Linux xattr compatibility)
├── Cargo.toml                    # Workspace manifest (7 crates)
├── LICENSE                       # Apache-2.0
├── README.md                     # Overview & getting started
└── rust-toolchain.toml           # Stable Rust channel + rustfmt & clippy
```

---

## 2. Completed Components

- [x] **Workspace Infrastructure & Governance**:
  - Pinned stable Rust toolchain and strict workspace lints (`unsafe_code = "deny"`).
  - Pinned `libc = "=0.2.189"` in `Cargo.lock` resolving `xattr-0.2.3` compatibility on Linux GNU.
  - Configured native library linking via `.cargo/config.toml` (`-L native=.cargo/lib`).
  - DAG crate layering strictly enforced per `ARCHITECTURE.md`.
  - 12 comprehensive engineering skills installed in `.agents/skills/`.
- [x] **`codex-core` (Level 0)**:
  - Strongly-typed identifiers: `BufferId`, `EditorId` with atomic generation.
  - Core coordinate primitive: `Position` (0-indexed line and column).
  - Error enum `CodexError` wrapping I/O, buffer out-of-bounds, and internal errors.
  - Unit tests verifying ID uniqueness and coordinate ordering.
- [x] **`codex-buffer` (Level 1)**:
  - Balanced rope data structure using `ropey::Rope`.
  - UTF-8 byte, UTF-8 char, and `Position` coordinate conversions.
  - Line slicing and newline-stripping length queries.
  - Atomic editing with `Edit`, `Transaction`, and reversible undo/redo `History`.
  - Fixed `pop_redo` bug ensuring undone transactions are re-applied and restored to the undo stack.
  - Disk file load and atomic save.
  - Unit tests covering buffer edits, unicode handling, coordinates, and undo/redo cycles.
- [x] **`codex-syntax` (Level 1)**:
  - `SyntaxCategory` classification (Keyword, Function, Type, String, Number, Comment, Operator, etc.).
  - `HighlightSpan` token ranges.
  - `find_matching_bracket` supporting `()`, `{}`, and `[]` in forward and backward directions.
  - Lexical token highlighter for Rust source code.
  - Unit tests for bracket matching and Rust syntax tokenization.
- [x] **`codex-config` (Level 1)**:
  - `EditorConfig` with tab sizing, font sizing, line height, and cursor options.
  - `ThemeConfig` and `ColorRgba` styling tokens with dark graphite background (`#18181b`) and electric blue accents (`#3b82f6`).
- [x] **`codex-editor` (Level 2)**:
  - `Selection` primitive with anchor, cursor (head), normalization, and direction testing.
  - Authoritative `EditorState` coordinating buffer, selections, and viewport scrolling.
  - Multi-cursor support for insertion, backspace, and forward delete.
  - Complete motion engine: Left, Right, Up, Down, LineStart, LineEnd, WordLeft, WordRight, FileStart, FileEnd.
  - Viewport visibility math and automatic scroll-to-cursor tracking.
  - Accessors `config()` and `config_mut()` exposing configuration.
- [x] **`codex-ui` (Level 3)**:
  - GPUI `EditorView` implementation conforming to `Render` and `Focusable`.
  - Dark graphite theme with custom tab bar, file dirty indicator, and titlebar.
  - Gutter rendering with line numbers and active line indicator.
  - Text canvas rendering with syntax-colored token spans and active cursor caret.
  - Status bar with Git branch, diagnostic counts, line/column coordinates, line count, and language.
  - Mouse click-to-position mapping and scroll wheel handling.
  - Clean compilation with zero unused warnings.
- [x] **`codex-app` (Level 4)**:
  - Application binary entrypoint bootstrapping GPUI window.
  - Correct `AppContext` and `Focusable` traits imported and view focused on launch.
  - Builds and links cleanly into `target/debug/codex`.

---

## 3. Incomplete Components & Remaining Gaps

- [ ] **Level 1 Engine: `codex-platform`**:
  - Process spawning, standard directory resolution, path normalization, and cross-platform OS abstractions.
- [ ] **Level 1 Intelligence: Tree-sitter in `codex-syntax`**:
  - Integrate Tree-sitter parsers (`tree-sitter-rust`, etc.) for syntax-tree-accurate highlighting and symbol indexing.
- [ ] **Level 2 Subsystem: `codex-workspace`**:
  - Multi-root project tree model, asynchronous file scanner, and filesystem event watcher (`notify`).
- [ ] **Level 2 Subsystem: `codex-lsp`**:
  - Language Server Protocol (LSP 3.17+) client, json-rpc framing, diagnostics streaming, completion popups.
- [ ] **Level 2 Subsystem: `codex-terminal`**:
  - Integrated terminal emulator backed by `portable-pty` and ANSI escape sequence parsing.
- [ ] **Level 2 Subsystem: `codex-search`**:
  - Ripgrep-based project text search and nucleo fuzzy file/symbol matching.
- [ ] **Level 2 Subsystem: `codex-git`**:
  - Git status parsing, line-level diff gutter markers, and branch indicator synchronization.
- [ ] **Integration Test Suite**:
  - Headless integration tests in `tests/` verifying multi-cursor transactions, large file handling, and coordinate mapping under load.

---

## 4. Known Bugs & Issues (Resolved)

1. **`xattr v0.2.3` / `libc` Incompatibility**:
   - *Status*: Resolved. Pinned `libc = "=0.2.189"` in `Cargo.lock`.
2. **`codex-buffer/src/history.rs` Redo Inversion Bug**:
   - *Status*: Resolved. Fixed `pop_redo` to push transaction onto undo stack and return original forward transaction rather than inverting again.
3. **`codex-app/src/main.rs` Compilation Errors**:
   - *Status*: Resolved. Imported `gpui::prelude::*` and `gpui::Focusable`, and properly focused view via `window.focus(&view.focus_handle(cx))`.
4. **Linker Missing `-lxcb` / `-lxkbcommon`**:
   - *Status*: Resolved. Added `.cargo/config.toml` pointing to `.cargo/lib` symlinks for installed system runtime shared objects.
5. **Dead Code and Unused Import Warnings**:
   - *Status*: Resolved. Cleaned up unused imports in `codex-ui` and exposed `config()` / `config_mut()` in `codex-editor`.

---

## 5. Build and Test Status

| Target | Build Status | Test Status | Notes |
| :--- | :--- | :--- | :--- |
| `codex-core` | Passing | Passing (2/2) | 0 errors, 0 warnings |
| `codex-buffer` | Passing | Passing (3/3) | 0 errors, 0 warnings |
| `codex-syntax` | Passing | Passing (2/2) | 0 errors, 0 warnings |
| `codex-config` | Passing | Passing (0/0) | 0 errors, 0 warnings |
| `codex-editor` | Passing | Passing (4/4) | 0 errors, 0 warnings |
| `codex-ui` | Passing | Passing (0/0) | 0 errors, 0 warnings |
| `codex-app` | Passing | Passing (0/0) | 0 errors, 0 warnings, binary `codex` generated |
| **Workspace Total** | **PASSING** | **11/11 PASSING** | **All crates build & test cleanly** |

---

## 6. Next Development Tasks (Prioritized)

1. **Commit Current Baseline to Git**: Commit the verified working foundation to Git to establish the clean v0.1.0 baseline.
2. **Implement `codex-platform` (Level 1)**: Create crate for safe path resolution, standard app directories, and non-blocking process execution.
3. **Implement `codex-workspace` (Level 2)**: Create file explorer data model, async directory tree traversal, and file watcher.
4. **Integrate Tree-sitter into `codex-syntax`**: Add incremental parsing with `tree-sitter` and `tree-sitter-rust`.
5. **Expand Headless Integration Tests**: Add integration tests under `tests/` testing complex editing sequences, selection math, and undo stacks.
