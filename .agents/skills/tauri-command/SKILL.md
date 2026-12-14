---
name: tauri-command
description: Add or modify Tauri 2 IPC commands and Specta DTO contracts across Rust and desktop React IPC wrappers.
---

# Skill: Tauri Command

- **When to use**: Exposing a new Rust application capability to the React UI or modifying IPC arguments/responses/events.
- **Required context**: `.agents/context/architecture.md`, `.agents/rules/tauri-security.md`, `.agents/rules/frontend.md`.
- **Prerequisites**: Application service method and domain error mapping ready in `crates/application`.

## Procedure

1. Add or update Specta-derived DTOs (`#[derive(specta::Type)]`, `#[serde(rename_all = "camelCase")]`) in `crates/contracts/src/lib.rs`.
2. Regenerate TypeScript bindings cleanly: `pnpm contracts:export` (updates `apps/desktop/src/bindings/contracts.generated.ts`).
3. Implement thin `#[tauri::command]` handler in `apps/desktop/src-tauri/src/commands/` delegating directly to `state.app` and converting errors via `map_err`.
4. Register command in `tauri::generate_handler![...]` inside `apps/desktop/src-tauri/src/lib.rs` and verify `capabilities/default.json` needs no broad privilege expansion.
5. Add typed invoke wrapper inside `apps/desktop/src/lib/desktop-ipc.ts` (never in components) + unit tests in `desktop-ipc.test.ts` and `djcs-contracts`.

- **Expected outputs**: Synced Rust/TS DTO contracts, registered command, typed IPC wrapper, passing `generated_typescript_contracts_are_up_to_date`.
- **Verification**: `cargo test -p djcs-contracts -p djcs-desktop && pnpm check:boundaries && pnpm typecheck && pnpm test:coverage`.
- **Failure handling**: Never hand-edit `contracts.generated.ts` to bypass `export_contracts`.
- **Related**: `.agents/roles/tauri-engineer.md`, `.agents/rules/architecture.md`.
