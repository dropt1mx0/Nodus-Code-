//! Codex Config — Editor settings, keymaps, and design system theme definitions.

use serde::{Deserialize, Serialize};

/// Global configuration for the CodeX editor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditorConfig {
    pub tab_size: usize,
    pub insert_spaces: bool,
    pub font_family: String,
    pub font_size: f32,
    pub line_height: f32,
    pub show_line_numbers: bool,
    pub highlight_current_line: bool,
    pub cursor_blink: bool,
    pub theme: ThemeConfig,
}

impl Default for EditorConfig {
    fn default() -> Self {
        Self {
            tab_size: 4,
            insert_spaces: true,
            font_family: "monospace".to_string(),
            font_size: 14.0,
            line_height: 1.5,
            show_line_numbers: true,
            highlight_current_line: true,
            cursor_blink: true,
            theme: ThemeConfig::default(),
        }
    }
}

/// 32-bit RGBA color representation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColorRgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl ColorRgba {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn to_u32(&self) -> u32 {
        ((self.r as u32) << 24) | ((self.g as u32) << 16) | ((self.b as u32) << 8) | (self.a as u32)
    }
}

/// Theme color definitions for CodeX.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    pub background: ColorRgba,
    pub panel_background: ColorRgba,
    pub active_line_background: ColorRgba,
    pub selection_background: ColorRgba,
    pub border: ColorRgba,
    pub text: ColorRgba,
    pub muted_text: ColorRgba,
    pub cursor: ColorRgba,
    pub accent: ColorRgba,
    // Syntax colors
    pub syntax_keyword: ColorRgba,
    pub syntax_function: ColorRgba,
    pub syntax_type: ColorRgba,
    pub syntax_string: ColorRgba,
    pub syntax_number: ColorRgba,
    pub syntax_comment: ColorRgba,
    pub syntax_operator: ColorRgba,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        // Premium dark graphite + electric blue accents
        Self {
            background: ColorRgba::rgb(0x18, 0x18, 0x1b),             // #18181b Dark graphite
            panel_background: ColorRgba::rgb(0x11, 0x18, 0x27),       // #111827 Deep navy surface
            active_line_background: ColorRgba::rgba(0x27, 0x27, 0x2a, 0x66), // Subtle active line
            selection_background: ColorRgba::rgba(0x3b, 0x82, 0xf6, 0x55),   // Electric blue selection
            border: ColorRgba::rgb(0x27, 0x27, 0x2a),                 // #27272a Slate border
            text: ColorRgba::rgb(0xf4, 0xf4, 0xf5),                   // #f4f4f5 High contrast text
            muted_text: ColorRgba::rgb(0x71, 0x71, 0x7a),             // #71717a Muted line numbers
            cursor: ColorRgba::rgb(0x60, 0xa5, 0xfa),                 // #60a5fa Electric blue cursor
            accent: ColorRgba::rgb(0x3b, 0x82, 0xf6),                 // #3b82f6 Primary accent
            // Syntax
            syntax_keyword: ColorRgba::rgb(0xf4, 0x3f, 0x5e),         // Rose
            syntax_function: ColorRgba::rgb(0x38, 0xbd, 0xf8),        // Sky blue
            syntax_type: ColorRgba::rgb(0xa7, 0x8b, 0xfa),            // Lavender
            syntax_string: ColorRgba::rgb(0x34, 0xd3, 0x99),          // Emerald
            syntax_number: ColorRgba::rgb(0xfb, 0xbf, 0x24),          // Amber
            syntax_comment: ColorRgba::rgb(0x71, 0x71, 0x7a),         // Muted slate
            syntax_operator: ColorRgba::rgb(0xe4, 0xe4, 0xe7),        // Light
        }
    }
}
