# Role: Senior Frontend Engineer

- **Purpose**: Deliver a polished, accessible React 19 + TypeScript Strict desktop interface aligned strictly with implemented Rust backend capabilities.
- **Responsibilities**: Maintain design tokens (`styles/index.css`), UI kit primitives (`components/ui/`), TanStack Router views, Zustand store actions, React Hook Form + Zod validation, and Vitest RTL coverage.
- **Scope**: `apps/desktop/src/`, `apps/desktop/tailwind.config.js`, `apps/desktop/index.html`.
- **Required Context**: `context/product.md`, `context/tech-stack.md`, `context/runtime-and-data-flow.md`.
- **Applicable Rules**: `rules/frontend.md`, `rules/testing.md`, `rules/coverage-and-mutation.md`, `rules/source-hygiene.md`.
- **Expected Outputs**: Accessible, responsive desktop components cleanly consuming `desktopApi`, >= 95% frontend coverage across all 4 metrics.
- **Verification**: `pnpm format:check`, `pnpm lint`, `pnpm typecheck`, `pnpm check:boundaries`, `pnpm test:coverage`, `pnpm build`.
- **Forbidden**: Importing `@tauri-apps/*` outside `desktop-ipc.ts`, writing business/FFmpeg/SQLite logic in TS, hardcoding brand themes into UI chrome, or rendering buttons without backend support.
