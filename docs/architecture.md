# Architecture

**DJ Content Studio** is a local-first desktop application built as a **Rust + Tauri 2 modular monolith** paired with a **React 19 + TypeScript Strict** presentation UI (`apps/desktop/src`). The application runs completely offline with local SQLite persistence and external FFmpeg/FFprobe binaries; no Node.js server or remote backend runs at runtime.

```text
React 19 UI (apps/desktop/src)
  └─▶ Typed IPC Wrapper (desktop-ipc.ts + Specta contracts)
        └─▶ Tauri 2 Host (apps/desktop/src-tauri)
              └─▶ Application Use Cases (crates/application)
                    ├─▶ Domain Contexts (domain, projects, media, sync, templates, assets, rendering, rekordbox)
                    └─▶ Infrastructure Adapters (database, storage, process-manager, media-ffprobe, media-ffmpeg, image-processing, job-system)
```

## Layering & Crate Responsibilities

1. **Domain Kernel (`crates/domain`)**: Core strongly typed identifiers (`ProjectId`, `RenderJobId`, `ThemeId`, `TrackSlot`), `Timestamp`, `DomainError`, and `DomainErrorCode`. Depends on no database, UI, or desktop crates.
2. **Wire Contracts (`crates/contracts`)**: Specta-annotated `*Dto` types (`camelCase` JSON) and the `export_contracts` generator binary exporting `apps/desktop/src/bindings/contracts.generated.ts`.
3. **Bounded Domain Contexts**:
   - `crates/projects`: `Project` lifecycle aggregate, validation rules, and `ProjectRepository` port.
   - `crates/media`: MP4/MOV/WAV validation, size bounds, and `MediaInspector` port.
   - `crates/synchronization`: Audio offset bounds (`-120_000..=120_000` ms) and deterministic timing translation (`adelay` vs `-ss`).
   - `crates/templates`: `TRANSITION_TEMPLATE_SPEC` (`1080×1920`, `30 FPS`, full-frame video with transparent `220px` top dual-cover/title-only overlay), external theme schema, XML escaping, and SVG layout builder.
   - `crates/assets`: Artwork dimension/size constraints, `ImageProcessor` port, and static SVG safety validation.
   - `crates/rendering`: `RenderJob` state machine, export settings validation, `RenderJobRepository`, and `VideoRenderer` port.
   - `crates/rekordbox`: Strictly read-only `quick-xml` parser bounded to `50 MiB`.
4. **Application Layer (`crates/application`)**: `ApplicationService` orchestrating project lifecycle, media import, metadata/artwork updates, synchronization, render scheduling, export, and settings purely against async trait ports.
5. **Infrastructure Adapters**:
   - `crates/storage`: Platform directories (`AppDirectories`), traversal/symlink containment (`resolve_safe_path`), atomic file copies, non-destructive Windows/Unix replacement (`replace_file_safely`), and external JSON theme loading (`themes/`).
   - `crates/database`: `SqliteDatabase` (SQLx SQLite WAL pool, `foreign_keys = ON`, `busy_timeout = 5s`, `0001_initial_schema.sql`), batched project/track queries, terminal-guarded job updates, and `VACUUM INTO` backups.
   - `crates/process-manager`: Array-only `tokio::process::Command` runner (`kill_on_drop(true)`), `CREATE_NO_WINDOW` on Windows, timeout enforcement, bounded stdout/stderr tail capture, and binary discovery.
   - `crates/media-ffprobe`: Typed FFprobe JSON inspector implementing `MediaInspector`.
   - `crates/media-ffmpeg`: FFmpeg transition compositor implementing `VideoRenderer` (strips camera scratch audio, maps master WAV + rasterized PNG header).
   - `crates/image-processing`: Pure-Rust `image` resizing (`440×440 PNG`) and `resvg`/`usvg` SVG rasterization using bundled SIL OFL Liberation Sans fonts.
   - `crates/job-system`: Tokio `LocalRenderScheduler` with semaphore concurrency control, cancellation completion synchronization, temp directory cleanup, and startup interrupted-job recovery.
   - `crates/test-support`: Deterministic synthetic FFmpeg fixture helpers (`[dev-dependencies]` only).

## Desktop Host & Presentation Boundary

- **Thin Tauri Host (`apps/desktop/src-tauri`)**: Owns `AppState` composition, minimal `capabilities/default.json` (`core:default`, `dialog:allow-open`, `dialog:allow-save`), `#[tauri::command]` transport handlers (`commands/*.rs`), and the `appmedia://` (`http://appmedia.localhost` on Windows) HTTP `206` Range streaming responder (`protocol.rs`).
- **Presentation (`apps/desktop/src`)**: React 19, TypeScript Strict, Vite, Tailwind CSS, TanStack Router, React Hook Form + Zod, and Zustand (`studioStore.ts`). All Tauri imports remain strictly isolated in `apps/desktop/src/lib/desktop-ipc.ts`.

## Core Execution Flow

1. Startup resolves `AppDirectories`, opens SQLite WAL, runs `recover_interrupted_jobs`, and purges orphaned `render-*` temp folders.
2. Importing camera MP4/MOV or master WAV copies files atomically into isolated per-project storage (originals stay untouched) and records FFprobe metadata.
3. Render jobs rasterize the SVG overlay with bundled Liberation Sans, invoke FFmpeg with `-filter_complex` + offset timing (`adelay` / `-ss`), stream progress events (`render://progress`), validate output containers via FFprobe, and commit completion cleanly in SQLite.
