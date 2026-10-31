//! Nodus Code UI — High-performance GPUI presentation layer, editor view, canvas, and workspace chrome.

pub mod output_panel;

use codex_core::Position;
use codex_editor::{CursorMotion, EditorState, Selection};
use codex_runner::{ExecutionManager, ExecutionRequest, ExecutionState, Language, OutputKind};
use codex_syntax::{highlight_line_rust, SyntaxCategory};
use gpui::{
    div, prelude::*, px, rgb, rgba, App, ClipboardItem, Context, FocusHandle, Focusable,
    KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Render,
    ScrollDelta, ScrollWheelEvent, Window,
};
use output_panel::OutputPanelState;
use std::path::PathBuf;

/// Styled fragment of text for rendering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyledFragment {
    pub text: String,
    pub category: Option<SyntaxCategory>,
}

/// The primary code editor view component rendering line numbers, buffer text, cursors, and selections.
pub struct EditorView {
    editor: EditorState,
    focus_handle: Option<FocusHandle>,
    line_height: Pixels,
    char_width: Pixels,
    gutter_width: Pixels,
    is_dragging: bool,
    drag_anchor: usize,
    runner: ExecutionManager,
    output: OutputPanelState,
}

impl EditorView {
    /// Creates a new `EditorView` wrapping an `EditorState`.
    pub fn new(editor: EditorState, cx: &mut Context<Self>) -> Self {
        let focus_handle = Some(cx.focus_handle());
        let runner = ExecutionManager::new();
        let rx = runner.receiver();

        // Asynchronously forward background execution events into the GPUI UI loop
        cx.spawn(async move |this, cx| {
            while let Ok(event) = rx.recv_async().await {
                let _ = this.update(&mut *cx, |view, cx| {
                    view.output.handle_event(event);
                    cx.notify();
                });
            }
        })
        .detach();

        Self {
            editor,
            focus_handle,
            line_height: px(22.0),
            char_width: px(8.4),
            gutter_width: px(56.0),
            is_dragging: false,
            drag_anchor: 0,
            runner,
            output: OutputPanelState::new(),
        }
    }

    /// Access to the internal editor state.
    pub fn editor(&self) -> &EditorState {
        &self.editor
    }

    /// Mutable access to the internal editor state.
    pub fn editor_mut(&mut self) -> &mut EditorState {
        &mut self.editor
    }

    /// Access to the output panel state.
    pub fn output_panel(&self) -> &OutputPanelState {
        &self.output
    }

    /// Mutable access to the output panel state.
    pub fn output_panel_mut(&mut self) -> &mut OutputPanelState {
        &mut self.output
    }

    /// Starts execution of the current editor buffer.
    pub fn run_active_file(&mut self, cx: &mut Context<Self>) {
        let code = self.editor.buffer().to_string();
        let file_path = self.editor.buffer().file_path().map(PathBuf::from);

        let language = file_path
            .as_ref()
            .and_then(|p| Language::from_file_path(p))
            .unwrap_or_else(|| {
                // Heuristic detection if unsaved or without extension
                let trimmed = code.trim_start();
                if trimmed.starts_with("#!") && trimmed.contains("python")
                    || code.contains("def ")
                    || code.contains("import ")
                    || code.contains("print(")
                {
                    Language::Python
                } else {
                    Language::Rust
                }
            });

        self.output.clear();
        self.output.is_visible = true;

        let req = ExecutionRequest::new(language, code, file_path, None);
        let id = self.runner.start_execution(req);
        self.output.active_id = Some(id);
        self.output.active_language = Some(language);
        self.output.state = ExecutionState::Preparing;
        cx.notify();
    }

    /// Terminates the active execution if one is running.
    pub fn stop_execution(&mut self, cx: &mut Context<Self>) {
        if self.runner.stop() {
            cx.notify();
        }
    }

