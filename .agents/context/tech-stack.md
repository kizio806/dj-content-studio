# Context: Technology Stack

Verified directly against root `Cargo.toml`, `apps/desktop/package.json`, and local toolchain:

- **Desktop Host**: Tauri `2.13.0` + `tauri-plugin-dialog` `2.9.0`
- **Rust Workspace**: Rust stable (MSRV `1.85`; local `rustc 1.98.1`, Edition `2021`, `unsafe_code = "forbid"`)
  - Async & Concurrency: `tokio` `1.54.1`, `tokio-util` `0.7.20`, `async-trait` `0.1.92`
  - Errors & Tracing: `thiserror` `2.0.21`, `anyhow` `1.0.105`, `tracing` `0.1.44`, `tracing-subscriber` `0.3.23`
  - Serialization & Contracts: `serde` `1.0.230`, `serde_json` `1.0.157`, `specta` `=2.0.0-rc.29`, `tauri-specta` `2.0.0-rc.30`
  - Persistence: `sqlx` `0.8.6` (`sqlite`, WAL, runtime-tokio)
  - Media & XML: external `ffmpeg` / `ffprobe` CLI binaries (local `n9.0.1`), `image` `0.25.10`, `resvg`/`usvg` `0.51.0`, `quick-xml` `0.42.0`, `base64` `0.23.1`
  - IDs & Time: `uuid` `1.29.3`, `chrono` `0.4.46`, `directories` `6.0.0`
- **Frontend (`apps/desktop`)**: Build-time only (`Node >= 20`, `pnpm 11.26.0`; no Node server shipped in production; authoritative versions in `package.json` and `apps/desktop/package.json`)
  - UI: React 19, TypeScript (`strict: true`), Vite, Tailwind CSS, `lucide-react`
  - Routing & State: `@tanstack/react-router`, `zustand`, `react-hook-form`, `@hookform/resolvers`, `zod`
- **Testing Tooling**:
  - Rust: `cargo test`, `clippy`, `rustfmt`, `proptest` (property tests), `criterion` (benchmarks), CI `cargo-llvm-cov` / `cargo-mutants`
  - Frontend: Vitest + React Testing Library + `jest-dom` + `axe-core`, StrykerJS, WebdriverIO (`e2e-desktop/`)
