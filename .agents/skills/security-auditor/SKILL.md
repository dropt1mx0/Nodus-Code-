---
name: security-auditor
description: Security auditing, vulnerability scanning, path traversal defense, safe process execution, and sandboxing governance for CodeX.
risk: safe
source: https://github.com/rustsec/advisory-db
date_added: "2026-10-30"
---

# Security Auditor Skill for CodeX

This skill guides security auditing, vulnerability mitigation, safe IPC, and defense-in-depth engineering for the CodeX native editor.

## Use This Skill When
- Auditing external process invocation (terminals, formatters, language servers, git).
- Handling untrusted workspace files, paths, and configurations (`.codex/config.toml`).
- Evaluating external dependencies against RustSec advisory database (`cargo audit`).
- Designing sandboxing policies for extensions and WASM runtimes.
- Reviewing file system I/O to prevent path traversal and arbitrary code execution.

## Do Not Use This Skill When
- Writing typical business logic or UI layouts.

---

## Security Invariants for CodeX

### 1. Safe Process Execution (No Shell Injection)
- NEVER invoke shell strings (`sh -c ...` or `bash -c ...`) with unescaped user or workspace inputs.
- Always use `std::process::Command::new(binary).args(&[...])` passing arguments as distinct string slices.
- Sanitize environment variables passed to child processes.

### 2. Path Traversal & Workspace Isolation
- When resolving file paths provided by users or extensions, ensure the canonicalized path stays within the workspace boundary or explicitly permitted roots:
  ```rust
  pub fn validate_workspace_path(root: &Path, requested: &Path) -> Result<PathBuf, SecurityError> {
      let canonical_root = root.canonicalize()?;
      let full_path = root.join(requested);
      let canonical_target = full_path.canonicalize()?;
      
      if !canonical_target.starts_with(&canonical_root) {
          return Err(SecurityError::PathTraversalAttempt(requested.to_path_buf()));
      }
      Ok(canonical_target)
  }
  ```

### 3. Supply Chain Security & Dependency Auditing
- Maintain `cargo-audit` in CI to detect vulnerabilities in dependencies.
- Pin third-party crate versions in `Cargo.lock`.
- Regularly inspect dependencies for abandoned or unmaintained packages.

### 4. Sandboxed Extension Capabilities
- Extensions executed via WASM runtimes (e.g. Wasmtime) must have zero access to the host filesystem, network, or environment by default.
- Require explicit user permissions in the extension manifest for filesystem or process access.

---

## Practical Checklist
- [ ] Are all external commands executed with explicit argument arrays (never shell strings)?
- [ ] Does file resolution guard against path traversal (`..` escapes)?
- [ ] Does `cargo audit` report zero known vulnerabilities?
- [ ] Are all unsafe blocks justified, documented, and minimized?
- [ ] Are extension APIs sandboxed with explicit permission boundaries?
