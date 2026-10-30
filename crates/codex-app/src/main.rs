//! Codex — Native high-performance code editor and development environment.

use codex_buffer::TextBuffer;
use codex_config::EditorConfig;
use codex_editor::EditorState;
use codex_ui::EditorView;
use gpui::{
    prelude::*, App, Application, Bounds, Focusable, WindowBounds, WindowOptions, px, size,
};

const INITIAL_CODE: &str = r#"//! Welcome to Project CodeX
//! A high-performance native code editor built from first principles in Rust.

use std::sync::Arc;

pub struct CodeXEngine {
    pub name: &'static str,
    pub version: &'static str,
}

impl CodeXEngine {
    pub fn new() -> Self {
        Self {
            name: "CodeX Native Editor",
            version: "0.1.0",
        }
    }

    pub fn start(&self) {
        println!("Starting {} v{}", self.name, self.version);
    }
}

fn main() {
    let engine = CodeXEngine::new();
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
        .expect("Failed to open CodeX main window");

        cx.activate(true);
    });
}
