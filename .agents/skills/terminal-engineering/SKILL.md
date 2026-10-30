---
name: terminal-engineering
description: Integrated native terminal emulator architecture for CodeX using portable-pty, ANSI/VT escape sequence parsing, terminal grid state, and PTY process lifecycle management.
risk: safe
source: https://github.com/wezterm/wezterm/tree/main/crates/portable-pty
date_added: "2026-10-30"
---

# Terminal Engineering Skill for CodeX

This skill covers the design and implementation of the integrated native terminal subsystem in `codex-terminal`.

## Use This Skill When
- Allocating pseudo-terminals (PTY) with `portable-pty`.
- Detecting and launching user shells (Bash, Zsh, Fish) with proper environment inheritance.
- Parsing ANSI/VT100/xterm escape sequences and terminal control sequences.
- Managing terminal character grid, cursor positioning, and scrollback history.
- Synchronizing terminal window resize events (`PtySize`) with UI dimensions.

## Do Not Use This Skill When
- Writing simple stdout logging (use tracing/log).
- Interacting with language servers (use `lsp-engineering`).

---

## Core Terminal Engine Architecture

### 1. Native PTY Allocation & Shell Spawning
```rust
use portable_pty::{CommandBuilder, NativePtySystem, PtySize, PtySystem};

pub fn spawn_terminal_session(working_dir: Option<&std::path::Path>, cols: u16, rows: u16) -> Result<TerminalSession, TerminalError> {
    let pty_system = NativePtySystem::default();
    let pair = pty_system.openpty(PtySize {
        rows,
        cols,
        pixel_width: 0,
        pixel_height: 0,
    })?;

    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string());
    let mut cmd = CommandBuilder::new(shell);
    if let Some(dir) = working_dir {
        cmd.cwd(dir);
    }
    // Set modern terminal capabilities
    cmd.env("TERM", "xterm-256color");
    cmd.env("COLORTERM", "truecolor");

    let child = pair.slave.spawn_command(cmd)?;
    let reader = pair.master.try_clone_reader()?;
    let writer = pair.master.take_writer()?;

    Ok(TerminalSession { pair, child, reader, writer })
}
```

### 2. Dedicated Reader Thread & Terminal Grid Emulation
- Read PTY output in a dedicated background worker thread into a byte buffer.
- Feed byte chunks into a VT parser (e.g. `vte::Parser`) that drives screen cell updates.
- Keep terminal grid updates thread-safe using a lock-free or double-buffered screen state.

### 3. Terminal Resize Synchronization
Whenever the bottom panel or terminal tab changes pixel dimensions:
```rust
pub fn resize_terminal(&mut self, cols: u16, rows: u16) -> Result<(), TerminalError> {
    self.pair.master.resize(PtySize {
        rows,
        cols,
        pixel_width: 0,
        pixel_height: 0,
    })?;
    Ok(())
}
```

### 4. Input Forwarding
- Forward raw keystrokes, arrow keys, and control codes (`\x03` for Ctrl+C, `\x04` for EOF) directly to the PTY master writer.
- Handle bracketed paste mode for safe pasting of multiline text.

---

## Practical Checklist
- [ ] Is the terminal connected to a real PTY (never a simulated text field)?
- [ ] Are terminal resize events delivered promptly to avoid display corruption?
- [ ] Is scrollback memory capped to prevent unbounded RAM usage?
- [ ] Are child shell processes killed cleanly when terminal tabs close?
- [ ] Are ANSI color codes and 24-bit truecolor rendered accurately?
