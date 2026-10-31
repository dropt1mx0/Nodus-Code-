//! Language-specific runners for compilation and execution.

pub mod python;
pub mod rust;

pub use python::PythonRunner;
pub use rust::RustRunner;

use crate::models::{ExecutionEvent, ExecutionRequest, RunnerError};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

/// Trait implemented by language execution drivers.
pub trait LanguageRunner: Send + Sync {
    /// Executes the source code snapshot and streams events.
    fn run(
        &self,
        request: &ExecutionRequest,
        cancel_flag: &Arc<AtomicBool>,
        event_tx: &flume::Sender<ExecutionEvent>,
    ) -> Result<Option<i32>, RunnerError>;
}
