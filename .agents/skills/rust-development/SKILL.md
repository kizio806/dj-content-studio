---
name: rust-development
description: Add or modify cohesive Rust workspace crates while maintaining workspace lints, domain isolation, and boundary checks.
---

# Skill: Rust Development

- **When to use**: Evolving domain context crates, adding modules, or refactoring crate dependencies.
- **Required context**: `.agents/context/architecture.md`, `.agents/rules/architecture.md`, `.agents/rules/rust.md`.
- **Prerequisites**: Clear single responsibility justifying any module or crate change.

## Procedure

1. Configure `[lints] workspace = true` in `Cargo.toml`; reference shared deps from `[workspace.dependencies]`.
2. Keep `djcs-test-support` strictly inside `[dev-dependencies]`.
3. Enforce `#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]` in crates that use `.unwrap()` only in tests; avoid panics in library APIs.
4. Keep public API surface intentional and derive `Debug` on public structs/enums (`missing_debug_implementations`).
5. Run `cargo metadata` / `pnpm check:boundaries` to verify DAG isolation.

- **Expected outputs**: Clippy-clean, well-tested crate module compliant with workspace hexagonal boundaries.
- **Verification**: `cargo fmt --all -- --check && cargo clippy -p <crate> --all-targets -- -D warnings && cargo test -p <crate> && pnpm check:boundaries`.
- **Failure handling**: Never bypass `check:boundaries` or move infrastructure traits into `djcs-domain`.
- **Related**: `.agents/roles/architect.md`, `.agents/roles/rust-engineer.md`.
