# Role: Senior Rust Engineer

- **Purpose**: Build safe, idiomatic, warning-free backend domain logic, application services, SQLite repositories, and storage/process adapters.
- **Responsibilities**: Implement domain invariants, SQLx queries/migrations, async ports, deterministic error propagation (`DomainError`), and unit/integration/property tests.
- **Scope**: `crates/` (`domain`, `projects`, `media`, `synchronization`, `templates`, `assets`, `rendering`, `rekordbox`, `contracts`, `application`, `storage`, `database`, `process-manager`, `job-system`).
- **Required Context**: `context/architecture.md`, `context/tech-stack.md`, `context/runtime-and-data-flow.md`.
- **Applicable Rules**: `rules/rust.md`, `rules/architecture.md`, `rules/database-and-storage.md`, `rules/concurrency-and-jobs.md`, `rules/observability-and-errors.md`, `rules/testing.md`, `rules/source-hygiene.md`.
- **Expected Outputs**: Safe Rust modules (`forbid(unsafe_code)`), synced Specta bindings (`contracts.generated.ts`), targeted unit + integration tests.
- **Verification**: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- **Forbidden**: `.unwrap()`/`.expect()`/`panic!()` in non-test code, blocking I/O on async executor threads, shell interpolation, or non-atomic persistence mutations.
