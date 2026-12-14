# Workflow: Release Preparation

- **Trigger**: Preparing a public tag, binary release, or installer distribution.
- **Preconditions**: Zero open P0/P1 audit findings.
- **Execution**: Adopt `roles/devops-engineer.md`, run `skills/release-validation/SKILL.md`, and verify `rules/open-source.md`, `rules/dependency-management.md`, and `rules/cross-platform.md`.
- **Verification**: Run all local quality gates + desktop build and review GitHub Actions release/CI matrix across Linux, Windows, and macOS.
- **Completion Criteria**: Synchronized `1.0.0` manifests, verified license compliance (`THIRD_PARTY_LICENSES.md`), and honest platform support statement.
