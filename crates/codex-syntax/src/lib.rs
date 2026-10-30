//! Codex Syntax — Token highlighting spans, lexical analysis, and bracket matching.

use codex_buffer::TextBuffer;
use serde::{Deserialize, Serialize};
use std::ops::Range;

/// Syntax style category for token highlighting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SyntaxCategory {
    Keyword,
    Function,
    Type,
    String,
    Number,
    Comment,
    Operator,
    Punctuation,
    Variable,
    Constant,
    Tag,
    Attribute,
    Plain,
}

/// A highlighted range within a line or buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighlightSpan {
    /// Character range in the buffer.
    pub range: Range<usize>,
    /// Syntax highlighting category.
    pub category: SyntaxCategory,
}

/// Finds the matching bracket for a given position.
pub fn find_matching_bracket(buffer: &TextBuffer, char_idx: usize) -> Option<usize> {
    let target = buffer.char_at(char_idx)?;
    let (match_char, forward) = match target {
        '(' => (')', true),
        ')' => ('(', false),
        '{' => ('}', true),
        '}' => ('{', false),
        '[' => (']', true),
        ']' => ('[', false),
        _ => return None,
    };

    let mut depth = 0;
    if forward {
        for idx in char_idx..buffer.len_chars() {
            if let Some(c) = buffer.char_at(idx) {
                if c == target {
                    depth += 1;
                } else if c == match_char {
                    depth -= 1;
                    if depth == 0 {
                        return Some(idx);
                    }
                }
            }
        }
    } else {
        for idx in (0..=char_idx).rev() {
            if let Some(c) = buffer.char_at(idx) {
                if c == target {
                    depth += 1;
                } else if c == match_char {
                    depth -= 1;
                    if depth == 0 {
                        return Some(idx);
                    }
                }
            }
        }
    }
    None
}

/// Fast lexical syntax highlighter for source code.
pub fn highlight_line_rust(line_text: &str, line_start_char: usize) -> Vec<HighlightSpan> {
    let mut spans = Vec::new();
    let keywords = [
        "fn", "let", "mut", "pub", "struct", "enum", "impl", "trait", "use",
        "mod", "match", "if", "else", "for", "while", "loop", "return", "const",
        "static", "async", "await", "where", "type", "as", "ref", "self", "Self",
    ];

    let chars: Vec<char> = line_text.chars().collect();
    let len = chars.len();
    let mut i = 0;

    while i < len {
        // Line comment
        if i + 1 < len && chars[i] == '/' && chars[i + 1] == '/' {
            spans.push(HighlightSpan {
                range: (line_start_char + i)..(line_start_char + len),
                category: SyntaxCategory::Comment,
            });
            break;
        }

        // String literal
        if chars[i] == '"' {
            let start = i;
            i += 1;
            while i < len && chars[i] != '"' {
                if chars[i] == '\\' && i + 1 < len {
                    i += 2;
                } else {
                    i += 1;
                }
            }
            if i < len && chars[i] == '"' {
                i += 1;
            }
            spans.push(HighlightSpan {
                range: (line_start_char + start)..(line_start_char + i),
                category: SyntaxCategory::String,
            });
            continue;
        }

        // Identifiers and numbers
        if chars[i].is_alphabetic() || chars[i] == '_' {
            let start = i;
            while i < len && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let category = if keywords.contains(&word.as_str()) {
                SyntaxCategory::Keyword
            } else if i < len && chars[i] == '(' {
                SyntaxCategory::Function
            } else if word.chars().next().map_or(false, |c| c.is_uppercase()) {
                SyntaxCategory::Type
            } else {
                SyntaxCategory::Variable
            };
            spans.push(HighlightSpan {
                range: (line_start_char + start)..(line_start_char + i),
                category,
            });
            continue;
        }

        // Numbers
        if chars[i].is_ascii_digit() {
            let start = i;
            while i < len && (chars[i].is_ascii_alphanumeric() || chars[i] == '.') {
                i += 1;
            }
            spans.push(HighlightSpan {
                range: (line_start_char + start)..(line_start_char + i),
                category: SyntaxCategory::Number,
            });
            continue;
        }

        // Operators & punctuation
        if "=+-*/%&|^!<>?:;.,".contains(chars[i]) {
            spans.push(HighlightSpan {
                range: (line_start_char + i)..(line_start_char + i + 1),
                category: SyntaxCategory::Operator,
            });
            i += 1;
            continue;
        }

        i += 1;
    }

    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_matching_brackets() {
        let buf = TextBuffer::from_str("fn foo() { (1 + 2); }");
        // '(' at index 6 matches ')' at index 7
        assert_eq!(find_matching_bracket(&buf, 6), Some(7));
        assert_eq!(find_matching_bracket(&buf, 7), Some(6));

        // '{' at index 9 matches '}' at index 20
        assert_eq!(find_matching_bracket(&buf, 9), Some(20));
        assert_eq!(find_matching_bracket(&buf, 20), Some(9));
    }

    #[test]
    fn test_rust_highlighting() {
        let line = "pub fn main() { // a comment\n";
        let spans = highlight_line_rust(line, 0);
        assert!(!spans.is_empty());
        assert_eq!(spans[0].category, SyntaxCategory::Keyword); // pub
        assert_eq!(spans[1].category, SyntaxCategory::Keyword); // fn
        assert_eq!(spans[2].category, SyntaxCategory::Function); // main
    }
}
