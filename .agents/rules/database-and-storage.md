# Rule: Database & Storage Persistence

- **Scope**: `crates/database/`, `crates/storage/`.
- **Required**: Configure SQLite via `SqliteConnectOptions::new().filename(db_path)` (never raw URI string concatenation that breaks `#`/`?`), WAL mode, `busy_timeout`, and foreign keys (`ON DELETE CASCADE`); batch-fetch relational rows (`list_projects` loads tracks cleanly without N+1 loops); write/copy files atomically via `.tmp` sibling files; clean failed or orphaned temp artifacts on startup and job completion.
- **Prohibited**: Non-parameterized SQL string interpolation, unindexed hot lookup columns, deleting destination files prior to safe write completion without documented fallback bounds, or shared persistent DB files in automated tests.
- **Rationale**: Prevents SQLite path failures, eliminates N+1 degradation, and prevents half-written project assets on crashes.
- **Verification**: Isolated temporary SQLite and directory integration suites in `cargo test -p djcs-database -p djcs-storage`.