    /// Converts screen (x, y) coordinates to buffer (line, column) Position.
    pub fn pixel_to_position(&self, x: Pixels, y: Pixels) -> Position {
        // Header height is 40px, top padding is 4px
        let content_top = 44.0;
        let line_height_val = f32::from(self.line_height);
        let char_width_val = f32::from(self.char_width);
        // Gutter width is 56px, left text padding is 8px
        let content_left = f32::from(self.gutter_width) + 8.0;

        let total_lines = self.editor.buffer().len_lines();
        if total_lines == 0 {
            return Position::new(0, 0);
        }

        let click_y = (f32::from(y) - content_top).max(0.0);
        let line_rel = (click_y / line_height_val).floor() as usize;
        let clicked_line =
            (self.editor.scroll_top_line() + line_rel).min(total_lines.saturating_sub(1));

        let click_x = (f32::from(x) - content_left).max(0.0);
        let clicked_col = (click_x / char_width_val).round() as usize;
        let line_len = self.editor.buffer().line_len_chars(clicked_line);
        let col = clicked_col.min(line_len);

        Position::new(clicked_line, col)
    }

    fn handle_key_down(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let key = event.keystroke.key.to_lowercase();
        let ctrl = event.keystroke.modifiers.control || event.keystroke.modifiers.platform;
        let shift = event.keystroke.modifiers.shift;
        let alt = event.keystroke.modifiers.alt;

        match key.as_str() {
            // Execution & Runner Shortcuts
            "f5" => {
                if shift {
                    self.stop_execution(cx);
                } else {
                    self.run_active_file(cx);
                }
            }
            "`" if ctrl && !shift && !alt => {
                self.output.toggle_visibility();
                cx.notify();
            }

            // Clipboard & Selection Shortcuts
            "c" if ctrl && !shift && !alt => {
                if let Some(text) = self.editor.copy_selection() {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                }
            }
            "x" if ctrl && !shift && !alt => {
                if let Some(text) = self.editor.cut_selection() {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                }
            }
            "v" if ctrl && !shift && !alt => {
                if let Some(item) = cx.read_from_clipboard() {
                    if let Some(text) = item.text() {
                        self.editor.paste_text(&text);
                    }
                }
            }
            "a" if ctrl && !shift && !alt => {
                self.editor.select_all();
            }
            "z" if ctrl && !alt => {
                if shift {
                    self.editor.redo();
                } else {
                    self.editor.undo();
                }
            }
            "y" if ctrl && !alt => {
                self.editor.redo();
            }

            // Navigation Motions
            "left" | "arrowleft" | "arrow_left" => {
                let motion = if ctrl {
                    CursorMotion::WordLeft
                } else {
                    CursorMotion::Left
                };
                self.editor.move_cursors(motion, shift);
            }
            "right" | "arrowright" | "arrow_right" => {
                let motion = if ctrl {
                    CursorMotion::WordRight
                } else {
                    CursorMotion::Right
                };
                self.editor.move_cursors(motion, shift);
            }
            "up" | "arrowup" | "arrow_up" => {
                self.editor.move_cursors(CursorMotion::Up, shift);
            }
            "down" | "arrowdown" | "arrow_down" => {
                self.editor.move_cursors(CursorMotion::Down, shift);
            }
            "home" => {
                let motion = if ctrl {
                    CursorMotion::FileStart
                } else {
                    CursorMotion::LineStart
                };
                self.editor.move_cursors(motion, shift);
            }
            "end" => {
                let motion = if ctrl {
                    CursorMotion::FileEnd
                } else {
                    CursorMotion::LineEnd
                };
                self.editor.move_cursors(motion, shift);
            }
            "pageup" | "page_up" => {
                let motion = if ctrl {
                    CursorMotion::FileStart
                } else {
                    CursorMotion::PageUp
                };
                self.editor.move_cursors(motion, shift);
            }
            "pagedown" | "page_down" => {
                let motion = if ctrl {
                    CursorMotion::FileEnd
                } else {
                    CursorMotion::PageDown
                };
                self.editor.move_cursors(motion, shift);
            }

            // Text Editing
            "backspace" => {
                self.editor.backspace();
            }
            "delete" => {
                self.editor.delete_forward();
            }
            "enter" => {
                self.editor.insert_newline_with_indent();
            }
            "tab" => {
                self.editor.insert_text("    ");
            }

            _ => {
                // Printable characters (only when Ctrl/Alt modifiers are not active)
                if !ctrl && !alt {
                    if let Some(ref text) = event.keystroke.key_char {
                        if !text.is_empty() && !text.chars().any(|c| c.is_control()) {
                            self.editor.insert_text(text);
                        }
                    } else if event.keystroke.key.chars().count() == 1 {
                        let c = event.keystroke.key.chars().next().unwrap();
                        if !c.is_control() {
                            let text = if shift && c.is_ascii_lowercase() {
                                c.to_ascii_uppercase().to_string()
                            } else {
                                event.keystroke.key.clone()
                            };
                            self.editor.insert_text(&text);
                        }
                    }
                }
            }
        }
        cx.notify();
    }

