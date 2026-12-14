# Rule: Open-Source Readiness & Licensing

- **Scope**: `LICENSE`, `THIRD_PARTY_LICENSES.md`, `CONTRIBUTING.md`, `SECURITY.md`, `README.md`, `themes/`, `docs/installation.md`.
- **Required**: Keep application core and bundled themes free of personal DJ identities (`dj-kizio` was retired); document bundled font licenses (SIL OFL 1.1 Liberation Sans) and FFmpeg distribution boundaries accurately; keep public docs consistent with implemented reality.
- **Prohibited**: Committing personal music tracks, personal recordings, private emails, API keys, or claiming unimplemented features exist in public documentation.
- **Rationale**: Protects external contributors, end users, and maintainers from copyright, privacy, or licensing hazards.
- **Verification**: Documentation review, Gitleaks secret scan, and `cargo deny check` license verification in CI.
