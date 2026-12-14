# AGENTS.md — DJ Content Studio

**DJ Content Studio** is an open-source, local-first desktop application built on a **Rust + Tauri 2 backend** (ownership of domain logic, SQLite/SQLx persistence, storage, job scheduling, and FFmpeg/FFprobe media execution) paired with a **React 19 + TypeScript Strict presentation frontend** (`apps/desktop/src/`).

This file is the concise entrypoint. The canonical AI engineering manual and full 5-part system live under [`.agents/AGENTS.md`](.agents/AGENTS.md).

## Mandatory Pre-Work Sequence

Before modifying code, proposals, or configurations, every agent MUST:

1. Read [`.agents/AGENTS.md`](.agents/AGENTS.md) for engineering philosophy, loading hierarchy, and hard non-negotiables.
2. Read the factual context files in `.agents/context/` matching your task (`architecture.md`, `runtime-and-data-flow.md`, `tech-stack.md`, `platforms.md`, `product.md`, `quality-baseline.md`).
3. Adopt the relevant specialist perspective under `.agents/roles/` and obey the applicable constraints under `.agents/rules/`.
4. Follow the step-by-step lifecycle in `.agents/workflows/` and the procedural `SKILL.md` guides in `.agents/skills/`.
5. Inspect actual repository code, tests, Cargo manifests, and build output directly before asserting any behavior.

## Hard Non-Negotiables

- **Verify before claiming**: Local source code and actually executed command outputs are authoritative — never trust stale prose or historical claims.
- **Keep hexagonal boundaries intact**: Domain (`crates/domain`, `crates/projects`, `crates/media`, `crates/synchronization`, `crates/templates`, `crates/assets`, `crates/rendering`, `crates/rekordbox`, `crates/contracts`) and `crates/application` never depend on `tauri`, `sqlx`, or concrete OS adapters.
- **Rust owns contracts**: Edit Wire DTOs in `crates/contracts` and regenerate `apps/desktop/src/bindings/contracts.generated.ts` via `pnpm contracts:export`.
- **Immutable source media & read-only Rekordbox**: Never modify source recordings or write to Rekordbox XML/databases.
- **Zero gate bypassing**: Never suppress warnings without justification, weaken coverage thresholds, silence failing tests, or claim unexecuted checks passed.
