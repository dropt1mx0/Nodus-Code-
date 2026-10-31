//! Data models, identifiers, events, and states for code execution.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_EXECUTION_ID: AtomicU64 = AtomicU64::new(1);

/// Unique identifier for a single code execution run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ExecutionId(pub u64);

impl ExecutionId {
    /// Generates a new unique `ExecutionId`.
    pub fn next() -> Self {
        Self(NEXT_EXECUTION_ID.fetch_add(1, Ordering::Relaxed))
    }
}

impl fmt::Display for ExecutionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "exec_{}", self.0)
    }
}

/// Supported programming languages for integrated execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Language {
    Rust,
    Python,
}

impl Language {
    /// Detects the language from a file path extension.
    pub fn from_file_path(path: &Path) -> Option<Self> {
        path.extension()
            .and_then(|ext| ext.to_str())
            .and_then(Self::from_extension)
    }

    /// Detects the language from a file extension.
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_ascii_lowercase().as_str() {
            "rs" => Some(Language::Rust),
            "py" | "pyw" => Some(Language::Python),
            _ => None,
        }
    }

    /// Human-readable display name.
    pub fn display_name(&self) -> &'static str {
        match self {
            Language::Rust => "Rust",
            Language::Python => "Python 3",
        }
    }

    /// Default file extension for standalone snapshots.
    pub fn file_extension(&self) -> &'static str {
        match self {
            Language::Rust => "rs",
            Language::Python => "py",
        }
    }
}

/// The lifecycle state of a code execution task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ExecutionState {
    #[default]
    Idle,
    Preparing,
    Compiling,
    Running,
    Stopping,
    Finished,
    Failed,
}

impl ExecutionState {
    pub fn is_active(&self) -> bool {
        matches!(
            self,
            ExecutionState::Preparing
                | ExecutionState::Compiling
                | ExecutionState::Running
                | ExecutionState::Stopping
        )
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            ExecutionState::Idle => "IDLE",
            ExecutionState::Preparing => "PREPARING",
            ExecutionState::Compiling => "COMPILING",
            ExecutionState::Running => "RUNNING",
            ExecutionState::Stopping => "STOPPING",
            ExecutionState::Finished => "FINISHED",
            ExecutionState::Failed => "FAILED",
        }
    }
}

/// Categorization of output stream messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OutputKind {
    Stdout,
    Stderr,
    Info,
    Success,
    Error,
}

/// A single rendered line of execution output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutputLine {
    pub kind: OutputKind,
    pub text: String,
}

impl OutputLine {
    pub fn new(kind: OutputKind, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
        }
    }

    pub fn stdout(text: impl Into<String>) -> Self {
        Self::new(OutputKind::Stdout, text)
    }

    pub fn stderr(text: impl Into<String>) -> Self {
        Self::new(OutputKind::Stderr, text)
    }

    pub fn info(text: impl Into<String>) -> Self {
        Self::new(OutputKind::Info, text)
    }

    pub fn success(text: impl Into<String>) -> Self {
        Self::new(OutputKind::Success, text)
    }

    pub fn error(text: impl Into<String>) -> Self {
        Self::new(OutputKind::Error, text)
    }
}

/// Events emitted during process preparation, compilation, and execution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExecutionEvent {
    Started {
        id: ExecutionId,
        language: Language,
        target: String,
    },
    StatusChanged {
        id: ExecutionId,
        state: ExecutionState,
        message: Option<String>,
    },
    Output {
        id: ExecutionId,
        kind: OutputKind,
        text: String,
    },
    Finished {
        id: ExecutionId,
        exit_code: Option<i32>,
        duration_ms: u128,
        error: Option<String>,
    },
}

impl ExecutionEvent {
    pub fn execution_id(&self) -> ExecutionId {
        match self {
            ExecutionEvent::Started { id, .. } => *id,
            ExecutionEvent::StatusChanged { id, .. } => *id,
            ExecutionEvent::Output { id, .. } => *id,
            ExecutionEvent::Finished { id, .. } => *id,
        }
    }
}

/// Parameters for initiating an execution request.
#[derive(Debug, Clone)]
pub struct ExecutionRequest {
    pub id: ExecutionId,
    pub language: Language,
    pub code: String,
    pub file_path: Option<PathBuf>,
    pub working_dir: Option<PathBuf>,
}

impl ExecutionRequest {
    pub fn new(
        language: Language,
        code: impl Into<String>,
        file_path: Option<PathBuf>,
        working_dir: Option<PathBuf>,
    ) -> Self {
        Self {
            id: ExecutionId::next(),
            language,
            code: code.into(),
            file_path,
            working_dir,
        }
    }
}

/// Errors originating from the execution engine.
#[derive(Debug, thiserror::Error)]
pub enum RunnerError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Executable '{name}' not found: {help}")]
    ExecutableNotFound { name: String, help: String },

    #[error("Compilation failed with exit code {exit_code:?}:\n{output}")]
    CompilationFailed {
        exit_code: Option<i32>,
        output: String,
    },

    #[error("Execution cancelled by user")]
    Cancelled,

    #[error("Language not supported: {0}")]
    UnsupportedLanguage(String),

    #[error("Internal execution error: {0}")]
    Internal(String),
}
