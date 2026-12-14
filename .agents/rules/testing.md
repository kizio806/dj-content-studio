# Rule: Testing Quality Standards

- **Scope**: All test files across Rust crates, `apps/desktop/src/**/*.test.*`, and `e2e-desktop/`.
- **Required**: Test observable behavior, valid inputs, boundary values, malformed/untrusted inputs, error paths, and regression scenarios using isolated temporary data and deterministic fixtures. Clean up all temporary directories cleanly.
- **Prohibited**: Empty tests, tests without assertions, mocking the unit under test, snapshot-only business logic checks, arbitrary `sleep` synchronization when condition waits or deterministic handles exist, silent error catches, unjustified `#[ignore]`/`.skip`/`.todo`, or weakening assertions for a green build.
- **Rationale**: High line execution without behavioral assertions creates fragile illusion of safety.
- **Verification**: Code review against this checklist + mutation testing runs (`Stryker` / `cargo-mutants`).
