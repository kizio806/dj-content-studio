# Third-Party Licenses & Font Notice

## Project License

- **DJ Content Studio (`1.0.0`)** first-party code is licensed under the **MIT License** ([`LICENSE`](./LICENSE)).

## Rust Direct Dependencies

Direct workspace dependencies in `Cargo.toml` use permissive MIT, Apache-2.0, BSD, ISC, or Zlib-compatible licenses, enforced in CI via `cargo deny check` ([`deny.toml`](./deny.toml)):

- `tauri`, `tauri-build`, `tauri-plugin-dialog`, `tokio`, `tokio-util`, `tracing`, `tracing-subscriber`, `serde`, `serde_json`, `thiserror`, `anyhow`, `uuid`, `chrono`, `sqlx`, `image`, `resvg`, `usvg`, `tempfile`, `async-trait`, `base64`, `directories`: MIT / Apache-2.0
- `quick-xml`, `specta`, `specta-serde`, `specta-typescript`, `tauri-specta`: MIT

## Bundled Font Asset

- [`crates/image-processing/fonts/`](./crates/image-processing/fonts/) (`LiberationSans-Regular.ttf`, `LiberationSans-Bold.ttf`): **SIL Open Font License 1.1** ([`LICENSE-OFL.txt`](./crates/image-processing/fonts/LICENSE-OFL.txt)).

## External Media Tools (User-Provided at Runtime)

- **FFmpeg / FFprobe**: Executed out-of-process from user environment (`PATH` or custom path in Settings) and not bundled inside the repository or release packages. Prebuilt FFmpeg binaries including `libx264` or `--enable-gpl` carry GPL obligations if redistributed; review [`docs/installation.md`](./docs/installation.md) and FFmpeg build license configuration before redistributing FFmpeg binaries.

## Frontend Direct Dependencies

- `react`, `react-dom`, `zustand`, `@tanstack/react-router`, `react-hook-form`, `@hookform/resolvers`, `zod`, `@tauri-apps/api`, `@tauri-apps/plugin-dialog`: MIT / Apache-2.0
- `lucide-react`: ISC
