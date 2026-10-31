# CodeX — Native Rust Code Editor & IDE

CodeX is an exceptionally fast, lightweight, and extensible native code editor built from first principles in Rust, accelerated by GPUI.

## Vision & Architecture

- **Native Rust**: High-performance systems architecture with zero Electron or web view overhead.
- **Hardware-Accelerated UI**: Fluid 60+ FPS rendering powered by GPUI on Wayland and X11 on Linux, macOS, and Windows.
- **Rope Text Engine**: Fast, memory-efficient text editing using `ropey` with atomic reversible undo/redo.
- **Grammar & Intelligence**: Tree-sitter incremental parsing and full Language Server Protocol (LSP 3.17+) client support.
- **Decoupled Architecture**: All core engines are 100% decoupled from the UI framework and testable headlessly.

## Workspace Layout

```text
codex/
├── crates/
│   ├── codex-app/         # Application entrypoint & GPUI window management
│   ├── codex-ui/          # GPUI presentation layer, editor view, canvas
│   ├── codex-core/        # Shared domain types, IDs, traits, errors
│   ├── codex-editor/      # Editor state, cursors, selections, motions, undo/redo
│   ├── codex-buffer/      # Rope buffer, coordinate conversion, transactions
│   ├── codex-syntax/      # Tree-sitter parsing & highlighting
│   ├── codex-config/      # TOML configuration, keymaps, themes
│   └── ...
├── .agents/skills/        # Specialized engineering skillset
├── ARCHITECTURE.md        # Architectural specification
└── tests/                 # Integration test suite
```

## Quick Start

### Prerequisites

- Rust stable (1.90+)
- Linux dependencies: Wayland / X11 libraries, Vulkan drivers

### Build & Run

```bash
cargo build --workspace
cargo run --bin codex-app
```

### Run Tests

```bash
cargo test --workspace
```
# Nodus-Code-
