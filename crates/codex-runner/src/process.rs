//! Process spawning, output streaming, bounded buffers, and process termination hygiene.

use crate::models::{ExecutionEvent, ExecutionId, OutputKind, RunnerError};
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

/// Maximum number of output lines streamed per process to prevent memory exhaustion.
pub const MAX_OUTPUT_LINES: usize = 10_000;

/// RAII Guard ensuring child processes are killed and reaped upon drop to prevent orphans.
#[derive(Debug)]
pub struct ChildGuard {
    child: Option<Child>,
}

impl ChildGuard {
    pub fn new(child: Child) -> Self {
        Self { child: Some(child) }
    }

    /// Access to the underlying mutable `Child` reference.
    pub fn as_mut(&mut self) -> Option<&mut Child> {
        self.child.as_mut()
    }

    /// Explicitly terminate the child process.
    pub fn kill(&mut self) -> std::io::Result<()> {
        if let Some(child) = self.child.as_mut() {
            let res = child.kill();
            let _ = child.wait();
            res
        } else {
            Ok(())
        }
    }

    /// Wait for child completion and consume the guard without killing on drop.
    pub fn wait(mut self) -> std::io::Result<std::process::ExitStatus> {
        if let Some(mut child) = self.child.take() {
            child.wait()
        } else {
            Err(std::io::Error::other("Child process already terminated"))
        }
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            // Attempt graceful termination, then reap
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// Spawns a process and streams its stdout/stderr incrementally via `event_tx`.
///
/// Bounded line counting prevents runaway output from locking memory or UI.
pub fn run_and_stream(
    id: ExecutionId,
    cmd_name: &str,
    args: &[&str],
    cwd: Option<&Path>,
    cancel_flag: &Arc<AtomicBool>,
    event_tx: &flume::Sender<ExecutionEvent>,
) -> Result<std::process::ExitStatus, RunnerError> {
    let mut command = Command::new(cmd_name);
    command.args(args);
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());

    if let Some(dir) = cwd {
        command.current_dir(dir);
    }

    let start_time = Instant::now();
    let child = command.spawn().map_err(|err| {
        if err.kind() == std::io::ErrorKind::NotFound {
            RunnerError::ExecutableNotFound {
                name: cmd_name.to_string(),
                help: format!("Executable '{}' could not be found in PATH.", cmd_name),
            }
        } else {
            RunnerError::Io(err)
        }
    })?;

    let mut guard = ChildGuard::new(child);
    let child_ref = guard.as_mut().expect("Child must exist after creation");

    let stdout = child_ref
        .stdout
        .take()
        .ok_or_else(|| RunnerError::Internal("Failed to capture stdout pipe".to_string()))?;
    let stderr = child_ref
        .stderr
        .take()
        .ok_or_else(|| RunnerError::Internal("Failed to capture stderr pipe".to_string()))?;

    // Line counting and limit enforcement
    let lines_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));

    // Spawn stdout reader thread
    let tx_stdout = event_tx.clone();
    let lines_stdout = Arc::clone(&lines_count);
    let stdout_handle = std::thread::spawn(move || {
        let reader = BufReader::new(stdout);
        for line in reader.lines() {
            match line {
                Ok(text) => {
                    let current = lines_stdout.fetch_add(1, Ordering::Relaxed);
                    if current < MAX_OUTPUT_LINES {
                        let _ = tx_stdout.send(ExecutionEvent::Output {
                            id,
                            kind: OutputKind::Stdout,
                            text,
                        });
                    } else if current == MAX_OUTPUT_LINES {
                        let _ = tx_stdout.send(ExecutionEvent::Output {
                            id,
                            kind: OutputKind::Info,
                            text: "[Output truncated: maximum line limit of 10,000 reached]"
                                .to_string(),
                        });
                        break;
                    } else {
                        break;
                    }
                }
                Err(err) => {
                    let _ = tx_stdout.send(ExecutionEvent::Output {
                        id,
                        kind: OutputKind::Stderr,
                        text: format!("[stdout decode error: {}]", err),
                    });
                    break;
                }
            }
        }
    });

    // Spawn stderr reader thread
    let tx_stderr = event_tx.clone();
    let lines_stderr = Arc::clone(&lines_count);
    let stderr_handle = std::thread::spawn(move || {
        let reader = BufReader::new(stderr);
        for line in reader.lines() {
            match line {
                Ok(text) => {
                    let current = lines_stderr.fetch_add(1, Ordering::Relaxed);
                    if current < MAX_OUTPUT_LINES {
                        let _ = tx_stderr.send(ExecutionEvent::Output {
                            id,
                            kind: OutputKind::Stderr,
                            text,
                        });
                    } else if current == MAX_OUTPUT_LINES {
                        let _ = tx_stderr.send(ExecutionEvent::Output {
                            id,
                            kind: OutputKind::Info,
                            text: "[Output truncated: maximum line limit of 10,000 reached]"
                                .to_string(),
                        });
                        break;
                    } else {
                        break;
                    }
                }
                Err(err) => {
                    let _ = tx_stderr.send(ExecutionEvent::Output {
                        id,
                        kind: OutputKind::Stderr,
                        text: format!("[stderr decode error: {}]", err),
                    });
                    break;
                }
            }
        }
    });

    // Polling loop checking for termination or user cancellation
    loop {
        if cancel_flag.load(Ordering::Relaxed) {
            let _ = guard.kill();
            let _ = stdout_handle.join();
            let _ = stderr_handle.join();
            return Err(RunnerError::Cancelled);
        }

        if let Some(child_mut) = guard.as_mut() {
            match child_mut.try_wait() {
                Ok(Some(status)) => {
                    let _ = stdout_handle.join();
                    let _ = stderr_handle.join();
                    let _ = start_time.elapsed();
                    return Ok(status);
                }
                Ok(None) => {
                    // Sleep brief slice to avoid CPU spinning
                    std::thread::sleep(std::time::Duration::from_millis(15));
                }
                Err(e) => {
                    let _ = stdout_handle.join();
                    let _ = stderr_handle.join();
                    return Err(RunnerError::Io(e));
                }
            }
        } else {
            return Err(RunnerError::Internal(
                "Process guard child missing".to_string(),
            ));
        }
    }
}
