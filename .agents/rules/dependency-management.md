# Rule: Dependency Management & Supply Chain Hygiene

- **Scope**: `Cargo.toml`, `Cargo.lock`, `deny.toml`, `package.json`, `apps/desktop/package.json`, `pnpm-lock.yaml`.
- **Required**: Commit reproducible lockfiles (`Cargo.lock`, `pnpm-lock.yaml`); use workspace dependency versions in Rust; allow only SPDX-compatible OSS licenses enumerated in `deny.toml` and `THIRD_PARTY_LICENSES.md`; justify every new crate or npm package cleanly.
- **Prohibited**: Unnecessary runtime dependencies, wildcard (`*`) dependency versions, placing `djcs-test-support` in production `[dependencies]`, or bundling GPL FFmpeg binaries without updating distribution compliance notices.
- **Rationale**: Keeps build sizes small, prevents license contamination, and simplifies vulnerability remediation.
- **Verification**: `pnpm install --frozen-lockfile`, `pnpm check:boundaries`, CI `cargo audit`, `cargo deny check`, and `osv-scanner`.
