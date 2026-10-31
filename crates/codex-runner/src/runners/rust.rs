//! Rust language runner supporting standalone compilation with `rustc` and execution.

use super::LanguageRunner;
use crate::models::{ExecutionEvent, ExecutionRequest, ExecutionState, OutputKind, RunnerError};
use crate::process::run_and_stream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Runner responsible for standalone Rust execution via `rustc`.
#[derive(Debug, Default)]
pub struct RustRunner;

impl RustRunner {
    pub fn new() -> Self {
        Self
    }

    /// Finds an ancestor Cargo.toml manifest if the source file is part of a Cargo project.
    pub fn find_cargo_manifest(start_path: &Path) -> Option<PathBuf> {
        let mut current = if start_path.is_file() {
            start_path.parent()
        } else {
            Some(start_path)
        };

        while let Some(dir) = current {
            let manifest = dir.join("Cargo.toml");
            if manifest.is_file() {
                return Some(manifest);
            }
            current = dir.parent();
        }
        None
    }
}

impl LanguageRunner for RustRunner {
    fn run(
        &self,
        request: &ExecutionRequest,
        cancel_flag: &Arc<AtomicBool>,
        event_tx: &flume::Sender<ExecutionEvent>,
    ) -> Result<Option<i32>, RunnerError> {
        if cancel_flag.load(Ordering::Relaxed) {
            return Err(RunnerError::Cancelled);
        }

        // 1. Create a unique, isolated temporary directory for compilation artifacts
        let temp_dir = tempfile::Builder::new()
            .prefix("nodus_rs_")
            .tempdir()
            .map_err(RunnerError::Io)?;

        let source_file_name = request
            .file_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("main.rs");

        let temp_src_path = temp_dir.path().join("main.rs");
        let temp_bin_path = temp_dir.path().join(if cfg!(windows) {
            "nodus_bin.exe"
        } else {
            "nodus_bin"
        });

        // 2. Snapshot current buffer contents (handles unsaved and dirty edits)
        std::fs::write(&temp_src_path, request.code.as_bytes()).map_err(RunnerError::Io)?;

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

        // Check if Cargo project was detected
        if let Some(src_path) = &request.file_path {
            if let Some(manifest) = Self::find_cargo_manifest(src_path) {
                let _ = event_tx.send(ExecutionEvent::Output {
                    id: request.id,
                    kind: OutputKind::Info,
                    text: format!(
                        "[Info: Source is inside Cargo project at {}]",
                        manifest.display()
                    ),
                });
            }
        }

        // 3. Notify compilation start
        let _ = event_tx.send(ExecutionEvent::StatusChanged {
            id: request.id,
            state: ExecutionState::Compiling,
            message: Some(format!("Compiling {}...", source_file_name)),
        });

        let _ = event_tx.send(ExecutionEvent::Output {
            id: request.id,
            kind: OutputKind::Info,
            text: format!("→ rustc {} -o nodus_bin", source_file_name),
        });

        // 4. Compile with rustc
        let src_str = temp_src_path.to_str().unwrap_or("main.rs");
        let bin_str = temp_bin_path.to_str().unwrap_or("nodus_bin");
        let compile_args = [src_str, "-o", bin_str];

        let compile_status = run_and_stream(
            request.id,
            "rustc",
            &compile_args,
            Some(temp_dir.path()),
            cancel_flag,
            event_tx,
        )?;

        if !compile_status.success() {
            let code = compile_status.code();
            let _ = event_tx.send(ExecutionEvent::Output {
                id: request.id,
                kind: OutputKind::Error,
                text: format!("✕ Compilation failed with exit code: {:?}", code),
            });
            return Err(RunnerError::CompilationFailed {
                exit_code: code,
                output: "Rust compilation failed.".to_string(),
            });
        }

        if cancel_flag.load(Ordering::Relaxed) {
            return Err(RunnerError::Cancelled);
        }

        // 5. Notify execution start
        let _ = event_tx.send(ExecutionEvent::StatusChanged {
            id: request.id,
            state: ExecutionState::Running,
            message: Some("Executing compiled binary...".to_string()),
        });

        let _ = event_tx.send(ExecutionEvent::Output {
            id: request.id,
            kind: OutputKind::Info,
            text: "→ Running executable...".to_string(),
        });

        // 6. Run the compiled binary
        let run_status = run_and_stream(
            request.id,
            bin_str,
            &[],
            Some(&work_dir),
            cancel_flag,
            event_tx,
        )?;

        Ok(run_status.code())
    }
}
