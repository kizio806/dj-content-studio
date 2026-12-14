# Rule: Tauri & Desktop Security Boundaries

- **Scope**: `apps/desktop/src-tauri/{tauri.conf.json,capabilities/,src/}`, `crates/storage/`, `crates/process-manager/`, `crates/rekordbox/`, `crates/assets/`.
- **Required**: Keep Tauri permissions minimal (`core:default`, `dialog:allow-open`, `dialog:allow-save`); validate every managed relative path via `resolve_safe_path`; execute subprocesses strictly via `tokio::process::Command::new` argument arrays; validate `appmedia://` project UUID + managed asset kind; sanitize SVG/XML inputs (`validate_safe_svg`, 50 MiB XML cap, read-only Rekordbox inspection).
- **Prohibited**: Enabling `shell`, broad `fs:allow-*`, or remote fetch plugins; `sh -c`/`cmd /C` shell interpolation; uncontained path joins; writing to Rekordbox XML/databases; exposing `devtools` or test-only IPC commands in release builds.
- **Rationale**: External media files, project metadata, and Rekordbox XML are untrusted inputs that could otherwise traverse directories or spawn arbitrary processes.
- **Verification**: Storage containment & `protocol.rs` security tests, `cargo test --workspace`, and CI security scans (`cargo audit`, `cargo deny check`, `gitleaks`, `osv-scanner`).
