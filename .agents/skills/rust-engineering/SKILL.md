---
name: rust-engineering
description: Production-grade native Rust engineering for CodeX, focusing on type design, zero-cost abstractions, memory efficiency, and idiomatic systems architecture.
risk: safe
source: https://github.com/rust-lang/api-guidelines
date_added: "2026-10-30"
---

# Rust Engineering Skill for CodeX

This skill guides idiomatic, high-performance systems engineering in Rust across all CodeX crates.

## Use This Skill When
- Designing public APIs, crate boundaries, and shared traits.
- Implementing memory-efficient data structures (custom buffers, token streams, caches).
- Writing robust error handling with `thiserror` and `anyhow`.
- Managing crate workspace dependencies, features, and compilation flags.
- Ensuring memory safety, lifetimes, and borrowing discipline without unnecessary allocations.

## Do Not Use This Skill When
- Writing async runtime task scheduling (use `rust-async-runtime`).
- Writing GPUI presentation views (use `gpui-development`).
- Writing domain-specific parsing (use `tree-sitter-engineering`).

---

## Core Engineering Principles for CodeX

### 1. Type Safety & Domain Modeling
- **Newtypes for Identifiers**: Wrap raw IDs in domain types to prevent coordinate/ID confusion:
  ```rust
  #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
  pub struct BufferId(pub u64);

  #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
  pub struct ViewId(pub u64);
  ```
- **Coordinate Integrity**: Distinguish UTF-8 byte offsets, UTF-16 code units (LSP), and grapheme cluster visual points. Never pass bare `usize` coordinates without clear semantic typing.

### 2. Zero-Cost Abstractions & Minimal Allocations
- Favor borrowed slices `&str` and `&[T]` over `String` and `Vec<T>` in read-only paths.
- Use `smallvec::SmallVec` or `smol_str::SmolStr` for short identifiers, tokens, and local buffers.
- Pre-allocate collection capacities when upper bounds are known (`Vec::with_capacity`).
- Leverage iterator combinators over temporary intermediate vectors.

### 3. Structured Error Handling
- Internal libraries must define explicit, strongly-typed error enums using `thiserror`:
  ```rust
  #[derive(Debug, thiserror::Error)]
  pub enum BufferError {
      #[error("I/O error reading buffer from {path}: {source}")]
      Io {
          path: std::path::PathBuf,
          #[source]
          source: std::io::Error,
      },
      #[error("Position {0:?} is out of bounds for buffer length {1}")]
      OutOfBounds(Position, usize),
  }
  ```
- Application glue or top-level command handlers may use `anyhow::Result` with rich `.context(...)`.
- Never silently ignore errors. Never call `.unwrap()` or `.expect()` on fallible external inputs or network/file operations.

### 4. Workspace & Dependency Discipline
- Define unified versions in root `Cargo.toml` under `[workspace.dependencies]`.
- Enforce strict compiler and lint flags in all crates:
  ```toml
  [workspace.lints.rust]
  unsafe_code = "deny"
  missing_debug_implementations = "warn"

  [workspace.lints.clippy]
  all = { level = "deny", priority = -1 }
  pedantic = { level = "warn", priority = -1 }
  ```

---

## Practical Checklist
- [ ] Are crate boundaries strictly respected with zero circular dependencies?
- [ ] Are all public types documented with docstrings and examples?
- [ ] Do all types implement `Debug`, `Clone`, and `PartialEq` where appropriate?
- [ ] Is `unsafe` completely avoided or rigorously documented and isolated behind safe abstractions?
- [ ] Does `cargo clippy --workspace --all-targets -- -D warnings` pass cleanly?
