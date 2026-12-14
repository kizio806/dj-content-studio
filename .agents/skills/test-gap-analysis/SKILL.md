---
name: test-gap-analysis
description: Build a traceable behavior-to-test matrix across Rust crates and React modules to identify meaningful missing tests and failure paths.
---

# Skill: Test Gap Analysis

- **When to use**: Planning test expansion or auditing coverage quality before releases.
- **Required context**: `.agents/context/quality-baseline.md`, `.agents/rules/testing.md`.
- **Prerequisites**: Passing baseline `cargo test --workspace` and `pnpm test:coverage`.

## Procedure

1. List all public functions, state transitions, error variants, parsers, and UI interactions per crate/feature.
2. Map each behavior to existing unit, property, integration, E2E, or security tests.
3. Highlight untested error paths (corrupt media, failed persistence, cancellation races, symlink traversal, IPC failures).
4. Rank gaps by user/security impact (`P0`–`P3`) and assign the right test layer (never duplicate trivially across layers).

- **Expected outputs**: Prioritized gap table mapping missing behaviors to test suites cleanly.
- **Verification**: Cross-reference every gap directly against actual production branches.
- **Failure handling**: When line/branch coverage tooling (`cargo-llvm-cov`) is unavailable locally, document exact scope gap and inspect test assertions manually.
- **Related**: `.agents/roles/qa-engineer.md`, `.agents/workflows/test-gap-remediation.md`.
