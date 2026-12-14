# Rule: Architecture Boundaries

- **Scope**: `Cargo.toml`, `crates/*`, `apps/desktop/src-tauri`, `apps/desktop/src`, `scripts/check-boundaries.mjs`.
- **Required**: Enforce strict hexagonal layering: `djcs-domain` has zero internal dependencies; domain context crates depend only on kernel/siblings; `djcs-application` coordinates domain logic and async trait ports cleanly without concrete adapters; `djcs-contracts` owns Specta wire DTOs synced to `apps/desktop/src/bindings/contracts.generated.ts`.
- **Prohibited**: Importing `tauri`, `sqlx`, `resvg`, or `tokio::process` in domain/application crates; circular crate dependencies; hand-editing `contracts.generated.ts`; leaving `djcs-test-support` in production `[dependencies]`.
- **Rationale**: Keeps domain logic fast to test in memory, prevents UI transport coupling, and eliminates Rust/TS type drift.
- **Verification**: `pnpm check:boundaries` and `cargo test -p djcs-contracts`.
