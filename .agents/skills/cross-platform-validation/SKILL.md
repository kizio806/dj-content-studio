---
name: cross-platform-validation
description: Validate Windows, macOS, and Linux compatibility across paths, SQLite options, WebView schemes, binary lookup, and CI matrices.
---

# Skill: Cross-Platform Validation

- **When to use**: Changing storage paths, process spawning, `appmedia://` URLs, Tauri bundling config, or CI matrix jobs.
- **Required context**: `.agents/context/platforms.md`, `.agents/rules/cross-platform.md`.
- **Prerequisites**: Understanding local host OS vs target runner OS.

## Procedure

1. Check filesystem paths for spaces, Unicode, `#`/`?`, CRLF handling, and platform rename/locking behavior.
2. Verify SQLite connects via `.filename(db_path)`, never string-formatted URI concatenation.
3. Verify `appmedia://localhost` vs `http://appmedia.localhost` URL mapping in `desktop-ipc.ts` + `protocol.rs`.
4. Confirm `.github/workflows/ci.yml` covers `ubuntu-latest`, `windows-latest`, and `macos-latest`.

- **Expected outputs**: Portable code changes + accurate separation between locally tested Linux results and CI-verified Windows/macOS runs.
- **Verification**: Local Linux build + `cargo test --workspace` + GitHub Actions matrix workflows.
- **Failure handling**: Never claim Windows/macOS verified if tested only on Linux.
- **Related**: `.agents/workflows/cross-platform-validation.md`, `.agents/roles/devops-engineer.md`.
