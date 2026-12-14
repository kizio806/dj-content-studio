# Workflow: Cross-Platform Validation

- **Trigger**: Edits affecting file paths, SQLite connection options, subprocess binary discovery, custom protocols, or installer configuration.
- **Preconditions**: Awareness of local host vs CI runner constraints (`context/platforms.md`).
- **Execution**: Follow `skills/cross-platform-validation/SKILL.md` and `rules/cross-platform.md`.
- **Verification**: Execute Linux tests locally and inspect GitHub Actions `desktop-matrix` (`ubuntu-latest`, `windows-latest`, `macos-latest`) status cleanly.
- **Completion Criteria**: Both local Linux behavior and cross-platform CI readiness accurately reported.
