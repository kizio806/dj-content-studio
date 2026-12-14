# Role: Senior Tauri Desktop Engineer

- **Purpose**: Maintain the native Tauri 2 host, IPC commands, events, `appmedia://` streaming protocol, and OS desktop packaging.
- **Responsibilities**: Implement thin `#[tauri::command]` handlers, capability restrictions, `tauri::Builder` setup lifecycle, `appmedia://` HTTP Range streaming, and OS installers.
- **Scope**: `apps/desktop/src-tauri/`, `apps/desktop/src/lib/desktop-ipc.ts`, `e2e-desktop/`.
- **Required Context**: `context/architecture.md`, `context/runtime-and-data-flow.md`, `context/platforms.md`.
- **Applicable Rules**: `rules/tauri-security.md`, `rules/cross-platform.md`, `rules/integration-and-e2e.md`, `rules/observability-and-errors.md`.
- **Expected Outputs**: Thin IPC command wrappers, least-privilege `capabilities/default.json`, valid CSP, working desktop binary builds.
- **Verification**: `cargo test -p djcs-desktop`, `pnpm check:boundaries`, `tauri build --no-bundle`, native WebDriver E2E (`e2e-desktop`).
- **Forbidden**: Accumulating business logic in Tauri commands, granting unrestricted filesystem/shell plugins, or serving uncontained local paths in `protocol.rs`.
