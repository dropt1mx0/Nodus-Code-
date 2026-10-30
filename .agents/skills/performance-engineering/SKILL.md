---
name: performance-engineering
description: Performance engineering, profiling, memory optimization, and benchmarking for native Rust and GPUI applications in CodeX.
risk: safe
source: https://github.com/nnethercote/perf-book
date_added: "2026-10-30"
---

# Performance Engineering Skill for CodeX

This skill establishes empirical performance engineering, profiling techniques, memory optimization, and benchmarking methodologies for CodeX.

## Use This Skill When
- Measuring and optimizing cold startup latency (< 50ms target).
- Profiling memory allocations and memory leaks using heap profilers.
- Generating CPU flamegraphs under heavy editing and indexing loads.
- Writing microbenchmarks with `criterion` for core algorithms (Rope operations, fuzzy search, syntax tree updates).
- Virtualizing large lists, trees, and text buffers to sustain smooth 60+ FPS frame rates.

## Do Not Use This Skill When
- Profiling web browsers or Web Vitals (this is for native systems programming).
- Adding unmeasured micro-optimizations that degrade code readability.

---

## Core Performance Methodologies for CodeX

### 1. Measurement First: Profiling Tools
- **CPU Profiling**:
  ```bash
  cargo flamegraph --bin codex-app -- <args>
  perf record -g -- target/release/codex-app
  perf report
  ```
- **Heap Allocation Profiling**:
  ```bash
  cargo test --bench bench_buffer -- --bench
  DHAT_OUTPUT=dhat.json cargo run --release --features dhat-heap
  ```
- **Cache Misses & Instructions**: Use `perf stat target/release/codex-app` to inspect L1 cache miss rates and branch mispredictions.

### 2. Zero-Allocation Hot Paths
- In editing hot paths (cursor movement, syntax queries on keystroke, frame rendering), ensure ZERO heap allocations per frame.
- Reuse scratch vectors and buffers (`SmallVec`, cleared `Vec::clear()`) instead of allocating fresh collections.
- Cache text layout lines (`ShapedLine`) and invalidate only when the corresponding line changes.

### 3. High-Performance Memory Allocator
- For native multi-threaded desktop performance, consider configuring `mimalloc` or `jemalloc` in `codex-app`:
  ```rust
  #[global_allocator]
  static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;
  ```

### 4. Continuous Benchmarking Matrix
Maintain automated benchmarks under `benchmarks/`:
- `bench_buffer_insert`: Time to insert 10,000 keystrokes at random positions in a 10MB rope.
- `bench_syntax_reparse`: Incremental re-parse latency after single character insertion.
- `bench_fuzzy_search`: Querying 100,000 file paths using `nucleo`.
- `bench_workspace_index`: Time to walk and index a 50,000-file repository.

---

## Practical Checklist
- [ ] Has every optimization been validated against an empirical baseline benchmark?
- [ ] Does cold application startup complete in under 50ms?
- [ ] Is idle CPU utilization < 0.1%?
- [ ] Is memory consumption under 80MB when opening a project with 10,000 files?
- [ ] Are text rendering and scrolling completely stutter-free?
