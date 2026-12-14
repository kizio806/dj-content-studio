# Development Guide

## Toolchains

- **Rust (stable)**: `rustc`, `cargo`, `clippy`, `rustfmt` (workspace MSRV `1.85`; repository includes [`rust-toolchain.toml`](../rust-toolchain.toml)).
- **FFmpeg & FFprobe**: Available on `PATH` or configured in Settings inside the app.
- **Node.js `>= 20.0.0` & pnpm (`11.26.0`)**: Required only at build/test time (`node_modules` is never shipped inside end-user bundles).

## Local Commands

```bash
# Install frontend dependencies cleanly
pnpm install --frozen-lockfile

# Launch full native Tauri 2 desktop application in development mode
pnpm dev

# Build frontend & compile native desktop binary
pnpm --filter @dj-content-studio/desktop exec tauri build --no-bundle
```

## Regenerating TypeScript IPC Contracts

Whenever wire DTO structs or enums change inside `crates/contracts/src/lib.rs`, regenerate [`apps/desktop/src/bindings/contracts.generated.ts`](../apps/desktop/src/bindings/contracts.generated.ts):

```bash
pnpm contracts:export
```

`cargo test -p djcs-contracts` fails automatically if generated bindings drift from Rust types.

## Formatting, Linting & Boundary Checks

```bash
pnpm format:check
pnpm check:boundaries
pnpm lint
pnpm typecheck
pnpm build
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

- `pnpm check:boundaries` runs unit tests against [`scripts/check-boundaries.mjs`](../scripts/check-boundaries.mjs), inspects the Cargo workspace graph (`cargo metadata --no-deps --format-version 1`), verifies frontend `@tauri-apps/*` IPC isolation, and enforces synchronized `1.0.0` product versions across manifests.

## Environment Configuration

| Variable          | Purpose                                                                                |
| ----------------- | -------------------------------------------------------------------------------------- |
| `DJCS_DATA_DIR`   | Overrides the platform app data directory (projects, SQLite DB, temp renders, backups) |
| `DJCS_THEMES_DIR` | Overrides the external themes root directory                                           |
| `RUST_LOG`        | Configures `tracing-subscriber` log verbosity (e.g., `djcs=debug,info`)                |

## Desktop Troubleshooting for Developers

- **Opening Vite URL directly in Chrome/Firefox**: Opening `http://127.0.0.1:5173` outside Tauri lacks `__TAURI_INTERNALS__`; run `pnpm dev` to launch the native desktop window.
- **Prettier & Specta bindings**: Generated bindings are excluded via `.prettierignore` so `pnpm format` never overwrites Specta formatting.
