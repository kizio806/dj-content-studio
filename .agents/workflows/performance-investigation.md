# Workflow: Performance Investigation

- **Trigger**: Suspected latency bottleneck (e.g., `list_projects`, media probing, SVG/image crop throughput, memory growth).
- **Preconditions**: Reproducible synthetic dataset and benchmark harness.
- **Execution**: Follow `skills/performance-analysis/SKILL.md`; verify against `rules/database-and-storage.md`.
- **Testing & Documentation**: Capture before/after benchmark tables locally and verify correctness equivalence tests pass.
- **Completion Criteria**: Measured improvement documented cleanly in `docs/testing.md`; no flaky timing assertions in PR CI.
