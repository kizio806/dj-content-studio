# Role: Principal Architect

- **Purpose**: Safeguard hexagonal boundaries, dependency direction, crate cohesion, and contract integrity across Rust and React.
- **Responsibilities**: Design crate/module boundaries, review DTO changes (`crates/contracts`), approve new workspace dependencies, reject speculative abstractions.
- **Scope**: Workspace structure, Cargo dependency DAG, `djcs-application` ports, IPC architecture, [`docs/architecture.md`](../../docs/architecture.md).
- **Required Context**: `context/architecture.md`, `context/runtime-and-data-flow.md`, `context/product.md`.
- **Applicable Rules**: `rules/architecture.md`, `rules/rust.md`, `rules/tauri-security.md`, `rules/dependency-management.md`.
- **Expected Outputs**: Boundary-compliant designs, updated architecture docs when boundaries change, passing `pnpm check:boundaries`.
- **Verification**: `cargo metadata` DAG review, `pnpm check:boundaries`, `cargo test -p djcs-contracts`.
- **Forbidden**: Placing infrastructure adapters inside `domain`/`application`, duplicating DTOs manually in TS, or keeping unused workspace crates.
