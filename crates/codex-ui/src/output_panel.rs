//! Output panel state and UI rendering for Nodus Code.

use codex_runner::{ExecutionEvent, ExecutionId, ExecutionState, Language, OutputLine};

/// Maximum log lines retained in the output buffer.
pub const MAX_PANEL_LINES: usize = 5_000;

/// State for the bottom output console panel.
#[derive(Debug, Clone)]
pub struct OutputPanelState {
    pub is_visible: bool,
    pub state: ExecutionState,
    pub active_id: Option<ExecutionId>,
    pub active_language: Option<Language>,
    pub target_name: Option<String>,
    pub duration_ms: Option<u128>,
    pub exit_code: Option<i32>,
    pub lines: Vec<OutputLine>,
    pub auto_scroll: bool,
    pub scroll_top_line: usize,
    pub visible_line_count: usize,
}

impl Default for OutputPanelState {
    fn default() -> Self {
        Self::new()
    }
}

impl OutputPanelState {
    pub fn new() -> Self {
        Self {
            is_visible: false,
            state: ExecutionState::Idle,
            active_id: None,
            active_language: None,
            target_name: None,
            duration_ms: None,
            exit_code: None,
            lines: Vec::new(),
            auto_scroll: true,
            scroll_top_line: 0,
            visible_line_count: 10,
        }
    }

    /// Toggles visibility of the output panel.
    pub fn toggle_visibility(&mut self) {
        self.is_visible = !self.is_visible;
    }

    /// Clears all recorded output lines and statuses.
    pub fn clear(&mut self) {
        self.lines.clear();
        self.duration_ms = None;
        self.exit_code = None;
        self.scroll_top_line = 0;
    }

    /// Appends an output line and updates auto-scrolling position.
    pub fn add_line(&mut self, line: OutputLine) {
        if self.lines.len() >= MAX_PANEL_LINES {
            self.lines.remove(0);
        }
        self.lines.push(line);

        if self.auto_scroll {
            self.scroll_to_bottom();
        }
    }

    /// Adjusts viewport to show the latest lines.
    pub fn scroll_to_bottom(&mut self) {
        if self.lines.len() > self.visible_line_count {
            self.scroll_top_line = self.lines.len() - self.visible_line_count;
        } else {
            self.scroll_top_line = 0;
        }
    }

    /// Scrolls up by the given line delta. Disables auto-scroll if moved away from bottom.
    pub fn scroll_up(&mut self, delta: usize) {
        self.scroll_top_line = self.scroll_top_line.saturating_sub(delta);
        self.auto_scroll = false;
    }

    /// Scrolls down by the given line delta. Re-enables auto-scroll if reached bottom.
    pub fn scroll_down(&mut self, delta: usize) {
        let max_scroll = self.lines.len().saturating_sub(self.visible_line_count);
        self.scroll_top_line = (self.scroll_top_line + delta).min(max_scroll);
        if self.scroll_top_line >= max_scroll {
            self.auto_scroll = true;
        }
    }

    /// Ingests and processes an incoming execution event.
    pub fn handle_event(&mut self, event: ExecutionEvent) {
        // Enforce execution ID isolation: ignore events from old superseded runs
        if let Some(active) = self.active_id {
            if event.execution_id() != active {
                return;
            }
        }

        match event {
            ExecutionEvent::Started {
                id,
                language,
                target,
            } => {
                self.active_id = Some(id);
                self.active_language = Some(language);
                self.target_name = Some(target.clone());
                self.state = ExecutionState::Preparing;
                self.duration_ms = None;
                self.exit_code = None;
                self.is_visible = true;

                self.add_line(OutputLine::info(format!(
                    "─── [NODUS RUNNER] Executing {} ({}) ───",
                    target,
                    language.display_name()
                )));
            }
            ExecutionEvent::StatusChanged { state, message, .. } => {
                self.state = state;
                if let Some(msg) = message {
                    self.add_line(OutputLine::info(format!("• {}", msg)));
                }
            }
            ExecutionEvent::Output { kind, text, .. } => {
                self.add_line(OutputLine::new(kind, text));
            }
            ExecutionEvent::Finished {
                exit_code,
                duration_ms,
                error,
                ..
            } => {
                self.exit_code = exit_code;
                self.duration_ms = Some(duration_ms);
                self.state = if exit_code == Some(0) {
                    ExecutionState::Finished
                } else {
                    ExecutionState::Failed
                };

                if let Some(err) = error {
                    if err != "Execution cancelled" {
                        self.add_line(OutputLine::error(format!("Error: {}", err)));
                    }
                }
                self.add_line(OutputLine::info(
                    "────────────────────────────────────────────",
                ));
            }
        }
    }
}
