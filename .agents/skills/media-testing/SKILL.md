---
name: media-testing
description: Generate minimal, deterministic synthetic MP4, MOV, WAV, and PNG/JPEG/WebP test fixtures via FFmpeg or djcs-test-support without committing copyrighted assets.
---

# Skill: Media Testing

- **When to use**: Writing real media tests for import, FFprobe inspection, offset synchronization, audio replacement, or frame verification.
- **Required context**: `.agents/rules/media-pipeline.md`, `.agents/rules/open-source.md`.
- **Prerequisites**: `djcs-test-support` in `[dev-dependencies]` and local `ffmpeg` available.

## Procedure

1. Use synthetic video sources (`testsrc` / `color=c=...`) and distinct sine-wave tones (e.g., `sine=frequency=440` on camera vs `sine=frequency=1000` on master WAV so audio replacement can be verified mathematically).
2. Keep clip durations short (`1.0s`–`3.0s`) and write fixtures only into `tempfile::TempDir` inside tests or untracked scratch dirs.
3. Never commit personal music, copyrighted tracks, or large binary media blobs.

- **Expected outputs**: Fast deterministic fixtures enabling real FFmpeg/FFprobe assertions.
- **Verification**: `cargo test -p djcs-test-support -p djcs-media-ffmpeg`.
- **Failure handling**: Document FFmpeg binary requirement explicitly when running on minimal hosts.
- **Related**: `.agents/skills/media-pipeline/SKILL.md`.
