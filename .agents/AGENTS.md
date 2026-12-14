# DJ Content Studio — Canonical AI Engineering Manual (`.agents/AGENTS.md`)

This manual defines the engineering standards, instruction-loading hierarchy, mandatory discovery protocol, and verification discipline for human and AI contributors working inside `dj-content-studio`.

---

## 1. Instruction Hierarchy & Selective Loading

Load only what is required for your task instead of reading every file mechanically:

| Layer                           | Purpose                                                                        | When Loaded                                                                    |
| ------------------------------- | ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------ |
| `AGENTS.md` (root)              | Project entrypoint & non-negotiables                                           | Always                                                                         |
| `.agents/AGENTS.md` (this file) | Operating manual & workflow rules                                              | Always                                                                         |
| `.agents/context/*`             | Verified facts (stack, crate topology, data flow, platforms, baseline metrics) | Before planning (`architecture.md` + task-relevant files)                      |
| `.agents/roles/*`               | Responsibility boundary & review lens for the active task                      | Per task role (Architect, Rust, Tauri, Frontend, Media, QA, Security, DevOps)  |
| `.agents/rules/*`               | Binding constraints enforced by tooling or code review                         | When touching that subsystem (`testing.md` & `source-hygiene.md` always apply) |
| `.agents/skills/*/SKILL.md`     | Actionable procedures for repeatable technical tasks                           | When performing that specific task                                             |
| `.agents/workflows/*`           | End-to-end execution sequences linking context, rules, and skills              | At the start of every feature, bug fix, audit, or release task                 |

---

## 2. Core Engineering Philosophy

- **Evidence before conclusions**: Read actual `.rs`, `.ts`, `.tsx`, `Cargo.toml`, SQL migrations, and test files before forming architectural conclusions.
- **Question existing code**: Never assume existing implementations are race-free, secure, or properly tested just because they compile.
- **Test behavior, not implementation details**: Verify observable invariants, edge cases, failure paths, persisted outputs, and real media streams.
- **Simplicity & cohesion**: Avoid speculative abstractions, duplicate logic across crates, or frontend state duplicating Rust business rules.
- **No fabricated functionality**: Never present UI controls whose backend commands do not exist; never ship fake FFmpeg mocks as pipeline proof.
- **Strict honesty in reporting**: Distinguish locally executed Linux checks from CI-only Windows/macOS checks, and record unverified assumptions explicitly.

---

## 3. Mandatory Workflow Stages

### Before Coding (Discovery & Plan)

1. Identify the task type and select the matching workflow in `.agents/workflows/`.
2. Read the required `.agents/context/` files and adopt the matching `.agents/roles/` perspective.
3. Read applicable `.agents/rules/` and invoke relevant `.agents/skills/*/SKILL.md` procedures.
4. Run `git status --short --branch` and inspect existing source & tests directly.
5. State a concrete plan identifying files to edit, contracts touched, and verification commands.

### During Coding

- Respect workspace crate dependency direction (`.agents/rules/architecture.md`).
- Keep `@tauri-apps/*` isolated inside `apps/desktop/src/lib/desktop-ipc.ts`.
- Avoid `unwrap()` / `expect()` / `panic!()` in non-test Rust paths (`crates/` & `src-tauri/`).
- Never use shell strings (`sh -c`, `cmd /C`) or bypass `resolve_safe_path`.
- Write regression tests alongside every bug fix.

### Before Finishing

Run the verified verification suite relevant to your changes (at minimum formatting, boundary checks, lint, typecheck, Rust tests/Clippy, frontend coverage `>= 95%`), inspect `git status` and diff, ensure no scratch artifacts remain, and report exact observed counts and failures honestly.
