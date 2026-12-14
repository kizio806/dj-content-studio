# Contributing to DJ Content Studio

Thank you for contributing to **DJ Content Studio** (`1.0.0`)!

## Local Setup

1. Fork the repository and branch from `main`.
2. Install **Rust (stable)**, **Tauri 2 OS WebView libraries**, **FFmpeg & FFprobe**, **Node.js (`>= 20.0.0`)**, and **pnpm (`11.26.0`)** per [`docs/installation.md`](docs/installation.md).
3. Run `pnpm install --frozen-lockfile && cargo test --workspace && pnpm test:coverage` to verify your environment.

## Engineering Standards

Contributors must follow [`AGENTS.md`](AGENTS.md) and `.agents/`:

- **Hexagonal boundaries**: Keep `crates/domain`, `crates/application`, and domain context crates free of `tauri`, `sqlx`, and OS adapters.
- **Rust safety & contracts**: Keep `unsafe_code = "forbid"`, avoid `unwrap()`/`expect()` outside tests, and regenerate Specta contracts via `pnpm contracts:export` whenever `crates/contracts` changes.
- **TypeScript strictness**: Avoid `any` and `@ts-ignore`; maintain `>= 95%` frontend coverage.
- **Brand neutrality**: Keep application code brand-agnostic (themes live under `themes/`).
- **Never commit media or secrets**: Do not commit personal recordings, copyrighted tracks, `.env`, `target/`, or files inside `storage/`.

## Verification Before Opening a PR

```bash
pnpm format:check
pnpm check:boundaries
pnpm lint
pnpm typecheck
pnpm test:coverage
pnpm build
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo bench --workspace --no-run
```

Update the relevant file under [`docs/`](docs/architecture.md) or [`README.md`](README.md) when behavior or contracts change, and fill out [`.github/PULL_REQUEST_TEMPLATE.md`](.github/PULL_REQUEST_TEMPLATE.md) accurately.
