---
name: media-pipeline
description: Safely modify FFmpeg filtergraphs, FFprobe adapters, audio synchronization timing, or pure-Rust SVG/image composition with real media validation.
---

# Skill: Media Pipeline

- **When to use**: Editing `crates/media-ffmpeg`, `crates/media-ffprobe`, `crates/image-processing`, `crates/synchronization`, `crates/templates`, or `crates/job-system`.
- **Required context**: `.agents/context/runtime-and-data-flow.md`, `.agents/rules/media-pipeline.md`.
- **Prerequisites**: Local `ffmpeg` and `ffprobe` installed and working on `PATH`.

## Procedure

1. Review exact filtergraph stream labels (`[0:v]` camera, `[1:a]` master WAV, `[2:v]` PNG overlay, `[outv]`, `[outa]`) and audio offset rules (`offset_ms > 0` -> `adelay`; `offset_ms < 0` -> `-ss`).
2. Keep argument passing strictly array-based (`os_args`) through `djcs_process_manager`.
3. Verify cancellation tokens and temporary directory cleanup on early abort or failure.
4. Assert BOTH FFprobe structural metadata (`1080×1920`, `30 FPS`, `h264`, `yuv420p`, `aac`, `48000 Hz`, single video + single audio stream) AND real audio/pixel properties on rendered synthetic outputs.

- **Expected outputs**: Deterministic media adapter change with passing real-FFmpeg tests and frame/audio verification.
- **Verification**: `cargo test -p djcs-media-ffprobe -p djcs-media-ffmpeg -p djcs-image-processing -p djcs-job-system`.
- **Failure handling**: Never approve a render pipeline edit based solely on mocked FFmpeg CLI arguments.
- **Related**: `.agents/skills/media-testing/SKILL.md`, `.agents/roles/media-engineer.md`.
