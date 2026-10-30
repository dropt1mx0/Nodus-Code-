---
name: gpui-development
description: Native GPU-accelerated UI engineering for CodeX using Zed's GPUI framework on Linux (Wayland/X11), implementing reactive views, focus handling, input dispatch, and custom styling.
risk: safe
source: https://github.com/zed-industries/zed/tree/main/crates/gpui
date_added: "2026-10-30"
---

# GPUI Development Skill for CodeX

This skill guides the construction of native, hardware-accelerated user interfaces in CodeX using GPUI on Linux and cross-platform targets.

## Use This Skill When
- Building CodeX application windows, views, panels, status bars, and modal sheets.
- Implementing custom text input handlers (`EntityInputHandler`, `ElementInputHandler`).
- Registering global and scoped keyboard shortcuts with `actions!` and key contexts.
- Crafting high-performance styling, typography, colors, and layout elements.
- Managing focus trees (`FocusHandle`) across editor tabs, terminal, and side panels.

## Do Not Use This Skill When
- Writing text buffer data structures (use `editor-engineering`).
- Writing core language server communication (use `lsp-engineering`).

---

## Core GPUI Architecture & Patterns (GPUI 0.2+)

### 1. Application Entry Point & Window Creation
```rust
use gpui::{
    App, Application, Bounds, Context, Pixels, Window, WindowBounds,
    WindowOptions, div, prelude::*, px, rgb, size,
};

pub fn run_app() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1200.0), px(800.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None, // Custom native titlebar
                ..Default::default()
            },
            |_, cx| cx.new(|cx| MainWorkspaceView::new(cx)),
        ).expect("Failed to open main window");

        cx.activate(true);
    });
}
```

### 2. View Component Implementation
Views implement the `Render` trait:
```rust
pub struct MainWorkspaceView {
    // Model references, state
}

impl Render for MainWorkspaceView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x18181b)) // Graphite dark background
            .text_color(rgb(0xf4f4f5))
            .child(self.render_titlebar(window, cx))
            .child(self.render_workspace_body(window, cx))
            .child(self.render_statusbar(window, cx))
    }
}
```

### 3. Keyboard Actions & Focus Management
```rust
use gpui::{actions, KeyBinding, FocusHandle, Focusable};

actions!(codex, [OpenCommandPalette, ToggleTerminal, SaveDocument, CloseTab]);

impl Focusable for EditorView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}
```

### 4. Linux Compatibility & Backend Requirements
- On Linux, GPUI utilizes `blade-graphics` (Vulkan) with automatic Wayland (`wayland-client`) and X11 (`x11rb`) fallback.
- In `Cargo.lock`, pin `libc = "=0.2.189"` to maintain compatibility with `xattr-0.2.3` under Linux GNU targets.

---

## Practical Checklist
- [ ] Are all UI elements styled using the CodeX design system (dark graphite, electric blue accents)?
- [ ] Is every view keyboard-navigable with clear focus indicators?
- [ ] Are expensive computations avoided inside the `render()` function?
- [ ] Does window resizing maintain correct viewport bounds without flickering?
- [ ] Are animations smooth and 60+ FPS without dropped frames?
