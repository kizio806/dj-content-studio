# Context: Product Scope & Implemented Capabilities

**Core Purpose**: _"Record once. Create everywhere."_ Convert recorded DJ camera videos (`camera.mp4` / `.mov`) and clean mixer master WAV audio (`master.wav`) locally into vertical `1080×1920` (9:16) 30 FPS H.264/AAC videos ready for TikTok, Instagram Reels, and YouTube Shorts.

## Implemented Functionality (Verified)

- **Project Workspace Management**: Local project creation, listing, retrieval (`create_project`, `list_projects`, `get_project`), initial theme assignment (`default`), modal creation dialog, search/filter Dashboard, and persistence in SQLite.
- **Media Import & Inspection**: Native open dialogs and Tauri window drag-and-drop import copying files atomically into managed storage without touching original user files; metadata inspection via FFprobe.
- **Track Metadata & Read-Only Rekordbox XML**: Two-track metadata editor (`slot 1`, `slot 2`) with Zod form validation, square `440×440 PNG` artwork normalization, and strictly read-only Rekordbox collection XML inspection.
- **Manual Synchronization**: Dual synchronized `<video>` + `<audio>` preview over `appmedia://`, `±120,000 ms` manual offset controls (numeric input, coarse slider, fine nudges, reset), and duration-based timeline alignment bar.
- **Transition Template & Themes**: Live proportional 9:16 preview driven by `TRANSITION_TEMPLATE_SPEC`, external JSON theme presets (`themes/`), and optional brand label override.
- **Rendering, Cancellation, Recovery & Export**: Queued/preparing/processing/validating render pipeline using pure-Rust SVG overlay rasterization + FFmpeg video/audio composition, progress events (`render://progress`), cancellation, startup recovery for interrupted jobs, validated MP4 playback, render job history, and native MP4 export.
- **System Settings**: Custom `ffmpeg` / `ffprobe` executable path overrides, live binary diagnostics, and read-only data directory inspection.

## Planned (Not Yet Implemented)

- Project rename and delete operations.
- Automatic audio/video cross-correlation sync (`AudioSyncEstimator` port only).
- Additional vertical/square templates (`Mashup`, `Moment`) and custom frame rate/export presets.
- Automated social publishing and analytics integrations.

Never expose planned features as working UI actions.
