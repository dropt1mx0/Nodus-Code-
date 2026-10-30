//! Codex UI — High-performance GPUI presentation layer, editor view, canvas, and workspace chrome.

use codex_core::Position;
use codex_editor::{CursorMotion, EditorState, Selection};
use codex_syntax::{highlight_line_rust, SyntaxCategory};
use gpui::{
    div, prelude::*, px, rgb, rgba, App, Context, FocusHandle, Focusable,
    KeyDownEvent, MouseButton, MouseDownEvent, Pixels, Render, ScrollDelta,
    ScrollWheelEvent, Window,
};

/// The primary code editor view component rendering line numbers, buffer text, cursors, and selections.
pub struct EditorView {
    editor: EditorState,
    focus_handle: FocusHandle,
    line_height: Pixels,
    char_width: Pixels,
    gutter_width: Pixels,
}

impl EditorView {
    /// Creates a new `EditorView` wrapping an `EditorState`.
    pub fn new(editor: EditorState, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        Self {
            editor,
            focus_handle,
            line_height: px(22.0),
            char_width: px(8.4),
            gutter_width: px(56.0),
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

    fn handle_key_down(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let key = event.keystroke.key.to_lowercase();
        let ctrl = event.keystroke.modifiers.control || event.keystroke.modifiers.platform;
        let shift = event.keystroke.modifiers.shift;

        match key.as_str() {
            "left" => {
                let motion = if ctrl {
                    CursorMotion::WordLeft
                } else {
                    CursorMotion::Left
                };
                self.editor.move_cursors(motion, shift);
            }
            "right" => {
                let motion = if ctrl {
                    CursorMotion::WordRight
                } else {
                    CursorMotion::Right
                };
                self.editor.move_cursors(motion, shift);
            }
            "up" => self.editor.move_cursors(CursorMotion::Up, shift),
            "down" => self.editor.move_cursors(CursorMotion::Down, shift),
            "home" => self.editor.move_cursors(CursorMotion::LineStart, shift),
            "end" => self.editor.move_cursors(CursorMotion::LineEnd, shift),
            "pageup" => self.editor.move_cursors(CursorMotion::FileStart, shift),
            "pagedown" => self.editor.move_cursors(CursorMotion::FileEnd, shift),
            "backspace" => self.editor.backspace(),
            "delete" => self.editor.delete_forward(),
            "enter" => self.editor.insert_text("\n"),
            "tab" => self.editor.insert_text("    "),
            "z" if ctrl => {
                if shift {
                    self.editor.redo();
                } else {
                    self.editor.undo();
                }
            }
            "y" if ctrl => {
                self.editor.redo();
            }
            "a" if ctrl => {
                self.editor.select_all();
            }
            _ => {
                // Printable characters
                if !ctrl {
                    if let Some(ref text) = event.keystroke.key_char {
                        if !text.is_empty() && !text.chars().any(|c| c.is_control()) {
                            self.editor.insert_text(text);
                        }
                    } else if event.keystroke.key.chars().count() == 1 {
                        let c = event.keystroke.key.chars().next().unwrap();
                        if !c.is_control() {
                            self.editor.insert_text(&event.keystroke.key);
                        }
                    }
                }
            }
        }
        cx.notify();
    }

    fn handle_mouse_down(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        let x = event.position.x;
        let y = event.position.y;

        // Header height offset is roughly 40px
        let content_top = 40.0;
        let line_height_val = f32::from(self.line_height);
        let char_width_val = f32::from(self.char_width);
        let gutter_width_val = f32::from(self.gutter_width);

        let click_y = f32::from(y) - content_top;
        let line_rel = (click_y / line_height_val).floor().max(0.0) as usize;
        let clicked_line = self.editor.scroll_top_line() + line_rel;

        let click_x = f32::from(x) - gutter_width_val;
        let clicked_col = (click_x / char_width_val).round().max(0.0) as usize;

        let target_char = self.editor.buffer().position_to_char(Position::new(clicked_line, clicked_col));
        self.editor.set_selections(vec![Selection::point(target_char)]);
        cx.notify();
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
            SyntaxCategory::Keyword => rgb(0xf43f5e),    // Rose
            SyntaxCategory::Function => rgb(0x38bdf8),   // Sky blue
            SyntaxCategory::Type => rgb(0xa78bfa),       // Lavender
            SyntaxCategory::String => rgb(0x34d399),     // Emerald
            SyntaxCategory::Number => rgb(0xfbbf24),     // Amber
            SyntaxCategory::Comment => rgb(0x71717a),    // Muted slate
            SyntaxCategory::Operator => rgb(0xe4e4e7),   // Light
            _ => rgb(0xf4f4f5),
        }
    }
}

impl Focusable for EditorView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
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
            .unwrap_or_else(|| "untitled.rs".to_string());
        let is_dirty = self.editor.buffer().is_dirty();

