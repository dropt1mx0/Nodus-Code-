# CodeX Architecture Specification

## 1. Product Vision & Architectural Tenets

**CodeX** is a native, hardware-accelerated code editor and integrated development environment written in Rust. It is engineered from first principles to deliver instantaneous startup, minimal memory consumption, deterministic responsiveness under heavy workloads, and rock-solid editing reliability.

### Core Architectural Principles

1. **Native Systems Foundation**: Built strictly in native Rust with GPUI hardware acceleration. No Electron, no web views, and no garbage-collected runtimes in the core.
2. **Decoupled Layers**: The core business logic, text buffers, language servers, and indexing engines are strictly decoupled from the presentation framework. All core crates can run and be tested headlessly without GPUI or a windowing system.
3. **Coherent State Model**: The visual cursor, text selections, rope buffer, and render viewport are bound to an authoritative, single editor state. A visual cursor is never permitted to drift from buffer truth.
4. **Asynchronous Non-Blocking I/O**: The GPUI main UI thread never blocks on disk I/O, subprocess execution, or network requests. All heavy computations are delegated to Tokio background tasks with cooperative cancellation.
5. **Zero-Allocation Hot Paths**: The typing, cursor motion, and frame-rendering loops are designed for zero heap allocation per keystroke/frame.

---

## 2. Layered Crate Hierarchy

The workspace is organized into explicit, strictly layered crates following a Directed Acyclic Graph (DAG):

```text
Level 4: Application Entrypoint
   └─ codex-app (Binary entrypoint, window initialization, lifecycle)

Level 3: Presentation Layer (GPU-Accelerated)
   └─ codex-ui (GPUI components, layout, styling, editor view, canvas)

Level 2: Feature Subsystems
   ├─ codex-editor (Multi-cursor editor model, coordinate mapping, undo/redo)
   ├─ codex-workspace (File tree, multi-root workspace, file watcher)
   ├─ codex-search (Ripgrep integration, nucleo fuzzy matching)
   ├─ codex-terminal (Portable-pty sessions, terminal grid)
   ├─ codex-lsp (LSP client, diagnostics, completions)
   ├─ codex-dap (Debug Adapter Protocol client)
   ├─ codex-git (Git repository status, diffs, branches)
   └─ codex-extensions (Extension manifest, WASM sandbox)

Level 1: Core Foundation Engines
   ├─ codex-syntax (Tree-sitter parsing, grammar registry, query engine)
   ├─ codex-buffer (Ropey text buffer, positions, transactions)
   ├─ codex-config (TOML configuration, themes, keymaps)
   └─ codex-platform (OS abstraction, paths, process spawning)

Level 0: Fundamental Types & Utilities
   └─ codex-core (Shared IDs, error types, traits, cancellation tokens)
```

### Module Boundary Rules

- **Zero GPUI in Levels 0–2**: Under no circumstances may `codex-core`, `codex-buffer`, `codex-syntax`, `codex-editor`, or any other engine crate import `gpui`.
- **No Circular Dependencies**: Dependencies flow strictly downward. If crate A depends on B, crate B cannot directly or indirectly depend on A.
- **Granular Feature Flags**: Optional subsystems (e.g. terminal, git) can be toggled via Cargo features.

---

## 3. Editor Engine State & Coordinate System

The editor engine in `codex-editor` and `codex-buffer` maintains an immutable coordinate hierarchy:

### Coordinate Spaces

- **Byte Offset (`usize`)**: 0-indexed byte position in the UTF-8 buffer. Used for low-level slices, Tree-sitter byte ranges, and file I/O.
- **Char Index (`usize`)**: 0-indexed Unicode scalar value (codepoint) offset. Used as the primary index for Ropey character operations.
- **Position (`Position { line: usize, column: usize }`)**: 0-indexed line number and 0-indexed character offset within the line.
- **LSP Position (`lsp_types::Position { line: u32, character: u32 }`)**: 0-indexed line and UTF-16 code unit offset as mandated by the LSP 3.17 specification.
- **Display Point (`DisplayPoint { row: usize, col: usize }`)**: Tab-expanded, visual column position for on-screen cursor placement.

### Transactional Editing & Undo/Redo

All edits are executed as reversible atomic transactions:

```rust
pub struct Transaction {
    pub edits: Vec<Edit>,
    pub pre_selections: Vec<Selection>,
    pub post_selections: Vec<Selection>,
    pub timestamp: std::time::Instant,
}
```

- Inverted transactions are pushed onto the `undo_stack`.
- An `undo()` execution applies the inverted changes and pushes the original onto the `redo_stack`.
- Rapid typing keystrokes within 300ms without cursor movement are batched into a single undo step.

---

## 4. UI Architecture & Design System

The presentation layer (`codex-ui`) is built on GPUI:

- **Color Palette**: Dark graphite background (`#18181b`), deep navy surface panels (`#111827`), electric blue highlights (`#3b82f6`), subtle slate borders (`#27272a`).
- **Input Dispatch**: Integrated with GPUI `EntityInputHandler` and `actions!` macro for ergonomic command routing and full keyboard navigation.
- **Virtualization**: Visible lines are calculated based on window dimensions and scroll offset. Only visible lines plus an overscan margin are shaped and rendered.

---

## 5. Testing & Quality Assurance Architecture

Every subsystem includes:
- **Unit Tests**: Isolated unit verification of algorithms and data structures.
- **Property-Based Tests**: Fuzzing buffer edits and coordinate conversions with `proptest`.
- **Integration Tests**: End-to-end headless testing of multi-cursor editing, undo/redo consistency, and file operations.
- **CI Linting**: `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --all -- --check`.
