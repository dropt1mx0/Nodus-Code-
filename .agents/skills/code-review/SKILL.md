---
name: code-review
description: Code review standards and strict engineering rules verification for CodeX pull requests, refactorings, and subsystem additions.
risk: safe
source: https://github.com/google/eng-practices
date_added: "2026-10-30"
---

# Code Review Skill for CodeX

This skill provides code quality enforcement, correctness verification, and strict engineering rule auditing for all code written for CodeX.

## Use This Skill When
- Reviewing code changes, PRs, or new crate implementations before merging.
- Conducting self-review after completing features or bug fixes.
- Verifying compliance with the CodeX Strict Engineering Rules.
- Auditing error handling, documentation, and automated test coverage.

## Do Not Use This Skill When
- Profiling low-level performance (use `performance-engineering`).
- Performing security penetration assessments (use `security-auditor`).

---

## CodeX Strict Engineering Rules Verification

When conducting code review, rigorously verify every item against the CodeX Engineering Manifesto:

1. **No Giant Monolithic Files**: Are modules cohesive, focused, and reasonably sized?
2. **No Fake Implementations**: Are all UI components, buttons, and views backed by real engine functionality? (No non-functional dummy buttons or placeholder mocks).
3. **No TODO Placeholders**: Are required features fully implemented rather than deferred with `// TODO`?
4. **No Swallowed Errors**: Are all `Result` values handled explicitly? (No `let _ = ...` on fallible operations without logging or handling).
5. **Never Block the UI Thread**: Is all disk I/O, subprocess execution, and heavy indexing strictly offloaded to worker threads?
6. **No Duplicated State**: Is the editor state unified? (Are cursors and buffers bound to a single authoritative source of truth?).
7. **No Unjustified Dependencies**: Are new crates vetted for maintenance, security, and necessity?
8. **Never Claim Success Without Verification**: Has the code been compiled, executed, and tested with automated verification?

---

## Code Review Dimensions

### 1. Correctness & Edge Cases
- Does the code handle empty buffers, Unicode characters, and rapid keystroke bursts?
- Are off-by-one errors eliminated in coordinate mappings?

### 2. Error Handling & Resilience
- Are error messages informative and actionable?
- Does failure in one subsystem (e.g. LSP crash) avoid taking down the whole editor?

### 3. Maintainability & Cleanliness
- Are all public types and functions documented?
- Does `cargo fmt` and `cargo clippy --workspace --all-targets -- -D warnings` pass with zero warnings?

---

## Practical Checklist
- [ ] Does the change strictly satisfy the 8 CodeX Strict Engineering Rules?
- [ ] Are automated tests provided for both positive and negative/edge cases?
- [ ] Is there zero compiler or clippy warning?
- [ ] Are comments meaningful, explaining "why" rather than repeating "what"?
- [ ] Has the author verified the implementation by executing it?
