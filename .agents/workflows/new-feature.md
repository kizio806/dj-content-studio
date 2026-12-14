# Workflow: New Feature

- **Trigger**: Implementing a new end-to-end capability or domain extension.
- **Preconditions**: Backend contracts match existing or cleanly approved hexagonal boundaries; no unimplemented UI stubs.
- **Discovery**: Read `context/architecture.md`, `context/product.md`, and `context/runtime-and-data-flow.md`; adopt `roles/architect.md` + task specialist role; follow `skills/new-feature/SKILL.md`.
- **Planning**: Define domain invariants, repository/storage traits, DTO changes (`crates/contracts`), Tauri command surface, and frontend components.
- **Implementation**: Apply `rules/architecture.md`, `rules/rust.md`, `rules/tauri-security.md`, `rules/frontend.md`. Regenerate `contracts.generated.ts` via `pnpm contracts:export`.
- **Testing**: Add unit tests, repository/pipeline integration tests, and React/Zustand tests enforcing `rules/testing.md` and `rules/coverage-and-mutation.md`.
- **Review & Documentation**: Verify diff, inspect `README.md` / `docs/architecture.md`, and update `context/product.md` if capability surface expanded.
- **Completion Criteria**: All format, boundary, lint, typecheck, `test:coverage`, `cargo clippy`, and `cargo test --workspace` gates pass.
