//! Codex Core — Fundamental types, identifiers, coordinates, and error primitives.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

/// Monotonically increasing generator for unique domain IDs.
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// Unique identifier for an open text buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct BufferId(pub u64);

impl BufferId {
    /// Generates a new globally unique `BufferId`.
    pub fn next() -> Self {
        Self(NEXT_ID.fetch_add(1, Ordering::Relaxed))
    }
}

impl fmt::Display for BufferId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "buf_{}", self.0)
    }
}

/// Unique identifier for an editor instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EditorId(pub u64);

impl EditorId {
    /// Generates a new globally unique `EditorId`.
    pub fn next() -> Self {
        Self(NEXT_ID.fetch_add(1, Ordering::Relaxed))
    }
}

impl fmt::Display for EditorId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ed_{}", self.0)
    }
}

/// 0-indexed line and column position in a text buffer.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default,
)]
pub struct Position {
    /// 0-indexed line number.
    pub line: usize,
    /// 0-indexed character offset within the line.
    pub column: usize,
}

impl Position {
    /// Creates a new `Position`.
    pub const fn new(line: usize, column: usize) -> Self {
        Self { line, column }
    }

    /// Origin position (line 0, column 0).
    pub const fn zero() -> Self {
        Self { line: 0, column: 0 }
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.line + 1, self.column + 1)
    }
}

/// Core error types for the CodeX editor system.
#[derive(Debug, thiserror::Error)]
pub enum CodexError {
    #[error("I/O error at {path}: {source}")]
    Io {
        path: std::path::PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Buffer error: {0}")]
    Buffer(String),
    #[error("Position {0:?} is out of bounds for buffer of size {1}")]
    OutOfBounds(Position, usize),
    #[error("Internal error: {0}")]
    Internal(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_id_uniqueness() {
        let id1 = BufferId::next();
        let id2 = BufferId::next();
        assert_ne!(id1, id2);
        assert!(id2.0 > id1.0);
    }

    #[test]
    fn test_position_ordering() {
        let p1 = Position::new(0, 5);
        let p2 = Position::new(1, 0);
        let p3 = Position::new(1, 2);
        assert!(p1 < p2);
        assert!(p2 < p3);
    }
}
