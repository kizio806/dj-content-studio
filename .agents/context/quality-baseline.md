# Context: Quality Gates & Configuration

Verification commands, active thresholds, and CI enforcement targets for **DJ Content Studio (`1.0.0`)**:

- **Frontend (`apps/desktop`)**:
  - `pnpm format:check`: Prettier formatting verification across source, scripts, `.github`, `docs`, `.agents`, and `README.md`.
  - `pnpm check:boundaries`: Executes `node --test scripts/check-boundaries.test.mjs` and validates Rust crate DAG isolation (`cargo metadata` / TOML fallback), `@tauri-apps/*` IPC isolation, and `1.0.0` version parity across manifests.
  - `pnpm lint`: ESLint strict check (`eslint apps/desktop/src`).
  - `pnpm typecheck`: TypeScript strict check (`tsc -p tsconfig.json --noEmit`).
  - `pnpm test:coverage`: Vitest + `@vitest/coverage-v8` enforcing `>= 95%` Statements, Branches, Functions, and Lines, including `axe-core` accessibility scans.
  - `pnpm test:mutation && rm -rf .stryker-tmp`: StrykerJS enforcing `thresholds.break: 80` across `desktop-ipc.ts`, `utils.ts`, `studioStore.ts`, and `useAudioVideoSync.ts`.
  - `pnpm build`: Production Vite frontend bundle.
- **Rust Workspace (`19` crates)**:
  - `cargo fmt --all -- --check`: Workspace Rustfmt check.
  - `cargo clippy --workspace --all-targets --all-features -- -D warnings`: Zero-warning Clippy enforcement (`unsafe_code = "forbid"`).
  - `cargo test --workspace`: Unit, `proptest`, Specta freshness (`djcs-contracts`), SQLite repository, filesystem security, process-manager, real FFmpeg/FFprobe render, and desktop workflow tests.
  - `cargo bench --workspace --no-run`: Criterion benchmark compilation verification (`djcs-database`, `djcs-templates`).
  - **CI-Enforced Rust & Desktop Checks**: `cargo llvm-cov --workspace`, `cargo mutants`, `cargo audit`, `cargo deny check`, Gitleaks, CodeQL, OSV-Scanner, Linux `xvfb-run` `tauri-driver` WebDriver smoke (`e2e-desktop/`), and Windows/macOS `desktop-matrix` builds.
- **Packaging**:
  - `pnpm --filter @dj-content-studio/desktop exec tauri build --no-bundle`: Native Tauri release binary build (`target/release/djcs-desktop`).
