---
name: new-feature
description: Implement an end-to-end feature across Rust domain, application use cases, SQLite/storage adapters, Specta contracts, Tauri IPC, and React UI.
---

# Skill: New Feature

- **When to use**: Delivering a new user-facing capability spanning backend and frontend.
- **Required context**: `.agents/context/architecture.md`, `.agents/context/runtime-and-data-flow.md`.
- **Prerequisites**: Feature scope agrees with domain boundaries; no unrelated uncommitted conflicts.

## Procedure

1. Define domain models, validation rules, and async trait port updates in `crates/domain` and bounded context crates (`projects`, `rendering`, etc.).
2. Orchestrate use cases cleanly inside `crates/application` without concrete DB or Tauri imports.
3. Implement SQLx / filesystem / media adapter changes in infrastructure crates (`database`, `storage`, `job-system`).
4. Update Wire DTOs in `crates/contracts` and regenerate `apps/desktop/src/bindings/contracts.generated.ts` via `pnpm contracts:export`.
5. Expose thin `#[tauri::command]` handler in `apps/desktop/src-tauri/src/commands/` and typed wrapper in `apps/desktop/src/lib/desktop-ipc.ts`.
6. Build UI view using `components/ui/` primitives and design tokens (`styles/index.css`) wired through `studioStore.ts`.

- **Expected outputs**: Cohesive Rust + TypeScript implementation with unit, integration, contract, and UI tests.
- **Verification**: `pnpm format:check && pnpm check:boundaries && pnpm lint && pnpm typecheck && pnpm test:coverage && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`.
- **Failure handling**: Never stub a frontend control when backend Rust support is incomplete.
- **Related**: `.agents/workflows/new-feature.md`, `.agents/skills/tauri-command/SKILL.md`.
