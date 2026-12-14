---
name: coverage-and-mutation
description: Measure independent Rust and TypeScript coverage, enforce thresholds without gaming exclusions, and run/analyze StrykerJS and cargo-mutants.
---

# Skill: Coverage and Mutation

- **When to use**: Validating coverage gates, closing behavioral gaps, or evaluating mutant survival.
- **Required context**: `.agents/context/quality-baseline.md`, `.agents/rules/coverage-and-mutation.md`.
- **Prerequisites**: Passing unit & integration tests.

## Procedure

1. Run `pnpm test:coverage` to verify >= 95% Statements, Branches, Functions, and Lines across non-generated `apps/desktop/src`.
2. Run `cargo llvm-cov --workspace --lcov --output-path target/llvm-cov/lcov.info` where `cargo-llvm-cov` is installed (or verify in CI).
3. Run `pnpm test:mutation` (StrykerJS) and inspect surviving mutants in `reports/mutation/`.
4. Run `cargo mutants` on domain crates where installed (`djcs-domain`, `djcs-projects`, `djcs-synchronization`, `djcs-templates`, `djcs-rendering`, `djcs-rekordbox`).
5. Convert genuine surviving mutants into behavioral tests instead of excluding files.

- **Expected outputs**: Accurate per-language metrics (`coverage-baseline`) and documented mutant analysis.
- **Verification**: Exact tool exit codes and printed LCOV/JSON summaries.
- **Failure handling**: Report missing local tools (`cargo-llvm-cov`, `cargo-mutants`) honestly instead of fabricating Rust coverage or mutant scores.
- **Related**: `.agents/workflows/test-gap-remediation.md`, `.agents/roles/qa-engineer.md`.
