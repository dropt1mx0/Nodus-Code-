//! Python 3 language runner supporting standalone script execution.

use super::LanguageRunner;
use crate::models::{ExecutionEvent, ExecutionRequest, ExecutionState, OutputKind, RunnerError};
use crate::process::run_and_stream;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Runner responsible for Python 3 script execution.
#[derive(Debug, Default)]
pub struct PythonRunner;

impl PythonRunner {
    pub fn new() -> Self {
        Self
    }

    /// Resolves the best available Python executable (`python3` or `python`).
    pub fn resolve_python_command() -> Result<&'static str, RunnerError> {
        // Try python3 first
        if Command::new("python3").arg("--version").output().is_ok() {
            return Ok("python3");
        }
        // Try python fallback
        if let Ok(output) = Command::new("python").arg("--version").output() {
            let ver = String::from_utf8_lossy(&output.stdout);
            let ver_err = String::from_utf8_lossy(&output.stderr);
            if ver.contains("Python 3") || ver_err.contains("Python 3") {
                return Ok("python");
            }
        }

        Err(RunnerError::ExecutableNotFound {
            name: "python3".to_string(),
            help: "Python 3 is required. Please ensure 'python3' or 'python' (version 3) is installed and available in your PATH.".to_string(),
        })
    }
}

impl LanguageRunner for PythonRunner {
    fn run(
        &self,
        request: &ExecutionRequest,
        cancel_flag: &Arc<AtomicBool>,
        event_tx: &flume::Sender<ExecutionEvent>,
    ) -> Result<Option<i32>, RunnerError> {
        if cancel_flag.load(Ordering::Relaxed) {
            return Err(RunnerError::Cancelled);
        }

        let py_cmd = Self::resolve_python_command()?;

        // 1. Create a unique, isolated temporary directory
        let temp_dir = tempfile::Builder::new()
            .prefix("nodus_py_")
            .tempdir()
            .map_err(RunnerError::Io)?;

        let script_file_name = request
            .file_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("script.py");

        let temp_script_path = temp_dir.path().join("script.py");

        // 2. Snapshot current buffer contents (UTF-8 preserved)
        std::fs::write(&temp_script_path, request.code.as_bytes()).map_err(RunnerError::Io)?;

        // Working directory for execution
        let work_dir = request
            .working_dir
            .as_ref()
            .cloned()
            .or_else(|| {
                request
                    .file_path
                    .as_ref()
                    .and_then(|p| p.parent().map(Path::to_path_buf))
            })
            .unwrap_or_else(|| temp_dir.path().to_path_buf());

        // 3. Notify execution start
        let _ = event_tx.send(ExecutionEvent::StatusChanged {
            id: request.id,
            state: ExecutionState::Running,
            message: Some(format!("Executing {} with {}...", script_file_name, py_cmd)),
        });

        let _ = event_tx.send(ExecutionEvent::Output {
            id: request.id,
            kind: OutputKind::Info,
            text: format!("→ {} {}", py_cmd, script_file_name),
        });

        // 4. Run python script with unbuffered output (-u)
        let script_str = temp_script_path.to_str().unwrap_or("script.py");
        let run_status = run_and_stream(
            request.id,
            py_cmd,
            &["-u", script_str],
            Some(&work_dir),
            cancel_flag,
            event_tx,
        )?;

        Ok(run_status.code())
    }
}
