# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Governance and release-readiness files (`CHANGELOG.md`, `SUPPORT.md`, `.github/CODEOWNERS`).

## [1.0.0] - Pending Release

### Added
- Local-first Tauri 2 + React 19 desktop application for automated `1080×1920` 30 FPS H.264/AAC DJ video rendering.
- 19-crate Rust workspace enforcing hexagonal architecture boundaries (`scripts/check-boundaries.mjs`).
- Dual-stream `appmedia://` HTTP `206` Range playback with millisecond audio/video synchronization (`±120,000 ms`).
- Two-track `440×440` PNG artwork/title overlays with SVG/PNG rendering (`resvg` + `image`), JSON themes (`themes/`), and bundled Liberation Sans fonts.
- Read-only Rekordbox XML parser (`crates/rekordbox`) using `quick-xml` with bounded file reads.
- SQLite WAL persistence (`crates/database`) with crash-safe job reconciliation and atomic file ingestion (`crates/storage`).
- Automated CI, security (`cargo-audit`, `cargo-deny`, `OSV-Scanner`, `Gitleaks`, `CodeQL`), and WebdriverIO desktop E2E workflows.
