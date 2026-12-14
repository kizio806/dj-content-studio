# Workflow: Security Review

- **Trigger**: Changes touching paths, subprocess execution, Tauri capabilities/protocol, parsers, databases, CI permissions, or dependencies.
- **Preconditions**: Clean inventory of trust boundaries.
- **Execution**: Follow `skills/security-review/SKILL.md` and `skills/fuzz-testing/SKILL.md`; verify against `rules/tauri-security.md`, `rules/database-and-storage.md`, and `rules/dependency-management.md`.
- **Verification**: Run storage/desktop/rekordbox security tests and review CI scanner coverage (`cargo audit`, `cargo deny check`, `gitleaks`, `osv-scanner`, `codeql`).
- **Completion Criteria**: All P0/P1 findings fixed or mitigated with regression tests verified.
