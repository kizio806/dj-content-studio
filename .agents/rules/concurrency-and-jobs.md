# Rule: Concurrency, Cancellation & Job Recovery

- **Scope**: `crates/rendering/`, `crates/job-system/`, `crates/process-manager/`, `crates/database/src/render_job_repo.rs`.
- **Required**: Bound concurrent renders via `Semaphore`; guard job status persistence against out-of-order regression (`Processing` progress updates must never overwrite terminal `Completed`/`Cancelled`/`Failed`/`Interrupted` states); await clean cancellation/process termination before returning terminal cancellation status where feasible; convert active jobs found on startup to `Interrupted` and restore editable project state cleanly.
- **Prohibited**: Unbounded background render spawns, fire-and-forget DB status writes capable of clobbering terminal transitions, promoting unvalidated temp outputs on cancellation, or leaving child FFmpeg processes alive on drop/cancel.
- **Rationale**: Prevents stuck `Rendering` projects, phantom failures after cancel, and leaked background FFmpeg processes.
- **Verification**: Multi-state concurrency, cancellation race, semaphore throttling, and restart recovery tests in `djcs-job-system` & `djcs-database`.
