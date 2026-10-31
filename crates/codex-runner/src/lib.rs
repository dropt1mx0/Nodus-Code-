//! Nodus Code — Integrated code execution subsystem (Code Runner).
//!
//! Provides decoupled, asynchronous compilation, process execution, and output streaming
//! for standalone scripts and project source files.

pub mod manager;
pub mod models;
pub mod process;
pub mod runners;

pub use manager::ExecutionManager;
pub use models::{
    ExecutionEvent, ExecutionId, ExecutionRequest, ExecutionState, Language, OutputKind,
    OutputLine, RunnerError,
};
pub use process::ChildGuard;
pub use runners::{LanguageRunner, PythonRunner, RustRunner};

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;
    use std::time::Duration;

    fn has_rustc() -> bool {
        std::process::Command::new("rustc")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    fn has_python3() -> bool {
        std::process::Command::new("python3")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    #[test]
    fn test_language_detection() {
        assert_eq!(Language::from_extension("rs"), Some(Language::Rust));
        assert_eq!(Language::from_extension("py"), Some(Language::Python));
        assert_eq!(Language::from_extension("pyw"), Some(Language::Python));
        assert_eq!(Language::from_extension("js"), None);

        let p1 = std::path::Path::new("src/main.rs");
        assert_eq!(Language::from_file_path(p1), Some(Language::Rust));

        let p2 = std::path::Path::new("scripts/test.py");
        assert_eq!(Language::from_file_path(p2), Some(Language::Python));
    }

    #[test]
    fn test_execution_id_monotonic() {
        let id1 = ExecutionId::next();
        let id2 = ExecutionId::next();
        assert_ne!(id1, id2);
        assert!(id2.0 > id1.0);
    }

    #[test]
    fn test_python_valid_execution() {
        if !has_python3() {
            println!("Skipping test_python_valid_execution: python3 not available");
            return;
        }

        let manager = ExecutionManager::new();
        let code = "print('Hello from Python Nodus!')\nprint('Unicode: Привет, мир! 🚀')";
        let req = ExecutionRequest::new(Language::Python, code, None, None);
        let id = manager.start_execution(req);

        let mut lines = Vec::new();
        let mut finished = false;
        let start = std::time::Instant::now();

        while start.elapsed() < Duration::from_secs(5) {
            for event in manager.poll_events() {
                if event.execution_id() == id {
                    match event {
                        ExecutionEvent::Output { text, .. } => lines.push(text),
                        ExecutionEvent::Finished { exit_code, .. } => {
                            assert_eq!(exit_code, Some(0));
                            finished = true;
                            break;
                        }
                        _ => {}
                    }
                }
            }
            if finished {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }

        assert!(finished, "Execution did not finish in time");
        assert!(lines.iter().any(|l| l.contains("Hello from Python Nodus!")));
        assert!(lines.iter().any(|l| l.contains("Привет, мир! 🚀")));
    }

    #[test]
    fn test_python_runtime_error() {
        if !has_python3() {
            println!("Skipping test_python_runtime_error: python3 not available");
            return;
        }

        let manager = ExecutionManager::new();
        let code = "print('starting')\nraise ValueError('something exploded')";
        let req = ExecutionRequest::new(Language::Python, code, None, None);
        let id = manager.start_execution(req);

        let mut lines = Vec::new();
        let mut finished = false;
        let mut exit_code_res = None;
        let start = std::time::Instant::now();

        while start.elapsed() < Duration::from_secs(5) {
            for event in manager.poll_events() {
                if event.execution_id() == id {
                    match event {
                        ExecutionEvent::Output { text, .. } => lines.push(text),
                        ExecutionEvent::Finished { exit_code, .. } => {
                            exit_code_res = exit_code;
                            finished = true;
                            break;
                        }
                        _ => {}
                    }
                }
            }
            if finished {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }

        assert!(finished);
        assert_ne!(exit_code_res, Some(0));
        assert!(lines
            .iter()
            .any(|l| l.contains("ValueError: something exploded")));
    }

    #[test]
    fn test_rust_valid_execution() {
        if !has_rustc() {
            println!("Skipping test_rust_valid_execution: rustc not available");
            return;
        }

        let manager = ExecutionManager::new();
        let code = r#"
fn main() {
    println!("Rust Execution OK! Unicode: こんにちは世界");
}
"#;
        let req = ExecutionRequest::new(Language::Rust, code, None, None);
        let id = manager.start_execution(req);

        let mut lines = Vec::new();
        let mut finished = false;
        let start = std::time::Instant::now();

        while start.elapsed() < Duration::from_secs(10) {
            for event in manager.poll_events() {
                if event.execution_id() == id {
                    match event {
                        ExecutionEvent::Output { text, .. } => lines.push(text),
                        ExecutionEvent::Finished { exit_code, .. } => {
                            assert_eq!(exit_code, Some(0));
                            finished = true;
                            break;
                        }
                        _ => {}
                    }
                }
            }
            if finished {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }

        assert!(finished, "Rust execution timed out");
        assert!(lines
            .iter()
            .any(|l| l.contains("Rust Execution OK! Unicode: こんにちは世界")));
    }

    #[test]
    fn test_rust_compilation_error() {
        if !has_rustc() {
            println!("Skipping test_rust_compilation_error: rustc not available");
            return;
        }

        let manager = ExecutionManager::new();
        let code = "fn main() { let x: i32 = \"type mismatch\"; }";
        let req = ExecutionRequest::new(Language::Rust, code, None, None);
        let id = manager.start_execution(req);

        let mut lines = Vec::new();
        let mut finished = false;
        let mut failed = false;
        let start = std::time::Instant::now();

        while start.elapsed() < Duration::from_secs(10) {
            for event in manager.poll_events() {
                if event.execution_id() == id {
                    match event {
                        ExecutionEvent::Output { text, .. } => lines.push(text),
                        ExecutionEvent::StatusChanged { state, .. } => {
                            if state == ExecutionState::Failed {
                                failed = true;
                            }
                        }
                        ExecutionEvent::Finished { .. } => {
                            finished = true;
                            break;
                        }
                        _ => {}
                    }
                }
            }
            if finished {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }

        assert!(finished);
        assert!(failed);
        assert!(lines
            .iter()
            .any(|l| l.contains("mismatched types") || l.contains("expected `i32`")));
    }

    #[test]
    fn test_process_cancellation() {
        if !has_python3() {
            println!("Skipping test_process_cancellation: python3 not available");
            return;
        }

        let manager = ExecutionManager::new();
        // Infinite python sleep loop
        let code = "import time\nwhile True:\n    time.sleep(0.1)";
        let req = ExecutionRequest::new(Language::Python, code, None, None);
        let id = manager.start_execution(req);

        std::thread::sleep(Duration::from_millis(150));
        assert!(manager.is_running());

        let stopped = manager.stop();
        assert!(stopped);

        let mut finished = false;
        let start = std::time::Instant::now();
        while start.elapsed() < Duration::from_secs(3) {
            for event in manager.poll_events() {
                if event.execution_id() == id {
                    if let ExecutionEvent::Finished { error, .. } = event {
                        assert_eq!(error, Some("Execution cancelled".to_string()));
                        finished = true;
                        break;
                    }
                }
            }
            if finished {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }

        assert!(finished);
        assert!(!manager.is_running());
    }

    #[test]
    fn test_missing_executable() {
        let (tx, _rx) = flume::unbounded();
        let cancel = Arc::new(AtomicBool::new(false));
        let res = process::run_and_stream(
            ExecutionId::next(),
            "non_existent_binary_xyz_12345",
            &[],
            None,
            &cancel,
            &tx,
        );

        assert!(matches!(res, Err(RunnerError::ExecutableNotFound { .. })));
    }

    #[test]
    fn test_multiple_executions_supersede() {
        if !has_python3() {
            println!("Skipping test_multiple_executions_supersede: python3 not available");
            return;
        }

        let manager = ExecutionManager::new();
        // Start long running python task
        let code1 = "import time\ntime.sleep(2)\nprint('first done')";
        let req1 = ExecutionRequest::new(Language::Python, code1, None, None);
        let id1 = manager.start_execution(req1);

        // Immediately start second task
        let code2 = "print('second executed immediately')";
        let req2 = ExecutionRequest::new(Language::Python, code2, None, None);
        let id2 = manager.start_execution(req2);

        assert_ne!(id1, id2);

        let mut lines2 = Vec::new();
        let mut finished2 = false;
        let start = std::time::Instant::now();

        while start.elapsed() < Duration::from_secs(5) {
            for event in manager.poll_events() {
                if event.execution_id() == id2 {
                    match event {
                        ExecutionEvent::Output { text, .. } => lines2.push(text),
                        ExecutionEvent::Finished { exit_code, .. } => {
                            assert_eq!(exit_code, Some(0));
                            finished2 = true;
                            break;
                        }
                        _ => {}
                    }
                }
            }
            if finished2 {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }

        assert!(finished2);
        assert!(lines2
            .iter()
            .any(|l| l.contains("second executed immediately")));
    }

    #[test]
    fn test_execution_state_lifecycle() {
        assert!(!ExecutionState::Idle.is_active());
        assert!(ExecutionState::Preparing.is_active());
        assert!(ExecutionState::Compiling.is_active());
        assert!(ExecutionState::Running.is_active());
        assert!(ExecutionState::Stopping.is_active());
        assert!(!ExecutionState::Finished.is_active());
        assert!(!ExecutionState::Failed.is_active());
    }
}
