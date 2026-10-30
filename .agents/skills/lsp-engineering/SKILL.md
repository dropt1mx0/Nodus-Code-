---
name: lsp-engineering
description: Full Language Server Protocol (LSP 3.17+) client architecture for CodeX, handling JSON-RPC framing, process lifecycles, incremental document sync, async request multiplexing, cancellation, and diagnostics.
risk: safe
source: https://github.com/gluon-lang/lsp-types
date_added: "2026-10-30"
---

# LSP Engineering Skill for CodeX

This skill guides the design and implementation of the Language Server Protocol client subsystem in `codex-lsp`.

## Use This Skill When
- Spawning and managing language server child processes (e.g. `rust-analyzer`, `pyright`, `typescript-language-server`, `gopls`).
- Implementing JSON-RPC 2.0 message framing over stdio (`Content-Length: ...\r\n\r\n`).
- Synchronizing document state (`textDocument/didOpen`, `textDocument/didChange`, `textDocument/didClose`).
- Dispatching requests (completions, hover, goto definition, code actions, format) with timeout and cancellation.
- Ingesting `textDocument/publishDiagnostics` and mapping errors/warnings to editor markers.

## Do Not Use This Skill When
- Parsing local syntax trees without a language server (use `tree-sitter-engineering`).
- Handling debugger adapters (use DAP / DAP client).

---

## Core LSP Client Architecture

### 1. JSON-RPC Framing & Stdio Transport
Every message on stdin/stdout adheres to the HTTP header framing format:
```text
Content-Length: 124\r\n
\r\n
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{...}}
```
Implement a dedicated `FramedReader` and `FramedWriter` on async pipes so parsing errors do not corrupt the stream.

### 2. Server Process Lifecycle & Crash Recovery
- **Initialize Handshake**: Send `initialize`, await response with server capabilities, send `initialized` notification.
- **Health Monitoring**: If the server exits unexpectedly, log stderr diagnostics, inform the user via the status bar, and offer automated restart with exponential backoff.
- **Graceful Shutdown**: On editor close or project switch, send `shutdown` request, await response, then send `exit` notification before terminating child process.

### 3. Asynchronous Request Multiplexing & Cancellation
```rust
use std::collections::HashMap;
use tokio::sync::oneshot;

pub struct LspClient {
    next_request_id: std::sync::atomic::AtomicI64,
    pending_requests: std::sync::Arc<parking_lot::Mutex<HashMap<i64, oneshot::Sender<Result<serde_json::Value, LspError>>>>>,
}

impl LspClient {
    pub async fn request<R: lsp_types::request::Request>(&self, params: R::Params) -> Result<R::Result, LspError> {
        let id = self.next_request_id.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let (tx, rx) = oneshot::channel();
        self.pending_requests.lock().insert(id, tx);
        
        self.send_payload(build_request_json(id, R::METHOD, params)).await?;
        
        rx.await.map_err(|_| LspError::Cancelled)?
    }

    pub fn cancel_request(&self, id: i64) {
        let _ = self.pending_requests.lock().remove(&id);
        self.send_notification("$/cancelRequest", serde_json::json!({ "id": id }));
    }
}
```

### 4. Incremental Document Synchronization
- Maintain a version counter per open document (`i32`).
- On text edit, send `textDocument/didChange` with either incremental `TextDocumentContentChangeEvent` (range + text) or full buffer content depending on server capabilities.

---

## Practical Checklist
- [ ] Is server communication completely asynchronous and non-blocking?
- [ ] Are obsolete completion and hover requests immediately cancelled?
- [ ] Are UTF-16 LSP line/character coordinates accurately converted to buffer offsets?
- [ ] Does the client cleanly survive server crashes and process restarts?
- [ ] Are diagnostics parsed without blocking the editor UI thread?
