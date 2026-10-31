# Nodus Code — Native Rust Code Editor & IDE

**Nodus Code** is an exceptionally fast, lightweight, and extensible native code editor built from first principles in Rust, accelerated by GPUI.

## Vision & Architecture

- **Native Rust**: High-performance systems architecture with zero Electron or web view overhead.
- **Hardware-Accelerated UI**: Fluid 60+ FPS rendering powered by GPUI on Wayland and X11 on Linux, macOS, and Windows.
- **Rope Text Engine**: Fast, memory-efficient text editing using `ropey` with atomic reversible undo/redo.
- **Unified Editor State**: Single authoritative editor state maintaining consistent cursors, selections, and viewport synchrony.
- **Integrated Code Runner**: Asynchronous code execution subsystem (`codex-runner`) with compilation and real process execution for Rust and Python 3.
- **Output Panel**: Native console panel streaming stdout and stderr in real-time with auto-scrolling, clear, stop, and collapse controls.
- **Native Clipboard Integration**: System clipboard copy, cut, paste, and select all via GPUI platform APIs.
- **Decoupled Architecture**: All core engines are 100% decoupled from the UI framework and testable headlessly.

## Workspace Layout

```text
nodus-code/
├── crates/
│   ├── codex-app/         # Application entrypoint & GPUI window management (nodus binary)
│   ├── codex-ui/          # GPUI presentation layer, editor view, toolbar, output panel
│   ├── codex-runner/      # Code execution subsystem (rustc, python3, process lifecycle)
│   ├── codex-core/        # Shared domain types, IDs, traits, errors
│   ├── codex-editor/      # Editor state, cursors, selections, motions, clipboard, undo/redo
│   ├── codex-buffer/      # Rope buffer, coordinate conversion, transactions
│   ├── codex-syntax/      # Lexical analysis & token highlighting
│   ├── codex-config/      # TOML configuration, keymaps, themes
│   └── ...
├── .agents/skills/        # Specialized engineering skillset
└── ARCHITECTURE.md        # Architectural specification
```

## Code Runner & Keybindings

- **`F5`** or **`▶ Run` toolbar button**: Run the active buffer (or unsaved buffer snapshot).
- **`Shift+F5`** or **`■ Stop` toolbar button**: Stop currently active running process.
- **`Ctrl+\``** or **`Output` button**: Toggle the bottom Output Panel.

## Quick Start

### Prerequisites

- Rust stable (1.80+)
- Linux dependencies: Wayland / X11 libraries, Vulkan drivers

### Build & Run

```bash
cargo build --workspace
cargo run --bin nodus
```

### Run Tests

```bash
cargo test --workspace
```
