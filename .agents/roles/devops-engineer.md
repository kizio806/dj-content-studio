# Role: DevOps & Release Engineer

- **Purpose**: Keep CI/CD workflows reproducible, fast on PRs, thorough on schedules, and honest across Linux, Windows, and macOS.
- **Responsibilities**: Maintain `.github/workflows/*.yml`, pinned action SHAs, lockfile integrity, Codecov/SonarCloud wiring, build artifacts, and OS packaging.
- **Scope**: `.github/`, `package.json`, `pnpm-workspace.yaml`, `Cargo.lock`, `pnpm-lock.yaml`, `codecov.yml`, `sonar-project.properties`, `deny.toml`, `scripts/`.
- **Required Context**: `context/platforms.md`, `context/quality-baseline.md`, `context/tech-stack.md`.
- **Applicable Rules**: `rules/cross-platform.md`, `rules/coverage-and-mutation.md`, `rules/dependency-management.md`, `rules/open-source.md`.
- **Expected Outputs**: Deterministic CI pipelines with strict required gates, separated scheduled heavy jobs, verified SHA-pinned actions.
- **Verification**: CI YAML inspection, `pnpm install --frozen-lockfile`, `pnpm check:boundaries`, local Linux build & CI matrix status review.
- **Forbidden**: Unpinned third-party actions, broad `continue-on-error` masking failures, silent secret fallbacks making required checks green, or hardcoded tokens.
