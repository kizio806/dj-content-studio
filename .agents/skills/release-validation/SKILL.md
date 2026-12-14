---
name: release-validation
description: Execute pre-release readiness checks, manifest version consistency, licensing audits, bundle builds, and quality verification across desktop targets.
---

# Skill: Release Validation

- **When to use**: Preparing a version bump, public GitHub release, or installer packaging verification.
- **Required context**: `.agents/context/quality-baseline.md`, `.agents/rules/open-source.md`, `.agents/context/platforms.md`.
- **Prerequisites**: All P0/P1 blockers resolved cleanly on `main`.

## Procedure

1. Audit `Cargo.toml`, `package.json`, `apps/desktop/package.json`, and `apps/desktop/src-tauri/tauri.conf.json` for synchronized version numbers via `pnpm check:boundaries`.
2. Verify `LICENSE`, `THIRD_PARTY_LICENSES.md`, `SECURITY.md`, and `docs/installation.md` FFmpeg licensing boundaries.
3. Run the complete local verification suite (`format:check`, `check:boundaries`, `lint`, `typecheck`, `test:coverage`, `cargo clippy`, `cargo test --workspace`).
4. Build desktop packages (`pnpm --filter @dj-content-studio/desktop exec tauri build --no-bundle` / `pnpm desktop:build`) cleanly and inspect CI OS matrix + security workflows.

- **Expected outputs**: Verified release readiness status and bundle artifacts with accurate platform coverage disclosure.
- **Verification**: Exact exit codes for all executed checks and explicit list of platform CI-only validations.
- **Failure handling**: Block release if any P0/P1 security, data-loss, or core workflow bug remains open.
- **Related**: `.agents/workflows/release.md`, `.agents/roles/devops-engineer.md`.
