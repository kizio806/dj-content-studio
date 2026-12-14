# Rule: Integration & Desktop E2E Testing

- **Scope**: `crates/*/tests/`, `apps/desktop/src-tauri/tests/`, `apps/desktop/src/app/App.test.tsx`, `e2e-desktop/`.
- **Required**: Separate renderer browser tests from Rust integration tests and native compiled-binary WebDriver tests (`e2e-desktop/`). Fail E2E specs explicitly if expected UI controls (`New Project`, `CreateProjectDialog`, etc.) are missing instead of skipping conditionally.
- **Prohibited**: Treating mocked jsdom tests as proof of real FFmpeg rendering or Tauri IPC, leaving stale conditional selectors that silently skip test steps, or registering test-only IPC bypasses in production binaries.
- **Rationale**: Prevents regressions at real OS, IPC, protocol, and WebView integration boundaries.
- **Verification**: `cargo test --workspace`, `pnpm test:coverage`, and Linux headless WebDriver smoke runs (`e2e-desktop/wdio.conf.mjs` on CI).
