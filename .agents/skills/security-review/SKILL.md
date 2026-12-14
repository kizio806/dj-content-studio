---
name: security-review
description: Audit path containment, subprocess calls, Tauri capabilities/CSP, protocol headers, XML/SVG sanitization, and dependency advisories.
---

# Skill: Security Review

- **When to use**: Reviewing changes to storage, process management, Tauri commands/protocols, parsers, CI workflows, or dependencies.
- **Required context**: `.agents/rules/tauri-security.md`, `.agents/rules/dependency-management.md`.
- **Prerequisites**: Access to `apps/desktop/src-tauri/`, `crates/{storage,process-manager,rekordbox,assets,database}`, and `deny.toml`.

## Procedure

1. Trace every external path or URI from IPC/protocol into `resolve_safe_path` or canonical file checks; confirm symlink escapes are tested.
2. Confirm external processes run strictly through `djcs_process_manager` argument arrays with timeout and kill-on-drop.
3. Verify `capabilities/default.json` permissions and `tauri.conf.json` CSP remain least-privilege.
4. Inspect SVG/XML/image decoders for size/dimension caps and read-only guarantees.
5. Check supply chain configs (`deny.toml`, `.github/workflows/security.yml`).

- **Expected outputs**: Evidence-backed security findings and regression tests covering trust boundaries.
- **Verification**: Security unit tests in `djcs-storage`, `djcs-assets`, `djcs-rekordbox`, `djcs-desktop`, plus CI security jobs.
- **Failure handling**: Never ignore advisory findings without verifying unreachable code paths.
- **Related**: `.agents/workflows/security-review.md`, `.agents/roles/security-auditor.md`.
