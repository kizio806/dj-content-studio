# Troubleshooting

## FFmpeg or FFprobe Not Found

- **Symptom**: Settings reports `FFmpeg Missing` or rendering fails immediately.
- **Fix**: Install `ffmpeg` (includes `ffprobe`) for your OS per [`docs/installation.md`](installation.md), or enter full executable paths in **Settings -> Media Engine & FFmpeg Paths** and click **Re-check FFmpeg**.

## `Tauri desktop runtime is unavailable` Error on Startup

- **Symptom**: `Cannot read properties of undefined (reading 'invoke')` or empty project load error when opening a browser tab at `http://127.0.0.1:5173`.
- **Fix**: Launch the native desktop window via `pnpm dev` or the compiled binary rather than opening the Vite port in an external web browser.

## File Import or Media Validation Failures

- **Unsupported extension / corrupt stream**: Camera video supports `.mp4` and `.mov` containing valid H.264/video metadata; master audio requires uncompressed `.wav` (`>= 1s`).
- **Permission or missing file error**: Ensure source recordings remain accessible during import; once imported into local workspace storage, original source files are never modified.

## Windows Locked File Overwrite Errors

- **Symptom**: Exporting to or replacing an MP4 currently open in Windows Media Player, Explorer preview, or video editing software fails with access/sharing denied.
- **Fix**: Close applications holding an active lock on the destination file and retry export. DJ Content Studio preserves the existing file intact whenever replacement cannot acquire file access.

## Linux Build Fails Missing WebKitGTK Libraries

- **Symptom**: `pkg-config` errors mentioning `webkit2gtk-4.1`, `javascriptcoregtk`, or `librsvg-2.0`.
- **Fix**: Install Tauri Linux system libraries (`libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf pkg-config` on Debian/Ubuntu, `webkit2gtk-4.1` equivalents on Arch/Fedora).

## macOS Unsigned Binary Gatekeeper Prompt

- **Symptom**: Locally built unsigned app bundle triggers Gatekeeper confirmation when launched outside Xcode/Cargo.
- **Fix**: Run directly from `target/release/` via terminal or configure signing certificates before distributing `.dmg` packages.

## Database Startup Failure

- **Symptom**: SQLite open error on locked or read-only storage root.
- **Fix**: Confirm `DJCS_DATA_DIR` (or default user data directory) is writable, local (not a read-only mount), and no stray hung instance holds an exclusive file lock.
