# Context: Runtime & Data Flow

1. **Initialization**: Tauri `setup()` in `apps/desktop/src-tauri/src/lib.rs` resolves `AppDirectories`, opens `SqliteDatabase` (WAL + SQLx migrations), wires adapters into `AppState`, and runs `recover_interrupted_jobs` + stale `render-*` temp directory cleanup.
2. **React <-> Tauri IPC**:
   - React invokes typed wrappers strictly through `apps/desktop/src/lib/desktop-ipc.ts`.
   - `studioStore.ts` orchestrates async state, error banners (`formatIpcError`), `activeStage`, dirty flags, and toast notifications.
   - Rust `commands/*.rs` validate/delegate to `ApplicationService`, mapping `DomainError` -> `CommandErrorDto`.
3. **Media Import**:
   - Native file dialog or window drag-and-drop provides `sourcePath`.
   - `ApplicationService` checks extension, size limits, and file magic bytes (`djcs_media`), inspects via `FfprobeAdapter`, atomically copies into `<project>/source/`, and persists project JSON metadata in SQLite.
4. **Preview Streaming (`appmedia://`)**:
   - Linux/macOS URLs: `appmedia://localhost/<projectId>/<kind>`; Windows WebView2: `http://appmedia.localhost/<projectId>/<kind>`.
   - `protocol.rs` validates route & project ID, resolves contained path, and serves HTTP `206` Partial Content (`Content-Range`) capped at `4 MiB` chunks for video/audio scrubbing.
5. **Render Pipeline (`djcs-job-system`)**:
   - `start_render` creates queued `RenderJob` + sets project `Rendering`, spawns pipeline task under semaphore concurrency limit.
   - `execute_render_pipeline`: loads theme + track artwork data URIs -> builds SVG overlay (`djcs-templates`) -> rasterizes PNG via `RustImageProcessor` (`temp_dir`) -> spawns FFmpeg (`FfmpegAdapter`) scaling camera into `video_region`, compositing `overlay.png`, dropping camera audio, delaying (`adelay`) or seeking (`-ss`) master WAV, mapping `[outv]` + `[outa]` -> probes output MP4 with FFprobe -> cleans temp dir -> updates SQLite + emits `render://progress`.
