---
name: rust-async-runtime
description: Async runtime architecture for CodeX using Tokio, non-blocking actor patterns, cancellation tokens, and safe multi-threaded concurrency between background workers and the GPUI UI loop.
risk: safe
source: https://github.com/tokio-rs/tokio
date_added: "2026-10-30"
---

# Rust Async Runtime Skill for CodeX

This skill covers async task management, Tokio runtime integration, cancellation semantics, and communication between background threads and the GPUI main thread.

## Use This Skill When
- Scheduling background asynchronous tasks (workspace file indexing, search, git polling).
- Managing long-running server processes (LSP client, DAP debugger client, PTY reader).
- Designing channel communication (tokio mpsc, watch, broadcast, or flume) between workers and UI.
- Handling graceful task cancellation when requests become obsolete (e.g., outdated completion requests).

## Do Not Use This Skill When
- Writing CPU-bound synchronous parsing (use rayon or dedicated background worker threads).
- Writing synchronous GPUI rendering logic (keep rendering frame-rate locked and purely synchronous).

---

## Core Concurrency Patterns for CodeX

### 1. UI Thread vs Background Thread Separation
- **The Golden Rule**: The GPUI main event loop must NEVER block. Any disk I/O, file scanning, git invocation, or network call MUST be offloaded to background worker tasks.
- **Returning to UI**: Use GPUI's async executor or channels to post update notifications back to views:
  ```rust
  // Background task sends result
  let (tx, rx) = flume::unbounded();
  tokio::spawn(async move {
      let results = perform_search(query).await;
      let _ = tx.send(results);
  });
  ```

### 2. Cooperative Task Cancellation
- Outdated requests (e.g., user types another keystroke while an LSP completion or fuzzy search is in-flight) must be immediately canceled to prevent wasted compute and race conditions:
  ```rust
  use tokio_util::sync::CancellationToken;

  let token = CancellationToken::new();
  let child_token = token.child_token();

  tokio::spawn(async move {
      tokio::select! {
          _ = child_token.cancelled() => {
              // Task aborted cleanly
          }
          result = heavy_async_operation() => {
              dispatch_result(result);
          }
      }
  });

  // When new input arrives:
  token.cancel();
  ```

### 3. Graceful Shutdown & Resource Cleanup
- Always monitor child processes (language servers, debug adapters, PTY processes).
- Ensure background workers catch shutdown signals and drain or cleanly close pipes before exiting.
- Never leak child processes when CodeX exits.

---

## Practical Checklist
- [ ] Is all heavy I/O and process communication decoupled from the UI thread?
- [ ] Are in-flight requests cancelled when obsolete user events occur?
- [ ] Are channel capacities bounded where appropriate to prevent memory ballooning?
- [ ] Does task panic isolation prevent the entire editor from crashing?
- [ ] Are all background tasks terminated cleanly on application exit?
