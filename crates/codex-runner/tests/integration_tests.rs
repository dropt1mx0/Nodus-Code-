use codex_runner::{
    ExecutionEvent, ExecutionId, ExecutionManager, ExecutionRequest, ExecutionState, Language,
};
use std::time::{Duration, Instant};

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

fn collect_execution_results(
    manager: &ExecutionManager,
    id: ExecutionId,
    timeout: Duration,
) -> (Vec<String>, Option<i32>, ExecutionState) {
    let mut lines = Vec::new();
    let mut exit_code_res = None;
    let mut final_state = ExecutionState::Idle;
    let start = Instant::now();

    while start.elapsed() < timeout {
        for event in manager.poll_events() {
            if event.execution_id() == id {
                match event {
                    ExecutionEvent::Output { text, .. } => lines.push(text),
                    ExecutionEvent::StatusChanged { state, .. } => final_state = state,
                    ExecutionEvent::Finished { exit_code, .. } => {
                        exit_code_res = exit_code;
                        return (lines, exit_code_res, final_state);
                    }
                    _ => {}
                }
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    }

    (lines, exit_code_res, final_state)
}

#[test]
fn scenario_1_valid_rust_program() {
    if !has_rustc() {
        eprintln!("Skipping: rustc not available");
        return;
    }

    let manager = ExecutionManager::new();
    let code = r#"
fn main() {
    println!("Nodus Rust execution successful! Result: {}", 40 + 2);
}
"#;
    let req = ExecutionRequest::new(Language::Rust, code, None, None);
    let id = manager.start_execution(req);

    let (lines, code, state) = collect_execution_results(&manager, id, Duration::from_secs(10));
    assert_eq!(code, Some(0));
    assert_eq!(state, ExecutionState::Finished);
    assert!(lines
        .iter()
        .any(|l| l.contains("Nodus Rust execution successful! Result: 42")));
}

#[test]
fn scenario_2_invalid_rust_compilation_error() {
    if !has_rustc() {
        eprintln!("Skipping: rustc not available");
        return;
    }

    let manager = ExecutionManager::new();
    let code = r#"
fn main() {
    this_is_an_undefined_function_call();
}
"#;
    let req = ExecutionRequest::new(Language::Rust, code, None, None);
    let id = manager.start_execution(req);

    let (lines, code, state) = collect_execution_results(&manager, id, Duration::from_secs(10));
    assert_ne!(code, Some(0));
    assert_eq!(state, ExecutionState::Failed);
    assert!(lines
        .iter()
        .any(|l| l.contains("cannot find function `this_is_an_undefined_function_call`")));
}

#[test]
fn scenario_3_valid_python_program() {
    if !has_python3() {
        eprintln!("Skipping: python3 not available");
        return;
    }

    let manager = ExecutionManager::new();
    let code = "print('Nodus Python execution ok!')\nfor i in range(3):\n    print(f'Count: {i}')";
    let req = ExecutionRequest::new(Language::Python, code, None, None);
    let id = manager.start_execution(req);

    let (lines, code, state) = collect_execution_results(&manager, id, Duration::from_secs(5));
    assert_eq!(code, Some(0));
    assert_eq!(state, ExecutionState::Finished);
    assert!(lines
        .iter()
        .any(|l| l.contains("Nodus Python execution ok!")));
    assert!(lines.iter().any(|l| l.contains("Count: 2")));
}

#[test]
fn scenario_4_python_program_with_exception() {
    if !has_python3() {
        eprintln!("Skipping: python3 not available");
        return;
    }

    let manager = ExecutionManager::new();
    let code = "def compute():\n    return 10 / 0\ncompute()";
    let req = ExecutionRequest::new(Language::Python, code, None, None);
    let id = manager.start_execution(req);

    let (lines, code, state) = collect_execution_results(&manager, id, Duration::from_secs(5));
    assert_ne!(code, Some(0));
    assert_eq!(state, ExecutionState::Failed);
    assert!(lines
        .iter()
        .any(|l| l.contains("ZeroDivisionError: division by zero")));
}

#[test]
fn scenario_5_unicode_output() {
    if !has_python3() {
        eprintln!("Skipping: python3 not available");
        return;
    }

    let manager = ExecutionManager::new();
    let code = "print('Greek: αβγδε | Cyrillic: Привет мир | CJK: 你好世界 | Emoji: 🚀🔥⚡')";
    let req = ExecutionRequest::new(Language::Python, code, None, None);
    let id = manager.start_execution(req);

    let (lines, code, state) = collect_execution_results(&manager, id, Duration::from_secs(5));
    assert_eq!(code, Some(0));
    assert_eq!(state, ExecutionState::Finished);
    assert!(
        lines
            .iter()
            .any(|l| l
                .contains("Greek: αβγδε | Cyrillic: Привет мир | CJK: 你好世界 | Emoji: 🚀🔥⚡"))
    );
}

#[test]
fn scenario_6_long_running_process_and_stop() {
    if !has_python3() {
        eprintln!("Skipping: python3 not available");
        return;
    }

    let manager = ExecutionManager::new();
    let code = "import time\nprint('starting sleep')\ntime.sleep(10)\nprint('finished sleep')";
    let req = ExecutionRequest::new(Language::Python, code, None, None);
    let id = manager.start_execution(req);

    // Wait until process starts
    std::thread::sleep(Duration::from_millis(200));
    assert!(manager.is_running());

    // Trigger stop
    let stopped = manager.stop();
    assert!(stopped);

    let (lines, code, _state) = collect_execution_results(&manager, id, Duration::from_secs(4));
    assert!(lines.iter().any(|l| l.contains("starting sleep")));
    assert!(!lines.iter().any(|l| l.contains("finished sleep")));
    assert_eq!(code, None);
    assert!(!manager.is_running());
}

#[test]
fn scenario_7_unsaved_source_execution() {
    if !has_python3() {
        eprintln!("Skipping: python3 not available");
        return;
    }

    let manager = ExecutionManager::new();
    // Simulate unsaved in-memory buffer without any file on disk
    let unsaved_code = "name = 'Unsaved Buffer'\nprint(f'Running unsaved source: {name}')";
    let req = ExecutionRequest::new(Language::Python, unsaved_code, None, None);
    let id = manager.start_execution(req);

    let (lines, code, state) = collect_execution_results(&manager, id, Duration::from_secs(5));
    assert_eq!(code, Some(0));
    assert_eq!(state, ExecutionState::Finished);
    assert!(lines
        .iter()
        .any(|l| l.contains("Running unsaved source: Unsaved Buffer")));
}