        // Visible range
        let visible_range = self.editor.visible_line_range();
        let primary_sel = self.editor.primary_selection();
        let _sel_range = primary_sel.range();

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x18181b)) // Graphite dark background
            .text_color(rgb(0xf4f4f5))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                this.handle_key_down(event, cx);
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, _window, cx| {
                this.handle_mouse_down(event, cx);
            }))
            .on_scroll_wheel(cx.listener(|this, event: &ScrollWheelEvent, _window, cx| {
                this.handle_scroll_wheel(event, cx);
            }))
            // Header / Tab Bar
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(px(40.0))
                    .bg(rgb(0x111827)) // Deep navy
                    .border_b_1()
                    .border_color(rgb(0x27272a))
                    .px_3()
                    .gap_3()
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
                            .child(file_name)
                            .child(if is_dirty {
                                div().size_2().rounded_full().bg(rgb(0x60a5fa))
                            } else {
                                div()
                            }),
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

                                // Syntax spans for this line
                                let spans = highlight_line_rust(&line_text, line_start_char);

                                div()
                                    .flex()
                                    .items_center()
                                    .h(self.line_height)
                                    .bg(if is_active {
                                        rgba(0x27272a44) // Subtle active line background
                                    } else {
                                        rgba(0x00000000)
                                    })
                                    .child(
                                        div()
                                            .flex()
                                            .relative()
                                            .child(if spans.is_empty() {
                                                div()
                                                    .text_color(rgb(0xf4f4f5))
                                                    .child(if line_text.is_empty() {
                                                        " ".to_string()
                                                    } else {
                                                        line_text.clone()
                                                    })
                                            } else {
                                                // Render highlighted tokens
                                                div().flex().children(spans.into_iter().map(|span| {
                                                    let span_start_rel = span.range.start.saturating_sub(line_start_char);
                                                    let span_end_rel = span.range.end.saturating_sub(line_start_char);
                                                    let text: String = line_text
                                                        .chars()
                                                        .skip(span_start_rel)
                                                        .take(span_end_rel.saturating_sub(span_start_rel))
                                                        .collect();
                                                    div()
                                                        .text_color(self.color_for_syntax(span.category))
                                                        .child(text)
                                                }))
                                            })
                                            // Cursor Caret Rendering
                                            .child(if is_active {
                                                let cursor_x = px(cursor_pos.column as f32 * 8.4);
                                                div()
                                                    .absolute()
                                                    .top_0()
                                                    .left(cursor_x)
                                                    .w(px(2.0))
                                                    .h(px(18.0))
                                                    .bg(rgb(0x60a5fa)) // Electric blue blinking cursor
                                            } else {
                                                div()
                                            }),
                                    )
                            })),
                    ),
            )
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
                            .child("0 errors, 0 warnings"),
                    )
                    // Right status
                    .child(
                        div()
                            .flex()
                            .gap_4()
                            .child(format!("Ln {}, Col {}", cursor_pos.line + 1, cursor_pos.column + 1))
                            .child(format!("{} lines", total_lines))
                            .child("Spaces: 4")
                            .child("UTF-8")
                            .child(
                                div()
                                    .text_color(rgb(0x38bdf8))
                                    .child("Rust"),
                            ),
                    ),
            )
    }
}
