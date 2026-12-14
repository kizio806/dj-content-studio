# 🎧 DJ Content Studio

[![CI](https://github.com/kizio806/dj-content-studio/actions/workflows/ci.yml/badge.svg)](https://github.com/kizio806/dj-content-studio/actions/workflows/ci.yml)
[![Security & Supply Chain Checks](https://github.com/kizio806/dj-content-studio/actions/workflows/security.yml/badge.svg)](https://github.com/kizio806/dj-content-studio/actions/workflows/security.yml)
[![CodeQL](https://github.com/kizio806/dj-content-studio/actions/workflows/codeql.yml/badge.svg)](https://github.com/kizio806/dj-content-studio/actions/workflows/codeql.yml)
[![Codecov](https://codecov.io/gh/kizio806/dj-content-studio/graph/badge.svg)](https://codecov.io/gh/kizio806/dj-content-studio)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-Stable-orange?logo=rust)](Cargo.toml)
[![Tauri 2](https://img.shields.io/badge/Tauri-2.x-24C8D8?logo=tauri&logoColor=white)](apps/desktop/src-tauri/tauri.conf.json)
[![React 19](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black)](apps/desktop/package.json)
[![TypeScript](https://img.shields.io/badge/TypeScript-Strict-3178C6?logo=typescript&logoColor=white)](apps/desktop/tsconfig.json)
[![Platform](https://img.shields.io/badge/Platform-Linux%20%7C%20Windows%20%7C%20macOS-lightgrey)](.github/workflows/ci.yml)

**DJ Content Studio** (`1.0.0`) is an open-source, local-first desktop application for automated DJ video production. It combines phone camera DJ performance recordings (`.mp4` / `.mov`) with clean mixer or Rekordbox master audio (`.wav`) into FFprobe-validated `1080×1920` 30 FPS H.264/AAC vertical videos ready for TikTok, Instagram Reels, and YouTube Shorts.

_Record once. Create everywhere._

---

## 📖 Table of Contents

- [Features](#-features)
- [Architectural Highlights](#️-architectural-highlights)
- [Supported Platforms & Prerequisites](#️-supported-platforms--prerequisites)
- [Quick Start](#-quick-start)
- [Testing, Quality & Security](#-testing-quality--security)
- [Documentation](#-documentation)
- [License & Third-Party Notices](#-license--third-party-notices)

---

## ✨ Features

- 🎬 **Automated 1080×1920 Render Pipeline:** Strips scratch camera microphone audio, applies millisecond-accurate master WAV synchronization, composites SVG/PNG track overlays (`resvg` + `image`), and encodes MP4 (`H.264` + `AAC`) via `ffmpeg`.
- 🎛️ **Interactive Audio/Video Synchronization:** Dual-stream `appmedia://` HTTP `206` Range playback with waveform/timeline scrubbing and `±10 ms` / `±100 ms` nudge controls within `±120,000 ms` (preserving confirmed `0 ms` sync).
- 🖼️ **Track Titles, Artwork & Themes:** Two-track `440×440` PNG cover/title editor with external JSON theme palettes under [`themes/`](themes/) and embedded SIL OFL Liberation Sans typography.
- 📀 **Read-Only Rekordbox Integration:** Structural `quick-xml` Rekordbox XML parser with `File::take` size bounds—strictly read-only, never mutating external DJ libraries.
- 💾 **Immutable Ingestion & Crash Recovery:** Source recordings are copied atomically into per-project managed storage without modifying originals; SQLite WAL persistence reconciles interrupted jobs and cleans stale temp directories on startup and bounded graceful shutdown.
- 🖥️ **Modern Desktop UI:** React 19 + TypeScript Strict + TanStack Router + Zustand + React Hook Form + Zod, with keyboard-accessible dialogs and focus management.

---

## 🏛️ Architectural Highlights

DJ Content Studio enforces strict **Hexagonal Architecture (Ports and Adapters)** across a **19-member Cargo workspace** and a thin **React 19 + Tauri 2** presentation shell:

```mermaid
flowchart TD
    subgraph UI ["apps/desktop (React 19 + TypeScript Strict)"]
        Views["Dashboard, 5-Stage Studio, Settings"]
        IPC["desktop-ipc.ts + Specta contracts.generated.ts"]
    end

    subgraph Tauri ["apps/desktop/src-tauri (Tauri 2 Host)"]
        Commands["IPC Commands, appmedia:// Range Protocol, Lifecycle"]
    end

    subgraph App ["crates/application & crates/job-system"]
        Services["ApplicationService, Ports, RenderPipeline, LocalRenderScheduler"]
    end

    subgraph Domain ["Pure Domain Kernel (Zero IO / Zero Tauri / Zero SQLx)"]
        Core["domain, projects, synchronization, media, templates, assets, rendering, rekordbox, contracts"]
    end

    subgraph Infra ["Infrastructure Adapters"]
        Storage["database (SQLite WAL), storage (resolve_safe_path)"]
        Media["process-manager, media-ffmpeg, media-ffprobe, image-processing"]
    end

    Views --> IPC --> Commands --> Services
    Services --> Core
    Infra -. implements .-> Services
```

- **Backend owns all domain & persistence state:** Frontend never mutates SQLite, spawns processes, or touches raw filesystem paths directly; `@tauri-apps/*` is isolated to `apps/desktop/src/lib/desktop-ipc.ts`.
- **Single source of truth for IPC types:** Wire DTOs in `crates/contracts` generate `apps/desktop/src/bindings/contracts.generated.ts` via `specta` (`pnpm contracts:export`), verified by CI freshness tests.
- **Automated boundary enforcement:** `pnpm check:boundaries` validates Cargo workspace dependency direction and frontend import isolation.

---

## 🖥️ Supported Platforms & Prerequisites

| Platform                       | CI Verification Status                                             | System Requirements                      |
| ------------------------------ | ------------------------------------------------------------------ | ---------------------------------------- |
| **Linux (`x86_64`)**           | Verified in GitHub Actions CI + WebDriver E2E + Release dry-run    | `webkit2gtk-4.1`, `ffmpeg`, `ffprobe`    |
| **Windows (`x86_64`)**         | Verified in GitHub Actions CI (`windows-latest`) + Release dry-run | Windows 11 WebView2, `ffmpeg`, `ffprobe` |
| **macOS (`ARM64` / `x86_64`)** | Verified in GitHub Actions CI (`macos-latest`) + Release dry-run   | Xcode CLT, `ffmpeg`, `ffprobe`           |

See [`docs/installation.md`](docs/installation.md) for full OS package lists and native toolchain setup.

---

## 🚀 Quick Start

```bash
# 1. Install frontend dependencies with lockfile verification
pnpm install --frozen-lockfile

# 2. Launch the Tauri 2 desktop application in development mode
pnpm dev

# 3. Compile the standalone desktop binary
pnpm --filter @dj-content-studio/desktop exec tauri build --no-bundle
```

### Standard 5-Stage Studio Workflow

1. **Create or open a project** from the Dashboard and select a theme under `themes/`.
2. **Stage 1 — Media Import:** Import phone camera video (`.mp4`/`.mov`) and master audio (`.wav`).
3. **Stage 2 — Track Editor:** Configure track titles, artists, and `440×440` artwork manually or from read-only Rekordbox XML.
4. **Stage 3 — Template:** Select the overlay template and preview composition.
5. **Stage 4 — Synchronization:** Align camera and master audio using dual playback and millisecond nudges.
6. **Stage 5 — Render & Export:** Render a FFprobe-validated `1080×1920` MP4 locally and export via native Save dialog.

---

## 🧪 Testing, Quality & Security

```bash
# Frontend quality & >= 95% coverage gates
pnpm format:check && pnpm check:boundaries && pnpm lint && pnpm typecheck && pnpm test:coverage

# Rust formatting, strict Clippy, unit/property/integration tests & Criterion compile
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked

# Native Linux WebDriver desktop E2E (with standalone locked e2e-desktop manifest)
pnpm --dir e2e-desktop --ignore-workspace install --frozen-lockfile --ignore-scripts
xvfb-run -a pnpm --dir e2e-desktop --ignore-workspace test
```

- **Security Controls:** Least-privilege Tauri 2 capabilities (`core:default`, `dialog:allow-open`, `dialog:allow-save`), canonical path/symlink containment (`resolve_safe_path`), `quick-xml` SVG & Rekordbox structural allowlists, and argument-array-only subprocess execution (`crates/process-manager`).
- **Continuous Supply-Chain Checks:** Automated `cargo-audit`, `cargo-deny`, `OSV-Scanner`, `Gitleaks`, `pnpm audit --audit-level=high`, and `CodeQL` in GitHub Actions.

---

## 📚 Documentation

- [`docs/architecture.md`](docs/architecture.md) — Crate topology, hexagonal boundaries, SQLite schema, job scheduler, and media pipeline
- [`docs/development.md`](docs/development.md) — Toolchains, Specta contract export (`pnpm contracts:export`), and contributor workflow
- [`docs/installation.md`](docs/installation.md) — Linux, Windows, and macOS prerequisites and packaging
- [`docs/testing.md`](docs/testing.md) — Rust, Vitest (`>= 95%`), StrykerJS, `proptest`, Criterion, `cargo-fuzz`, and WebdriverIO E2E
- [`docs/troubleshooting.md`](docs/troubleshooting.md) — Runtime, WebView, FFmpeg, and file-lock diagnostics
- [`docs/engineering/REMEDIATION.md`](docs/engineering/REMEDIATION.md) — Complete engineering remediation & CI verification ledger

---

## 📄 License & Third-Party Notices

- **License:** **MIT License** ([`LICENSE`](LICENSE)).
- **Third-Party Notices:** Bundled Liberation Sans fonts (`crates/image-processing/fonts/`) use SIL Open Font License 1.1; see [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md) for dependency notices and FFmpeg distribution guidance.
- **Security & Contributing:** See [`SECURITY.md`](SECURITY.md) and [`CONTRIBUTING.md`](CONTRIBUTING.md).
