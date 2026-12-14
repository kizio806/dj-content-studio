# Security Policy

## Supported Versions

Only the latest `main` branch and `1.0.0` desktop release receive security fixes.

## Reporting a Vulnerability

**Please do not report security vulnerabilities through public GitHub issues.**

1. Use GitHub's **Private Vulnerability Reporting** ("Security" -> "Advisories" -> "Report a vulnerability"), or contact the maintainer directly.
2. Include steps to reproduce, affected crates or UI components, operating system, and potential impact.
3. Allow reasonable time for triage and remediation prior to public disclosure.

## Security Architecture

- **Containment**: Canonical path resolution (`djcs_storage::resolve_safe_path`) rejects `..`, rooted paths, NUL bytes, and symlinks resolving outside managed directories.
- **Non-Destructive Replacement**: Atomic copies write to temporary siblings and roll back rather than deleting existing files before replacement succeeds.
- **Subprocess Safety**: `djcs_process_manager` invokes `ffmpeg` and `ffprobe` strictly through `Command::new` argument arrays with zero shell interpolation, bounded output tails, and timeouts.
- **SVG/XML Safety**: Untrusted Rekordbox XML uses read-only size-capped streaming (`quick-xml`); SVGs block remote `http://`/`https://`/`file://` links, `<script>`, `javascript:`, `vbscript:`, `data:text/`, and event attributes.
- **Minimal Tauri Permissions**: [`capabilities/default.json`](apps/desktop/src-tauri/capabilities/default.json) permits only `core:default`, `dialog:allow-open`, and `dialog:allow-save`, paired with strict CSP in [`tauri.conf.json`](apps/desktop/src-tauri/tauri.conf.json).
- **Read-Only Media Guarantees**: Source camera/audio files and Rekordbox XML files are never altered.
