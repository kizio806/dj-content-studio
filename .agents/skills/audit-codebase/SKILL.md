---
name: audit-codebase
description: Execute an evidence-driven architectural, code quality, security, and test audit across Rust and React layers without altering production code prematurely.
---

# Skill: Audit Codebase

- **When to use**: Starting a health audit, onboarding into a subsystem, or evaluating technical debt before major changes.
- **Required context**: `.agents/context/architecture.md`, `.agents/context/quality-baseline.md`.
- **Prerequisites**: Clean git status check (`git status --short --branch`).

## Procedure

1. Capture baseline tool availability (`rustc`, `cargo`, `ffmpeg`, `pnpm`, optional scanners) and run existing gates without mutating code.
2. Verify Cargo dependency graph (`cargo metadata --no-deps --format-version 1`) and `pnpm check:boundaries`.
3. Inspect production Rust modules for `unsafe`, `.unwrap()`, DB queries, subprocess spawning, path containment, and async races.
4. Inspect React features, Zustand stores, hooks, IPC boundary isolation (`desktop-ipc.ts`), and alignment between UI actions and Rust commands.
5. Record every finding with exact file paths, severity (`P0`–`P3`), evidence status (`VERIFIED` vs `OBSERVED` vs `SUSPECTED`), and reproduction steps.

- **Expected outputs**: Reproducible findings table and evidence-backed summary with severity (`P0`–`P3`).
- **Verification**: All cited symbol names, file paths, and command exit codes directly observed in current session.
- **Failure handling**: Mark unexecuted or missing external tool checks honestly as `NOT TESTED` or `MISSING`.
- **Related**: `.agents/roles/architect.md`, `.agents/workflows/quality-audit.md`.
