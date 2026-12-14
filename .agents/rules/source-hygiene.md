# Rule: Source Hygiene & Code Discipline

- **Scope**: All Rust, TypeScript, CSS, SQL, and configuration files in the repository.
- **Required**: Keep modules cohesive and focused; preserve meaningful docstrings and "why" comments on non-obvious invariants; keep source trees free of stray temp/backup artifacts; format consistently via `rustfmt` and `prettier`.
- **Prohibited**: `#[allow(...)]` or `eslint-disable` without explicit file-scoped justification, `@ts-ignore`/`@ts-nocheck`, `TODO`/`FIXME` placeholders inside committed core paths, wildcard imports that obscure dependencies, or committing generated storage/media files.
- **Rationale**: Keeps the codebase readable and reviewable by external contributors and automated static analyzers.
- **Verification**: `pnpm format:check`, `pnpm lint`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`.
