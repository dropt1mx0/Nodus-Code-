//! Execution manager coordinating execution requests, workers, and cancellation.

use crate::models::{
    ExecutionEvent, ExecutionId, ExecutionRequest, ExecutionState, Language, OutputKind,
    RunnerError,
};
use crate::runners::{LanguageRunner, PythonRunner, RustRunner};
use parking_lot::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

/// Active execution state handle.
#[derive(Debug)]
struct ActiveState {
    id: ExecutionId,
    cancel_flag: Arc<AtomicBool>,
}

/// Central manager overseeing process lifecycles and event dispatch.
#[derive(Debug, Clone)]
pub struct ExecutionManager {
    active: Arc<Mutex<Option<ActiveState>>>,
    event_tx: flume::Sender<ExecutionEvent>,
    event_rx: flume::Receiver<ExecutionEvent>,
}

impl Default for ExecutionManager {
    fn default() -> Self {
        Self::new()
    }
}

impl ExecutionManager {
    /// Creates a new `ExecutionManager`.
    pub fn new() -> Self {
        let (event_tx, event_rx) = flume::unbounded();
        Self {
            active: Arc::new(Mutex::new(None)),
            event_tx,
            event_rx,
        }
    }

    /// Returns a clone of the event receiver channel for UI integration.
    pub fn receiver(&self) -> flume::Receiver<ExecutionEvent> {
        self.event_rx.clone()
    }

    /// Drains currently pending execution events non-blockingly.
    pub fn poll_events(&self) -> Vec<ExecutionEvent> {
        let mut events = Vec::new();
        while let Ok(event) = self.event_rx.try_recv() {
            events.push(event);
        }
        events
    }

    /// Checks if a process is currently running.
    pub fn is_running(&self) -> bool {
        self.active.lock().is_some()
    }

    /// Currently active execution ID, if any.
    pub fn active_id(&self) -> Option<ExecutionId> {
        self.active.lock().as_ref().map(|s| s.id)
    }

    /// Stops any currently active execution. Returns `true` if a process was signalled.
    pub fn stop(&self) -> bool {
        let guard = self.active.lock();
        if let Some(state) = guard.as_ref() {
            state.cancel_flag.store(true, Ordering::SeqCst);
            let _ = self.event_tx.send(ExecutionEvent::StatusChanged {
                id: state.id,
                state: ExecutionState::Stopping,
                message: Some("Stopping active process...".to_string()),
            });
            true
        } else {
            false
        }
    }

    /// Starts execution of the provided `request`.
    ///
    /// If an execution is already running, it is stopped before the new run commences.
    pub fn start_execution(&self, request: ExecutionRequest) -> ExecutionId {
        // Cancel existing execution if one is in-flight
        self.stop();

        let id = request.id;
        let cancel_flag = Arc::new(AtomicBool::new(false));

        {
            let mut guard = self.active.lock();
            *guard = Some(ActiveState {
                id,
                cancel_flag: Arc::clone(&cancel_flag),
            });
        }

        let target_name = request
            .file_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("unsaved.{}", request.language.file_extension()));

        // Emit Started event
        let _ = self.event_tx.send(ExecutionEvent::Started {
            id,
            language: request.language,
            target: target_name,
        });

        let active_ref = Arc::clone(&self.active);
        let event_tx = self.event_tx.clone();
        let cancel_thread = Arc::clone(&cancel_flag);

        // Spawn background worker thread for compilation and execution
        std::thread::spawn(move || {
            let start_time = Instant::now();

            let runner_result: Result<Option<i32>, RunnerError> = match request.language {
                Language::Rust => {
                    let runner = RustRunner::new();
                    runner.run(&request, &cancel_thread, &event_tx)
                }
                Language::Python => {
                    let runner = PythonRunner::new();
                    runner.run(&request, &cancel_thread, &event_tx)
                }
            };

            let duration = start_time.elapsed().as_millis();
            let duration_secs = duration as f64 / 1000.0;

            match runner_result {
                Ok(Some(0)) => {
                    let _ = event_tx.send(ExecutionEvent::Output {
                        id,
                        kind: OutputKind::Success,
                        text: format!(
                            "✔ Process completed successfully (exit code 0 in {:.2}s)",
                            duration_secs
                        ),
                    });
                    let _ = event_tx.send(ExecutionEvent::StatusChanged {
                        id,
                        state: ExecutionState::Finished,
                        message: Some("Completed successfully".to_string()),
                    });
                    let _ = event_tx.send(ExecutionEvent::Finished {
                        id,
                        exit_code: Some(0),
                        duration_ms: duration,
                        error: None,
                    });
                }
                Ok(code) => {
                    let _ = event_tx.send(ExecutionEvent::Output {
                        id,
                        kind: OutputKind::Error,
                        text: format!(
                            "✕ Process exited with code {:?} in {:.2}s",
                            code, duration_secs
                        ),
                    });
                    let _ = event_tx.send(ExecutionEvent::StatusChanged {
                        id,
                        state: ExecutionState::Failed,
                        message: Some(format!("Exited with code {:?}", code)),
                    });
                    let _ = event_tx.send(ExecutionEvent::Finished {
                        id,
                        exit_code: code,
                        duration_ms: duration,
                        error: Some(format!("Process exited with non-zero code {:?}", code)),
                    });
                }
                Err(RunnerError::Cancelled) => {
                    let _ = event_tx.send(ExecutionEvent::Output {
                        id,
                        kind: OutputKind::Info,
                        text: format!("⏹ Process stopped by user after {:.2}s", duration_secs),
                    });
                    let _ = event_tx.send(ExecutionEvent::StatusChanged {
                        id,
                        state: ExecutionState::Finished,
                        message: Some("Stopped by user".to_string()),
                    });
                    let _ = event_tx.send(ExecutionEvent::Finished {
                        id,
                        exit_code: None,
                        duration_ms: duration,
                        error: Some("Execution cancelled".to_string()),
                    });
                }
                Err(err) => {
                    let _ = event_tx.send(ExecutionEvent::Output {
                        id,
                        kind: OutputKind::Error,
                        text: format!("✕ Execution failed: {}", err),
                    });
                    let _ = event_tx.send(ExecutionEvent::StatusChanged {
                        id,
                        state: ExecutionState::Failed,
                        message: Some(err.to_string()),
                    });
                    let _ = event_tx.send(ExecutionEvent::Finished {
                        id,
                        exit_code: None,
                        duration_ms: duration,
                        error: Some(err.to_string()),
                    });
                }
            }

            // Clear active execution if it still matches this ID
            let mut guard = active_ref.lock();
            if let Some(state) = guard.as_ref() {
                if state.id == id {
                    *guard = None;
                }
            }
        });

        id
    }
}
