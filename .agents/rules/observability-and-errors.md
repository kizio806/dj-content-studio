# Rule: Observability & Structured Error Handling

- **Scope**: `crates/domain/src/error.rs`, `apps/desktop/src-tauri/src/{errors,lifecycle}.rs`, `apps/desktop/src/lib/desktop-ipc.ts`.
- **Required**: Propagate typed errors via `DomainError` -> `CommandErrorDto` -> `formatIpcError`; initialize `tracing` with `RUST_LOG` filters cleanly; log structured operation metadata (`project_id`, `job_id`, error reason) without leaking secrets or sensitive host paths into normal UI errors.
- **Prohibited**: Swallowing IPC or background job failures without updating `errorMessage`/job status, displaying `"saved"` notices when persistence failed, or crashing on malformed user inputs.
- **Rationale**: Users diagnosing media/FFmpeg failures need clear, honest recovery instructions instead of silent drops or cryptic stack traces.
- **Verification**: Error-path assertions across `studioStore.test.ts`, `desktop-ipc.test.ts`, `SettingsView`, and Rust command tests.
