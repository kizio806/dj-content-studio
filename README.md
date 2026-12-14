# DJ Content Studio

**Open-source, local-first desktop toolkit for automated DJ video production.**

_Record once. Create everywhere._

DJ Content Studio (`1.0.0`) combines phone camera DJ performance recordings (`.mp4` / `.mov`) and clean mixer/Rekordbox master audio (`.wav`) into rendered `1080×1920` 30 FPS H.264/AAC videos for TikTok, Instagram Reels, and YouTube Shorts — running natively as a **Tauri 2 + Rust** desktop application with local SQLite persistence and offline FFmpeg processing.

---

## Key Capabilities

- **Local-First Desktop Architecture (`Tauri 2` + `Rust`)**: Rust backend owns project aggregates, SQLite WAL persistence, managed file storage, Tokio render scheduling, FFprobe/FFmpeg execution, and pure-Rust PNG/SVG composition (`image` + `resvg`).
- **Modern Presentation UI (`React 19` + `TypeScript Strict`)**: Dark graphite studio workspace with TanStack Router navigation, React Hook Form + Zod validation, Zustand store state, and HTTP `206` Range `appmedia://` preview playback.
- **Immutable Media Ingestion**: FFprobe validation copies source camera videos and master WAV files safely into isolated per-project storage without touching originals.
- **Track Titles, Covers & Project Folders**: Two-track cover/title editor (`440×440` PNG cards overlaid at the top of full-frame `1080×1920` video), unique project names, folder organization, and strictly read-only Rekordbox XML lookup.
- **Interactive Manual Audio Sync**: Dual-stream synchronized preview playback, timeline scrub, and `±10 ms` / `±100 ms` nudge controls within `±120,000 ms`.
- **Configurable Overlay Palettes**: External JSON theme packs under [`themes/`](themes/) (`default` out of the box), leaving rendered videos clean and free of hardcoded brand banners.
- **Validated Render & Export**: Strips scratch camera audio cleanly, applies synced master WAV + SIL OFL Liberation Sans SVG overlay, supports cancellation and crash recovery, validates rendered MP4 containers via FFprobe, and exports via native Save dialog.

---

## Screenshots

_Application screenshots will be added once captured across finalized Linux, Windows, and macOS desktop builds._

---

## Supported Platforms & Installation

| Platform                       | Verification Status                                                        | System Requirements                      |
| ------------------------------ | -------------------------------------------------------------------------- | ---------------------------------------- |
| **Linux (`x86_64`)**           | Locally verified (`cargo test`, real FFmpeg renders, `--no-bundle` binary) | `webkit2gtk-4.1`, `ffmpeg`, `ffprobe`    |
| **Windows (`x86_64`)**         | Automated via GitHub Actions CI (`windows-latest`)                         | Windows 11 WebView2, `ffmpeg`, `ffprobe` |
| **macOS (`ARM64` / `x86_64`)** | Automated via GitHub Actions CI (`macos-latest`)                           | Xcode CLT, `ffmpeg`, `ffprobe`           |

See [`docs/installation.md`](docs/installation.md) for OS prerequisites and build instructions.

---

## Quick Start

```bash
# Install frontend build/test dependencies
pnpm install --frozen-lockfile

# Launch the native desktop application in development mode
pnpm dev

# Compile the standalone desktop binary
pnpm --filter @dj-content-studio/desktop exec tauri build --no-bundle
```

### Standard Workflow

1. **Create or open a project** from the Dashboard and pick a visual theme under `themes/`.
2. **Import media** (`.mp4`/`.mov` camera clip and `.wav` master audio).
3. **Configure tracks & artwork** manually or read-only from exported Rekordbox XML.
4. **Synchronize audio** using dual playback preview and millisecond nudges.
5. **Render & Export** a FFprobe-validated `1080×1920` MP4 locally.

---

## Documentation

- [`docs/architecture.md`](docs/architecture.md) — Crate topology, hexagonal boundaries, database, job system, and media pipeline
- [`docs/development.md`](docs/development.md) — Toolchains, IPC contract generation (`pnpm contracts:export`), and local workflow
- [`docs/installation.md`](docs/installation.md) — Platform prerequisites, FFmpeg licensing notes, and binary builds
- [`docs/testing.md`](docs/testing.md) — Rust, Vitest (`>= 95%`), StrykerJS, `proptest`, Criterion, fuzzing, and CI suites
- [`docs/troubleshooting.md`](docs/troubleshooting.md) — Common runtime, WebView, FFmpeg, and file-lock fixes

---

## Security, Contributing & License

- **Security**: Minimum Tauri 2 capabilities (`core:default`, `dialog:allow-open`, `dialog:allow-save`), canonical path/symlink containment (`resolve_safe_path`), array-only FFmpeg subprocesses, immutable source files, and read-only Rekordbox parsing. See [`SECURITY.md`](SECURITY.md).
- **Contributing**: Read [`CONTRIBUTING.md`](CONTRIBUTING.md) and [`AGENTS.md`](AGENTS.md) before opening pull requests.
- **License**: **MIT License** ([`LICENSE`](LICENSE)). Bundled fonts (`crates/image-processing/fonts/`) use SIL Open Font License 1.1; see [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md) for third-party notices and FFmpeg distribution guidance.
