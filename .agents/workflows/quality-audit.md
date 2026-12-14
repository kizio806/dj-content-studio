# Workflow: Quality Audit

- **Trigger**: Scheduled health review, pre-release readiness check, or post-refactor verification.
- **Preconditions**: Unmodified inspection baseline before drawing conclusions.
- **Discovery**: Read `context/quality-baseline.md`; adopt `roles/architect.md`, `roles/qa-engineer.md`, and `roles/security-auditor.md`; run `skills/audit-codebase/SKILL.md`.
- **Execution**: Capture exact tool versions and command outputs (`cargo test`, `clippy`, `vitest`, `check:boundaries`, `stryker`/mutants where installed).
- **Reporting**: Record evidence-backed findings with P0–P3 severities and VERIFIED/OBSERVED/NOT TESTED status directly in the working audit summary.
- **Completion Criteria**: No fabricated numbers, reproducible evidence attached, concrete remediation tasks tracked cleanly.
