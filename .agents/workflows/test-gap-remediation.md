# Workflow: Test Gap Remediation

- **Trigger**: Identified behavioral test gaps, surviving mutants, or uncovered error/edge paths.
- **Preconditions**: Verified gap analysis without blanket coverage exclusions.
- **Discovery**: Run `skills/test-gap-analysis/SKILL.md`; review `rules/testing.md`, `rules/coverage-and-mutation.md`, and `rules/integration-and-e2e.md`.
- **Planning**: Prioritize high-risk missing behaviors (synchronization, persistence, cancellation races, filesystem/symlink security, real media audio/visual fidelity, frontend lifecycle).
- **Implementation**: Add targeted unit, `proptest`, integration, fuzz, benchmark, and WebDriver E2E tests at the right test layer.
- **Verification**: Execute `cargo test --workspace`, `pnpm test:coverage`, and mutation checks (`skills/coverage-and-mutation/SKILL.md`).
- **Completion Criteria**: All affected quality docs (`context/quality-baseline.md`, `docs/testing.md`) updated accurately; zero fake assertions or suppressed failures.
