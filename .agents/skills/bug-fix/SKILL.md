---
name: bug-fix
description: Diagnose a verified defect systematically, reproduce it with a failing regression test first, fix the root cause cleanly, and verify all quality gates.
---

# Skill: Bug Fix

- **When to use**: Resolving any reported crash, race condition, UI defect, SQLite error, or media rendering bug.
- **Required context**: `.agents/context/runtime-and-data-flow.md`, `.agents/rules/testing.md`.
- **Prerequisites**: Exact reproduction path or inspection evidence.

## Procedure

1. Reproduce the failure locally via a minimal unit, integration, or component test capturing the faulty behavior before changing production logic.
2. Trace root cause across boundaries (domain invariant, SQLx query, Tokio race, IPC error formatting, React hook lifecycle).
3. Apply the minimal, clean fix preserving existing contracts and documentation.
4. Confirm the new regression test fails before the fix and passes cleanly after it.
5. Run formatting, linting, boundary checks, and full relevant Rust/TS suites.

- **Expected outputs**: Focused code fix + permanent regression test + passing verification logs.
- **Verification**: Full local gate pass after final edit.
- **Failure handling**: If the bug cannot be reproduced locally (e.g., Windows-only file lock), document the limitation clearly and test the invariant at the boundary layer.
- **Related**: `.agents/workflows/bug-fix.md`, `.agents/rules/observability-and-errors.md`.