    fn handle_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(ref handle) = self.focus_handle {
            window.focus(handle);
        }

        if event.button == MouseButton::Left {
            let pos = self.pixel_to_position(event.position.x, event.position.y);
            let target_char = self.editor.buffer().position_to_char(pos);

            if event.click_count == 2 {
                self.editor.select_word_at(target_char);
                self.is_dragging = false;
            } else if event.click_count >= 3 {
                self.editor.select_line_at(pos.line);
                self.is_dragging = false;
            } else if event.modifiers.shift {
                let anchor = self.editor.primary_selection().anchor;
                self.editor
                    .set_selections(vec![Selection::new(anchor, target_char)]);
                self.is_dragging = true;
                self.drag_anchor = anchor;
            } else {
                self.editor
                    .set_selections(vec![Selection::point(target_char)]);
                self.is_dragging = true;
                self.drag_anchor = target_char;
            }
            cx.notify();
        }
    }

    fn handle_mouse_move(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if self.is_dragging {
            let pos = self.pixel_to_position(event.position.x, event.position.y);
            let target_char = self.editor.buffer().position_to_char(pos);
            self.editor
                .set_selections(vec![Selection::new(self.drag_anchor, target_char)]);
            cx.notify();
        }
    }

    fn handle_mouse_up(&mut self, _event: &MouseUpEvent, _cx: &mut Context<Self>) {
        self.is_dragging = false;
    }

    fn handle_scroll_wheel(&mut self, event: &ScrollWheelEvent, cx: &mut Context<Self>) {
        let delta_y = match event.delta {
            ScrollDelta::Lines(lines) => lines.y,
            ScrollDelta::Pixels(pixels) => f32::from(pixels.y) / f32::from(self.line_height),
        };

        if delta_y.abs() > 0.01 {
            let lines_to_scroll = (-delta_y.round()) as isize;
            self.editor.scroll_by(lines_to_scroll);
            cx.notify();
        }
    }

    fn color_for_syntax(&self, category: SyntaxCategory) -> gpui::Rgba {
        match category {
            SyntaxCategory::Keyword => rgb(0xf43f5e),  // Rose
            SyntaxCategory::Function => rgb(0x38bdf8), // Sky blue
            SyntaxCategory::Type => rgb(0xa78bfa),     // Lavender
            SyntaxCategory::String => rgb(0x34d399),   // Emerald
            SyntaxCategory::Number => rgb(0xfbbf24),   // Amber
            SyntaxCategory::Comment => rgb(0x71717a),  // Muted slate
            SyntaxCategory::Operator => rgb(0xe4e4e7), // Light
            _ => rgb(0xf4f4f5),
        }
    }

    /// Segments line text into contiguous styled fragments, preserving all whitespace.
    pub fn build_line_fragments(
        &self,
        line_text: &str,
        line_start_char: usize,
    ) -> Vec<StyledFragment> {
        let spans = highlight_line_rust(line_text, line_start_char);
        let chars: Vec<char> = line_text.chars().collect();
        let total_chars = chars.len();

        if total_chars == 0 {
            return vec![StyledFragment {
                text: " ".to_string(),
                category: None,
            }];
        }

        if spans.is_empty() {
            return vec![StyledFragment {
                text: line_text.to_string(),
                category: None,
            }];
        }

        let mut fragments = Vec::new();
        let mut cur = 0;

        for span in spans {
            let span_start = span
                .range
                .start
                .saturating_sub(line_start_char)
                .min(total_chars);
            let span_end = span
                .range
                .end
                .saturating_sub(line_start_char)
                .min(total_chars);

            if span_start > cur {
                let gap_text: String = chars[cur..span_start].iter().collect();
                fragments.push(StyledFragment {
                    text: gap_text,
                    category: None,
                });
                cur = span_start;
            }

            if span_end > cur {
                let span_text: String = chars[cur..span_end].iter().collect();
                fragments.push(StyledFragment {
                    text: span_text,
                    category: Some(span.category),
                });
                cur = span_end;
            }
        }

        if cur < total_chars {
            let rem_text: String = chars[cur..].iter().collect();
            fragments.push(StyledFragment {
                text: rem_text,
                category: None,
            });
        }

        fragments
    }

    /// Renders the integrated bottom Output Panel for stdout/stderr logs.
    pub fn render_output_panel(&self, cx: &mut Context<Self>) -> gpui::Div {
        let is_running = self.runner.is_running();
        let state = self.output.state;
        let total_output_lines = self.output.lines.len();
        let start_idx = self.output.scroll_top_line.min(total_output_lines);
        let end_idx = (start_idx + self.output.visible_line_count).min(total_output_lines);
        let visible_lines = if total_output_lines > 0 {
            &self.output.lines[start_idx..end_idx]
        } else {
            &[]
        };

        div()
            .flex()
            .flex_col()
            .h(px(220.0))
            .bg(rgb(0x0f172a)) // Charcoal slate
            .border_t_1()
            .border_color(rgb(0x27272a))
            // Output Panel Header Bar
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(px(32.0))
                    .bg(rgb(0x111827))
                    .border_b_1()
                    .border_color(rgb(0x27272a))
                    .px_3()
                    // Left: OUTPUT title & status info
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(rgb(0x60a5fa))
                                    .child("OUTPUT"),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py(px(2.0))
                                    .rounded_sm()
                                    .text_xs()
                                    .bg(match state {
                                        ExecutionState::Running
                                        | ExecutionState::Compiling
                                        | ExecutionState::Preparing => rgb(0x1e3a8a),
                                        ExecutionState::Stopping => rgb(0x7c2d12),
                                        ExecutionState::Finished => rgb(0x064e3b),
                                        ExecutionState::Failed => rgb(0x7f1d1d),
                                        ExecutionState::Idle => rgb(0x27272a),
                                    })
                                    .text_color(match state {
                                        ExecutionState::Running
                                        | ExecutionState::Compiling
                                        | ExecutionState::Preparing => rgb(0x93c5fd),
                                        ExecutionState::Stopping => rgb(0xfdba74),
                                        ExecutionState::Finished => rgb(0x6ee7b7),
                                        ExecutionState::Failed => rgb(0xfca5a5),
                                        ExecutionState::Idle => rgb(0xa1a1aa),
                                    })
                                    .child(state.display_name()),
                            )
                            .child(if let Some(target) = &self.output.target_name {
                                div()
                                    .text_xs()
                                    .text_color(rgb(0xd4d4d8))
                                    .child(target.clone())
                            } else {
                                div()
                            })
                            .child(if let Some(lang) = self.output.active_language {
                                div()
                                    .text_xs()
                                    .text_color(rgb(0x38bdf8))
                                    .child(format!("({})", lang.display_name()))
                            } else {
                                div()
                            })
                            .child(if let Some(ms) = self.output.duration_ms {
                                div()
                                    .text_xs()
                                    .text_color(rgb(0xa1a1aa))
                                    .child(format!("{:.2}s", ms as f64 / 1000.0))
                            } else {
                                div()
                            }),
                    )
                    // Right: Actions (Auto-scroll, Clear, Stop, Close)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            // Auto-scroll toggle
                            .child(
                                div()
                                    .text_xs()
                                    .cursor_pointer()
                                    .text_color(if self.output.auto_scroll {
                                        rgb(0x60a5fa)
                                    } else {
                                        rgb(0x71717a)
                                    })
                                    .child(if self.output.auto_scroll {
                                        "Auto-scroll: ON"
                                    } else {
                                        "Auto-scroll: OFF"
                                    })
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| {
                                            this.output.auto_scroll = !this.output.auto_scroll;
                                            if this.output.auto_scroll {
                                                this.output.scroll_to_bottom();
                                            }
                                            cx.notify();
                                        }),
                                    ),
                            )
                            // Clear Button
                            .child(
                                div()
                                    .px_2()
                                    .py(px(2.0))
                                    .rounded_sm()
                                    .bg(rgb(0x1f2937))
                                    .text_color(rgb(0xd4d4d8))
                                    .text_xs()
                                    .cursor_pointer()
                                    .hover(|s| s.bg(rgb(0x374151)))
                                    .child("Clear")
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| {
                                            this.output.clear();
                                            cx.notify();
                                        }),
                                    ),
                            )
                            // Stop Button (visible while running)
                            .child(if is_running {
                                div()
                                    .px_2()
                                    .py(px(2.0))
                                    .rounded_sm()
                                    .bg(rgb(0xdc2626))
                                    .text_color(rgb(0xffffff))
                                    .text_xs()
                                    .cursor_pointer()
                                    .hover(|s| s.bg(rgb(0xb91c1c)))
                                    .child("Stop")
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| {
                                            this.stop_execution(cx);
                                        }),
                                    )
                            } else {
                                div()
                            })
                            // Close Panel Button
                            .child(
                                div()
                                    .px(px(6.0))
                                    .py(px(2.0))
                                    .text_sm()
                                    .text_color(rgb(0x9ca3af))
                                    .cursor_pointer()
                                    .hover(|s| s.text_color(rgb(0xffffff)))
                                    .child("✕")
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| {
                                            this.output.is_visible = false;
                                            cx.notify();
                                        }),
                                    ),
                            ),
                    ),
            )
            // Log Lines Viewport
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .overflow_hidden()
                    .p_2()
                    .on_scroll_wheel(cx.listener(|this, event: &ScrollWheelEvent, _window, cx| {
                        match event.delta {
                            ScrollDelta::Lines(delta) => {
                                if delta.y > 0.0 {
                                    this.output.scroll_up(delta.y.abs().round() as usize);
                                } else if delta.y < 0.0 {
                                    this.output.scroll_down(delta.y.abs().round() as usize);
                                }
                                cx.notify();
                            }
                            ScrollDelta::Pixels(delta) => {
                                let lines =
                                    (f32::from(delta.y).abs() / 20.0).round().max(1.0) as usize;
                                if f32::from(delta.y) > 0.0 {
                                    this.output.scroll_up(lines);
                                } else if f32::from(delta.y) < 0.0 {
                                    this.output.scroll_down(lines);
                                }
                                cx.notify();
                            }
                        }
                    }))
                    .children(if total_output_lines == 0 {
                        vec![div()
                            .text_xs()
                            .text_color(rgb(0x71717a))
                            .child("No execution output. Press F5 or click Run to execute.")]
                    } else {
                        visible_lines
                            .iter()
                            .map(|line| {
                                let (color, prefix) = match line.kind {
                                    OutputKind::Stdout => (rgb(0xf4f4f5), ""),
                                    OutputKind::Stderr => (rgb(0xf43f5e), "[stderr] "),
                                    OutputKind::Info => (rgb(0x60a5fa), ""),
                                    OutputKind::Success => (rgb(0x34d399), ""),
                                    OutputKind::Error => (rgb(0xf87171), ""),
                                };
                                div()
                                    .flex()
                                    .items_center()
                                    .h(px(20.0))
                                    .text_xs()
                                    .text_color(color)
                                    .child(format!("{}{}", prefix, line.text))
                            })
                            .collect()
                    }),
            )
    }
}

