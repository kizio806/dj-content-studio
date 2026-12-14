# Workflow: Code Review

- **Trigger**: Reviewing a local change batch or pull request prior to merge.
- **Preconditions**: Inspect complete `git diff` rather than relying on commit prose.
- **Execution**:
  1. Check crate boundaries (`rules/architecture.md`) and IPC sync (`contracts.generated.ts`).
  2. Audit Rust error paths, concurrency safety (`rules/concurrency-and-jobs.md`), and security (`rules/tauri-security.md`).
  3. Audit React UI isolation (`rules/frontend.md`) and test assertions (`rules/testing.md`).
  4. Verify CI/local test execution evidence after latest diff.
- **Completion Criteria**: Clear PASS / PASS WITH ISSUES / FAIL verdict backed by exact file references and executed commands.
