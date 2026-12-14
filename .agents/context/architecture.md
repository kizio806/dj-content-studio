# Context: Architecture Overview

DJ Content Studio is a **local-first Rust + Tauri 2 modular monolith** arranged with hexagonal ports and adapters across a 19-member Cargo workspace plus a React presentation app (`apps/desktop/src/`).

## Crate Layers

1. **Kernel (`crates/domain`)**: Core IDs (`ProjectId`, `RenderJobId`, `ThemeId`, `TrackSlot`), `Timestamp`, `DomainError` / `DomainErrorCode`. Zero dependencies on frameworks, DB, or OS APIs.
2. **Wire Contracts (`crates/contracts`)**: Specta-annotated `*Dto` structs (`camelCase` TS serialization) and the `export_contracts` generator binary writing `apps/desktop/src/bindings/contracts.generated.ts`.
3. **Bounded Domain Contexts**:
   - `crates/projects`: `Project` aggregate, validation, `ProjectRepository` port.
   - `crates/media`: camera MP4/MOV & master WAV validation rules, magic-byte header verification, `MediaInspector` port.
   - `crates/synchronization`: manual sync bounds (`-120_000..=120_000` ms), `AudioSyncTiming` (`adelay` vs `-ss`), planned `AudioSyncEstimator` trait.
   - `crates/templates`: `TRANSITION_TEMPLATE_SPEC` (`1080×1920`, `30 FPS`, `460px` header, `220px` artwork), `ThemeConfig`, XML escaping, SVG overlay generator.
   - `crates/assets`: SVG safety validator (`validate_safe_svg`), artwork limits (`MAX_INPUT_IMAGE_DIMENSION = 8192`), `ImageProcessor` port.
   - `crates/rendering`: `RenderJob` state machine, `RenderExportSettings`, `RenderJobRepository` and `VideoRenderer` ports.
   - `crates/rekordbox`: strictly read-only `quick-xml` parser (`MAX_REKORDBOX_XML_BYTES = 50 MiB`).
4. **Application Layer (`crates/application`)**: `ApplicationService` orchestrating domain entities and async trait ports across projects, media, tracks/templates, rendering, and system settings.
5. **Infrastructure Adapters**:
   - `crates/storage`: `AppDirectories`, path-traversal/symlink-safe `resolve_safe_path`, atomic copy helpers, `ThemeRepository` loader.
   - `crates/database`: `SqliteDatabase` (SQLx SQLite WAL pool, embedded migrations, backup via `VACUUM INTO`).
   - `crates/process-manager`: safe `tokio::process::Command` executor with timeout, cancellation, bounded stdout/stderr, and binary discovery.
   - `crates/media-ffprobe`: FFprobe JSON adapter implementing `MediaInspector`.
   - `crates/media-ffmpeg`: FFmpeg transition compositor implementing `VideoRenderer` (`[outv]` / `[outa]`, camera audio stripped).
   - `crates/image-processing`: `image` artwork resizer (`440×440 PNG`) and `resvg`/`usvg` rasterizer with bundled Liberation Sans OFL fonts.
   - `crates/job-system`: Tokio `LocalRenderScheduler`, pipeline execution, temp dir cleanup, startup interrupted-job recovery.
   - `crates/test-support`: Synthetic FFmpeg MP4/WAV fixture generators (`dev-dependencies` only).
6. **Desktop Host & Frontend (`apps/desktop`)**:
   - `apps/desktop/src-tauri`: Tauri 2 `AppState`, command handlers (`commands/*.rs`), `appmedia://` HTTP Range protocol (`protocol.rs`), minimal `capabilities/default.json`.
   - `apps/desktop/src`: React 19 + TypeScript Strict + Vite + Zustand + TanStack Router + Tailwind CSS presentation layer.
