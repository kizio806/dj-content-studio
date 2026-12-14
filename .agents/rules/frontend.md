# Rule: Frontend Architecture, UI & TypeScript

- **Scope**: `apps/desktop/src/`, `apps/desktop/tailwind.config.js`, `apps/desktop/index.html`.
- **Required**: Enforce TypeScript strict mode (`noImplicitAny`, `strict: true`) and `@typescript-eslint/consistent-type-imports`; isolate all `@tauri-apps/*` and `appmedia://` URL logic inside `src/lib/desktop-ipc.ts`; style exclusively with CSS design tokens (`src/styles/index.css`) and shared UI primitives (`src/components/ui/`); preserve accessible semantic HTML (`<button>`, `<label>`, `aria-live`, focus rings) and reduced-motion rules; display only capabilities backed by registered Rust commands.
- **Prohibited**: `any`, `@ts-ignore`, filesystem/SQLite/FFmpeg logic in React, hardcoding output themes (`dj-kizio`) onto studio UI chrome, false saved notifications on failed IPC calls, or placeholder buttons for unimplemented features.
- **Rationale**: Keeps the React layer predictable, maintainable, brand-agnostic, and free of IPC drift.
- **Verification**: `pnpm format:check && pnpm lint && pnpm typecheck && pnpm check:boundaries && pnpm build`.
