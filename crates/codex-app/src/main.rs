//! Nodus Code — Native high-performance code editor and development environment.

use codex_buffer::TextBuffer;
use codex_config::EditorConfig;
use codex_editor::EditorState;
use codex_ui::EditorView;
use gpui::{
    prelude::*, px, size, App, Application, Bounds, Focusable, WindowBounds, WindowOptions,
};

const INITIAL_CODE: &str = r#"//! Welcome to Nodus Code
//! A high-performance native code editor built from first principles in Rust.

use std::sync::Arc;

pub struct NodusEngine {
    pub name: &'static str,
    pub version: &'static str,
}

impl NodusEngine {
    pub fn new() -> Self {
        Self {
            name: "Nodus Code Native Editor",
            version: "0.1.0",
        }
    }

    pub fn start(&self) {
        println!("Starting {} v{}", self.name, self.version);
    }
}

fn main() {
    let engine = NodusEngine::new();
    engine.start();
}
"#;

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1200.0), px(800.0)), cx);
        let window_options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            ..Default::default()
        };

        cx.open_window(window_options, |window, cx| {
            let config = EditorConfig::default();
            let buffer = TextBuffer::from_str(INITIAL_CODE);
            let editor_state = EditorState::new(buffer, config);
            let view = cx.new(|cx| EditorView::new(editor_state, cx));
            window.focus(&view.focus_handle(cx));
            view
        })
        .expect("Failed to open Nodus Code main window");

        cx.activate(true);
    });
}
