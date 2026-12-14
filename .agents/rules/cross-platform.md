# Rule: Cross-Platform Support (Windows, macOS, Linux)

- **Scope**: Storage paths, process discovery, SQLite paths, custom `appmedia://` URLs, CI matrix workflows.
- **Required**: Construct filesystem paths using `Path`/`PathBuf` (never hardcoded `/` or `\` separators); open SQLite with `.filename(db_path)`; use `http://appmedia.localhost` on Windows WebView2 and `appmedia://localhost` on Linux/macOS; test cross-platform builds across `ubuntu-latest`, `windows-latest`, and `macos-latest` in CI.
- **Prohibited**: Claiming Windows or macOS runtime/installer checks passed when executed only on Linux, relying on `tauri-driver` on macOS (unsupported upstream), or assuming system PATH alone is populated in GUI `.app`/`.exe` bundles.
- **Rationale**: Desktop audio/video creators run predominantly on Windows 11, macOS, and Linux with differing WebView and filesystem semantics.
- **Verification**: Local Linux build + GitHub Actions OS matrix results.
