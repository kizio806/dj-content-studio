# Rule: Coverage & Mutation Standards

- **Scope**: `apps/desktop/vitest.config.ts`, `stryker.config.mjs`, `codecov.yml`, `sonar-project.properties`, Rust `cargo-llvm-cov` / `cargo-mutants` workflows.
- **Required**: Maintain >= **95%** Statements, Branches, Functions, and Lines in TypeScript (`pnpm test:coverage`). Report Rust coverage separately per crate/area via `cargo-llvm-cov` in CI (`95%` target for domain/application/sync/rendering; `90%` database/storage/media; `85%` desktop host). Investigate surviving mutants rather than hiding them.
- **Prohibited**: Mixing Rust and TS coverage into one blended figure, presenting line coverage as branch coverage, blanket coverage exclusions to inflate percentages, or setting `break` thresholds only after artificially removing hard branches.
- **Rationale**: Ensures every gate measures real behavioral coverage cleanly and transparently.
- **Verification**: Local `pnpm test:coverage`, CI `cargo-llvm-cov`, and scheduled Stryker/`cargo-mutants` runs.
