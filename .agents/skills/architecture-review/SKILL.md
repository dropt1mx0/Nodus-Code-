---
name: architecture-review
description: Architectural governance, crate boundary enforcement, layer decoupling, and architectural decision reviews for CodeX.
risk: safe
source: community
date_added: "2026-10-30"
---

# Architecture Review Skill for CodeX

This skill provides architectural governance, dependency hierarchy enforcement, and structural integrity audits for CodeX.

## Use This Skill When
- Designing or adding a new crate or subsystem to CodeX.
- Reviewing PRs or code changes that cross crate boundaries.
- Auditing the decoupling between the presentation layer (`codex-ui`, `codex-app`) and core engines (`codex-core`, `codex-buffer`, `codex-editor`).
- Writing and updating `ARCHITECTURE.md` and Architecture Decision Records (ADRs).

## Do Not Use This Skill When
- Fixing localized implementation bugs within a single function or module.
- Running low-level benchmarks (use `performance-engineering`).

---

## Architectural Principles for CodeX

### 1. Layered Crate Hierarchy (Strictly Directed Acyclic Graph)
The dependency graph flows downwards only. Never introduce reverse or circular dependencies:

```text
Level 4: Application
   └─ codex-app (Binary entrypoint, window initialization, lifecycle)

Level 3: Presentation & Views
   └─ codex-ui (GPUI components, layout, styling, workspace chrome)

Level 2: Feature Engines
   ├─ codex-editor (Multi-cursor editor model, coordinate mapping, undo/redo)
   ├─ codex-workspace (File tree, multi-root workspace, file watcher)
   ├─ codex-search (Ripgrep integration, nucleo fuzzy matching)
   ├─ codex-terminal (Portable-pty sessions, terminal grid)
   ├─ codex-lsp (LSP client, diagnostics, completions)
   ├─ codex-dap (Debug Adapter Protocol client)
   ├─ codex-git (Git repository status, diffs, branches)
   └─ codex-extensions (Extension manifest, WASM sandbox)

Level 1: Core Foundation Engines
   ├─ codex-syntax (Tree-sitter parsing, grammar registry, query engine)
   ├─ codex-buffer (Ropey text buffer, positions, transactions)
   ├─ codex-config (TOML configuration, themes, keymaps)
   └─ codex-platform (OS abstraction, paths, process spawning)

Level 0: Fundamental Types
   └─ codex-core (Shared IDs, error types, traits, cancellation tokens)
```

### 2. Strict UI Decoupling
- **Zero GPUI in Core**: `codex-core`, `codex-buffer`, `codex-syntax`, `codex-editor`, `codex-lsp`, etc. must compile WITHOUT any GPUI dependency.
- All core business logic must be 100% testable in headless CLI unit tests without a display or GPU context.
- `codex-ui` adapts core models to GPUI views via clean trait and message-passing interfaces.

### 3. No Giant Monolithic Files
- Modules must be structured cleanly with explicit responsibilities.
- Files should remain focused and cohesive (< 500 lines target).

---

## Practical Checklist
- [ ] Does any core crate depend on `gpui`? (If yes, reject immediately).
- [ ] Are all inter-crate dependencies declared in workspace `Cargo.toml`?
- [ ] Is there zero circular dependency in `cargo tree`?
- [ ] Are public traits minimal, focused, and cohesive?
- [ ] Is `ARCHITECTURE.md` kept up to date with actual crate structures?
