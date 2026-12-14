# Rule: Rust Engineering Standards

- **Scope**: All Rust workspace crates under `crates/` and `apps/desktop/src-tauri/`.
- **Required**: Inherit workspace lints (`unsafe_code = "forbid"`, Clippy warnings denied with `-D warnings`); restrict `unwrap_used`/`expect_used` suppressions strictly to `#[cfg(test)]` or integration tests; offload CPU/blocking work (`resvg`, `image`, XML file reads) via `tokio::task::spawn_blocking`.
- **Prohibited**: `unsafe` blocks, `.unwrap()` / `.expect()` / `panic!()` / `todo!()` in production paths, blocking `std::fs` or synchronous compression on Tokio worker threads, or mutable global `static` state outside managed `AppState`.
- **Rationale**: Eliminates panics on malformed user media and guarantees responsive desktop async UI event handling.
- **Verification**: `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings`.
