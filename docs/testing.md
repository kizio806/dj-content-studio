# Testing & Quality Verification

DJ Content Studio validates observable behavior across unit, property, repository, filesystem, real media, desktop E2E, accessibility, benchmark, fuzz, and mutation layers without mocked FFmpeg pipelines.

## Local Developer Gate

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

## Rust Test Layers

- **Domain & Synchronization Properties (`proptest`)**: Exercises UUID/ThemeId/TrackSlot parsing invariants, RFC3339 timestamps, `±120_000 ms` offset bounds (`crates/synchronization`), SVG XML well-formedness (`crates/templates`), and traversal containment (`crates/storage`).
- **Database (`crates/database`)**: Tests SQLite WAL initialization, special-character paths (`#`, `?`, spaces), batched `list_projects`, terminal render job guards, foreign keys, `CHECK` constraints, and atomic `VACUUM INTO` backups.
- **Filesystem Safety (`crates/storage`)**: Verifies path traversal/NUL/symlink-escape rejection and non-destructive backup-swap replacement rollback behavior (including exclusive file-lock and read-only tests on `windows-latest`).
- **Real Media Pipeline (`crates/media-ffprobe`, `crates/media-ffmpeg`, `crates/image-processing`, `crates/job-system`)**:
  - Generates copyright-free synthetic MP4/MOV/WAV/PNG/WebP fixtures in `tempfile::TempDir`.
  - Runs real FFprobe and FFmpeg subprocesses via `crates/process-manager` (testing timeouts, bounded stderr tail truncation, and synchronized render cancellation teardown).
  - Performs Goertzel spectral tone analysis on rendered MP4 PCM streams and decoded `1080×1920` frame-0 PNG checks to prove camera scratch audio is stripped and visual overlays rasterize accurately.
- **Desktop Host Integration (`apps/desktop/src-tauri`)**: Exercises full `AppState` project persistence + restart recovery (`desktop_workflow_e2e`) and `appmedia://` HTTP `206` Range parser behavior.

## Frontend Tests, Accessibility & Mutation Resistance

- **`pnpm test:coverage`**: Runs Vitest + `@testing-library/react` across router workflows, Zustand store transitions, HTML5 sync playback hooks, typed Tauri IPC wrappers, responsive layout checks (`1440×900`, `1280×800`, `1024×700`), and `axe-core` WCAG accessibility scans. Strictly enforces **95%** minimum coverage across statements, branches, functions, and lines (`apps/desktop/vitest.config.ts`). Note: `axe-core` disables `color-contrast` under `jsdom` because `jsdom` does not compute rendered CSS pixel colors.
- **`pnpm test:mutation && rm -rf .stryker-tmp`**: Runs StrykerJS across `utils.ts`, `desktop-ipc.ts`, `studioStore.ts`, and `useAudioVideoSync.ts` enforcing `thresholds.break: 80` (`stryker.config.mjs`).

## Fuzz Targets, Benchmarks & Native Desktop E2E

- **Fuzzing (`fuzz/`)**: `libFuzzer` harnesses exist for `rekordbox_xml`, `svg_safety`, `safe_path`, and `theme_config`. Running `cargo +nightly fuzz run <target>` requires a nightly Rust toolchain and `cargo-fuzz`.
- **Benchmarks (`cargo bench --workspace`)**: Criterion benchmarks cover `sqlite_list_100_projects` (`crates/database`) and `template_bench` (`crates/templates`).
- **Native WebDriver E2E (`e2e-desktop/`)**: Runs `tauri-driver` + `WebKitWebDriver` + `xvfb-run` against the compiled desktop executable on Linux CI (`desktop-webdriver-e2e`).

## Continuous Integration

[`.github/workflows/ci.yml`](../.github/workflows/ci.yml), [`security.yml`](../.github/workflows/security.yml), [`codeql.yml`](../.github/workflows/codeql.yml), [`dependency-review.yml`](../.github/workflows/dependency-review.yml), and [`mutation.yml`](../.github/workflows/mutation.yml) automate `cargo-llvm-cov`, multi-OS compilation/tests (`ubuntu-latest`, `windows-latest`, `macos-latest`), `cargo-audit`, `cargo-deny`, Gitleaks, CodeQL, OSV-Scanner, Codecov, SonarCloud, and weekly `cargo-mutants` / StrykerJS checks. Local hosts missing `cargo-llvm-cov`, `cargo-mutants`, `cargo-audit`, `cargo-deny`, or `tauri-driver` rely on CI for those checks.
