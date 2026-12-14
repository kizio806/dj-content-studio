# Workflow: Bug Fix

- **Trigger**: Confirmed defect, race condition, regression, or unexpected error behavior.
- **Preconditions**: Defect reproduced via inspection or minimal test case.
- **Discovery**: Read `context/runtime-and-data-flow.md` and relevant domain/adapter files; follow `skills/bug-fix/SKILL.md`.
- **Planning**: Identify root cause boundary and design deterministic regression test failing prior to fix.
- **Implementation**: Apply minimal focused correction obeying `rules/rust.md`, `rules/concurrency-and-jobs.md`, `rules/database-and-storage.md`, `rules/frontend.md`, `rules/observability-and-errors.md`.
- **Testing**: Verify regression test passes along with full workspace test suites.
- **Review & Documentation**: Confirm unrelated code untouched; update audit/changelog notes if critical bug fixed.
- **Completion Criteria**: Regression test added and all mandatory checks green after final edit.
