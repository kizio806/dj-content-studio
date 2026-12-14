---
name: performance-analysis
description: Benchmark SQLite queries, path checks, SVG/image rasterization, and media pipeline throughput with reproducible before/after data.
---

# Skill: Performance Analysis

- **When to use**: Investigating slow UI loads, N+1 SQLite queries, sluggish image resizing, or high memory use during renders.
- **Required context**: `.agents/rules/database-and-storage.md`, `.agents/context/runtime-and-data-flow.md`.
- **Prerequisites**: Reproducible benchmark harness (Criterion) and isolated temporary datasets.

## Procedure

1. Define clear workload metrics (e.g., `list_projects` across `100` projects, `4K -> 440x440` PNG crop, SVG rasterization latency).
2. Capture repeatable baseline numbers via `cargo bench` BEFORE changing production code.
3. Address identified bottlenecks cleanly (e.g., batched `SELECT` replacing `1 + N` loops).
4. Re-run the exact same benchmark and test correctness invariants after the optimization.

- **Expected outputs**: Reproducible Criterion benches, documented baseline/delta numbers, and passing functional tests.
- **Verification**: `cargo bench --no-fail-fast` output observed locally; never commit brittle millisecond assertions in PR CI.
- **Failure handling**: If no bottleneck is measurable, skip speculative complexity.
- **Related**: `.agents/workflows/performance-investigation.md`.
