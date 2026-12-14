# Rule: Media Pipeline & Rendering Integrity

- **Scope**: `crates/{media,synchronization,templates,assets,rendering,media-ffprobe,media-ffmpeg,image-processing,test-support}/`.
- **Required**: Preserve source files (`camera.*`, `master.wav`) immutably in read-only source access; verify imported media headers (extension, size bounds, magic bytes) + FFprobe metadata before committing; compose SVG overlays (`[outv]`) and replace camera audio with aligned master WAV audio (`[outa]`, applying `adelay` for positive offset and `-ss` for negative offset); rasterize overlays into isolated temp directories and probe final MP4s before promoting output.
- **Prohibited**: Modifying original recordings, keeping camera audio in final rendered output, trusting exit code 0 without FFprobe inspection, or mocking FFmpeg/FFprobe in pipeline integration verification.
- **Rationale**: Silent audio desync, left-over room microphone audio, or corrupted renders destroy the core user value of the toolkit.
- **Verification**: Real FFmpeg/FFprobe test suites in `djcs-media-ffprobe`, `djcs-media-ffmpeg`, `djcs-image-processing`, and `djcs-job-system`.