impl Focusable for EditorView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.focus_handle
            .clone()
            .unwrap_or_else(|| cx.focus_handle())
    }
}

impl Render for EditorView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let cursor_pos = self.editor.cursor_position();
        let total_lines = self.editor.buffer().len_lines();
        let file_name = self
            .editor
            .buffer()
            .file_path()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "main.rs".to_string());
        let is_dirty = self.editor.buffer().is_dirty();

        let visible_range = self.editor.visible_line_range();
        let primary_sel = self.editor.primary_selection();
        let sel_range = primary_sel.range();
        let has_selection = !primary_sel.is_empty();

        let mut root = div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x18181b)) // Graphite dark background
            .text_color(rgb(0xf4f4f5))
            .font_family("monospace");

        if let Some(ref handle) = self.focus_handle {
            root = root.track_focus(handle);
        }

        root.on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
            this.handle_key_down(event, cx);
        }))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, event: &MouseDownEvent, window, cx| {
                this.handle_mouse_down(event, window, cx);
            }),
        )
        .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _window, cx| {
            this.handle_mouse_move(event, cx);
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|this, event: &MouseUpEvent, _window, cx| {
                this.handle_mouse_up(event, cx);
            }),
        )
        .on_scroll_wheel(cx.listener(|this, event: &ScrollWheelEvent, _window, cx| {
            this.handle_scroll_wheel(event, cx);
        }))
        // Header / Tab Bar & Toolbar Controls
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .h(px(40.0))
                .bg(rgb(0x111827)) // Deep navy
                .border_b_1()
                .border_color(rgb(0x27272a))
                .px_3()
                // Left Tab
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_3()
                        .py_1()
                        .bg(rgb(0x18181b))
                        .rounded_t_md()
                        .border_t_2()
                        .border_color(rgb(0x3b82f6)) // Electric blue top accent
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(div().text_color(rgb(0x38bdf8)).child("NODUS"))
                                .child(div().text_color(rgb(0xa1a1aa)).child("—"))
                                .child(file_name),
                        )
                        .child(if is_dirty {
                            div().size_2().rounded_full().bg(rgb(0x60a5fa))
                        } else {
                            div()
                        }),
                )
                // Right Toolbar Controls (Run, Stop, Output Toggle)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        // Run / Stop Button
                        .child(if self.runner.is_running() {
                            div()
                                .flex()
                                .items_center()
                                .gap_1()
                                .px_3()
                                .py_1()
                                .rounded_md()
                                .bg(rgb(0xdc2626)) // Red stop button
                                .hover(|s| s.bg(rgb(0xb91c1c)))
                                .text_xs()
                                .text_color(rgb(0xffffff))
                                .cursor_pointer()
                                .child("■ Stop (Shift+F5)")
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        this.stop_execution(cx);
                                    }),
                                )
                        } else {
                            div()
                                .flex()
                                .items_center()
                                .gap_1()
                                .px_3()
                                .py_1()
                                .rounded_md()
                                .bg(rgb(0x2563eb)) // Electric blue run button
                                .hover(|s| s.bg(rgb(0x1d4ed8)))
                                .text_xs()
                                .text_color(rgb(0xffffff))
                                .cursor_pointer()
                                .child("▶ Run (F5)")
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        this.run_active_file(cx);
                                    }),
                                )
                        })
                        // Output Panel Toggle Button
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1_5()
                                .px_2()
                                .py_1()
                                .rounded_md()
                                .bg(if self.output.is_visible {
                                    rgb(0x27272a)
                                } else {
                                    rgb(0x18181b)
                                })
                                .hover(|s| s.bg(rgb(0x3f3f46)))
                                .border_1()
                                .border_color(rgb(0x3f3f46))
                                .text_xs()
                                .text_color(rgb(0xe4e4e7))
                                .cursor_pointer()
                                .child("Output")
                                .child(if self.runner.is_running() {
                                    div().size_2().rounded_full().bg(rgb(0x60a5fa))
                                } else if !self.output.lines.is_empty() {
                                    div().size_2().rounded_full().bg(rgb(0x34d399))
                                } else {
                                    div()
                                })
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        this.output.toggle_visibility();
                                        cx.notify();
                                    }),
                                ),
                        ),
                ),
        )
        // Editor Body (Gutter + Text Canvas)
        .child(
            div()
                .flex()
                .flex_1()
                .overflow_hidden()
                // Gutter with line numbers
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .w(self.gutter_width)
                        .bg(rgb(0x131316))
                        .border_r_1()
                        .border_color(rgb(0x27272a))
                        .py_1()
                        .children(visible_range.clone().map(|line_idx| {
                            let is_active = line_idx == cursor_pos.line;
                            div()
                                .h(self.line_height)
                                .pr_2()
                                .flex()
                                .justify_end()
                                .items_center()
                                .text_sm()
                                .text_color(if is_active {
                                    rgb(0x60a5fa) // Electric blue
                                } else {
                                    rgb(0x52525b) // Slate muted
                                })
                                .child((line_idx + 1).to_string())
                        })),
                )
                // Text Canvas
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .bg(rgb(0x18181b))
                        .py_1()
                        .px_2()
                        .overflow_hidden()
                        .children(visible_range.clone().map(|line_idx| {
                            let is_active = line_idx == cursor_pos.line;
                            let line_rope = self.editor.buffer().line(line_idx);
                            let line_text = line_rope
                                .map(|l| l.to_string())
                                .unwrap_or_default()
                                .trim_end_matches(&['\r', '\n'][..])
                                .to_string();

                            let line_start_char = self
                                .editor
                                .buffer()
                                .position_to_char(Position::new(line_idx, 0));
                            let line_len = line_text.chars().count();
                            let line_end_char = line_start_char + line_len;

                            let fragments = self.build_line_fragments(&line_text, line_start_char);

                            // Selection calculation for this line
                            let mut selection_rect = div();
                            if has_selection
                                && sel_range.start <= line_end_char
                                && sel_range.end >= line_start_char
                            {
                                let sel_start_col = sel_range
                                    .start
                                    .saturating_sub(line_start_char)
                                    .min(line_len);
                                let sel_end_col =
                                    sel_range.end.saturating_sub(line_start_char).min(line_len);
                                let spans_past_line = sel_range.end > line_end_char;

                                if sel_end_col > sel_start_col || spans_past_line {
                                    let extra_w = if spans_past_line { 0.6 } else { 0.0 };
                                    let sel_left = px(sel_start_col as f32 * 8.4);
                                    let sel_width = px(((sel_end_col - sel_start_col) as f32
                                        + extra_w)
                                        .max(0.5)
                                        * 8.4);

                                    selection_rect = div()
                                        .absolute()
                                        .top_0()
                                        .left(sel_left)
                                        .w(sel_width)
                                        .h(self.line_height)
                                        .bg(rgba(0x2563eb55)); // Translucent royal blue selection highlight
                                }
                            }

                            div()
                                .flex()
                                .items_center()
                                .h(self.line_height)
                                .relative()
                                .bg(if is_active {
                                    rgba(0x27272a44) // Subtle active line background
                                } else {
                                    rgba(0x00000000)
                                })
                                // Selection highlight overlay
                                .child(selection_rect)
                                // Syntax highlighted text line
                                .child(div().flex().items_center().children(
                                    fragments.into_iter().map(|frag| {
                                        div()
                                            .text_color(
                                                frag.category.map_or(rgb(0xf4f4f5), |cat| {
                                                    self.color_for_syntax(cat)
                                                }),
                                            )
                                            .child(frag.text)
                                    }),
                                ))
                                // Blinking electric blue cursor caret
                                .child(if is_active {
                                    let cursor_x = px(cursor_pos.column as f32 * 8.4);
                                    div()
                                        .absolute()
                                        .top(px(2.0))
                                        .left(cursor_x)
                                        .w(px(2.0))
                                        .h(px(18.0))
                                        .bg(rgb(0x60a5fa))
                                } else {
                                    div()
                                })
                        })),
                ),
        )
        // Bottom Output Panel (collapsible)
        .child(if self.output.is_visible {
            self.render_output_panel(cx)
        } else {
            div()
        })
        // Status Bar
        .child(
            div()
                .flex()
                .justify_between()
                .items_center()
                .h(px(26.0))
                .bg(rgb(0x111827)) // Deep navy
                .border_t_1()
                .border_color(rgb(0x27272a))
                .px_3()
                .text_xs()
                .text_color(rgb(0xa1a1aa))
                // Left status
                .child(
                    div()
                        .flex()
                        .gap_4()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1()
                                .child("git:")
                                .child(div().text_color(rgb(0x60a5fa)).child("main")),
                        )
                        .child(if self.runner.is_running() {
                            let lang_str = self
                                .output
                                .active_language
                                .map(|l| l.display_name())
                                .unwrap_or("code");
                            format!("Running ({})...", lang_str)
                        } else if has_selection {
                            let sel = primary_sel.range();
                            format!("{} chars selected", sel.end - sel.start)
                        } else {
                            "Ready".to_string()
                        }),
                )
                // Right status
                .child({
                    let active_lang = self
                        .editor
                        .buffer()
                        .file_path()
                        .and_then(Language::from_file_path)
                        .unwrap_or_else(|| {
                            let code = self.editor.buffer().to_string();
                            if code.contains("def ")
                                || code.contains("import ")
                                || code.contains("print(")
                            {
                                Language::Python
                            } else {
                                Language::Rust
                            }
                        });

                    div()
                        .flex()
                        .gap_4()
                        .child(format!(
                            "Ln {}, Col {}",
                            cursor_pos.line + 1,
                            cursor_pos.column + 1
                        ))
                        .child(format!("{} lines", total_lines))
                        .child("Spaces: 4")
                        .child("UTF-8")
                        .child(
                            div()
                                .text_color(rgb(0x38bdf8))
                                .child(active_lang.display_name()),
                        )
                }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_line_fragments_preserve_all_whitespace() {
        let editor = EditorState::from_str("    let x = 42; // comment\n");
        let view = EditorView {
            editor,
            focus_handle: None,
            line_height: px(22.0),
            char_width: px(8.4),
            gutter_width: px(56.0),
            is_dragging: false,
            drag_anchor: 0,
            runner: ExecutionManager::new(),
            output: OutputPanelState::new(),
        };

        let fragments = view.build_line_fragments("    let x = 42; // comment", 0);
        let reconstructed: String = fragments.iter().map(|f| f.text.as_str()).collect();
        assert_eq!(reconstructed, "    let x = 42; // comment");
        // Verify leading whitespace is preserved in first fragment
        assert_eq!(fragments[0].text, "    ");
        assert_eq!(fragments[0].category, None);
        // Verify keyword 'let'
        assert_eq!(fragments[1].text, "let");
        assert_eq!(fragments[1].category, Some(SyntaxCategory::Keyword));
    }

    #[test]
    fn test_pixel_to_position_calculations() {
        let text = "first line\nsecond line with more characters\nthird";
        let editor = EditorState::from_str(text);
        let view = EditorView {
            editor,
            focus_handle: None,
            line_height: px(22.0),
            char_width: px(8.4),
            gutter_width: px(56.0),
            is_dragging: false,
            drag_anchor: 0,
            runner: ExecutionManager::new(),
            output: OutputPanelState::new(),
        };

        // Header: 40px + 4px padding = 44px top
        // Gutter: 56px + 8px padding = 64px left
        // Clicking at x=64, y=44 -> line 0, col 0
        let pos = view.pixel_to_position(px(64.0), px(44.0));
        assert_eq!(pos, Position::new(0, 0));

        // Clicking at x=64 + 5 * 8.4 = 106.0, y=44.0 -> line 0, col 5
        let pos = view.pixel_to_position(px(106.0), px(44.0));
        assert_eq!(pos, Position::new(0, 5));

        // Clicking line 1 (y = 44 + 22 = 66)
        let pos = view.pixel_to_position(px(64.0), px(66.0));
        assert_eq!(pos, Position::new(1, 0));

        // Clicking beyond line length clamps to line length
        let pos = view.pixel_to_position(px(1000.0), px(44.0));
        assert_eq!(pos, Position::new(0, 10)); // "first line" has len 10
    }

    #[test]
    fn test_output_panel_state_operations() {
        let mut state = OutputPanelState::new();
        assert!(!state.is_visible);
        assert_eq!(state.state, ExecutionState::Idle);

        state.toggle_visibility();
        assert!(state.is_visible);

        state.add_line(codex_runner::OutputLine::stdout("test output line"));
        assert_eq!(state.lines.len(), 1);
        assert_eq!(state.lines[0].text, "test output line");

        state.clear();
        assert_eq!(state.lines.len(), 0);
    }
}
