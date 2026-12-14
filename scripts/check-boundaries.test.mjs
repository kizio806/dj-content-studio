import assert from 'node:assert/strict';
import test from 'node:test';
import {
  parseCargoDepsFallback,
  validateFrontendSourceContent,
  validateRustWorkspaceRecords,
  validateUnifiedVersions,
} from './check-boundaries.mjs';

test('rejects forbidden infrastructure dependencies in domain and application crates', () => {
  const errors = validateRustWorkspaceRecords([
    { name: 'djcs-domain', dir: 'crates/domain', depNames: ['djcs-projects', 'sqlx'] },
    {
      name: 'djcs-application',
      dir: 'crates/application',
      depNames: ['djcs-domain', 'tauri', 'djcs-test-support'],
    },
    { name: 'djcs-contracts', dir: 'crates/contracts', depNames: ['djcs-projects'] },
  ]);

  assert.ok(
    errors.some((e) => e.includes('djcs-domain must have zero internal crate dependencies')),
  );
  assert.ok(errors.some((e) => e.includes('sqlx')));
  assert.ok(errors.some((e) => e.includes("infrastructure/Tauri crate 'tauri'")));
  assert.ok(errors.some((e) => e.includes('djcs-test-support')));
  assert.ok(errors.some((e) => e.includes('djcs-contracts may only depend on djcs-domain')));
});

test('detects circular Rust workspace crate dependencies', () => {
  const errors = validateRustWorkspaceRecords([
    { name: 'djcs-storage', dir: 'crates/storage', depNames: ['djcs-database'] },
    { name: 'djcs-database', dir: 'crates/database', depNames: ['djcs-storage'] },
  ]);

  assert.ok(errors.some((e) => e.includes('Circular crate dependency')));
});

test('parses TOML dependencies including target-specific sections while ignoring dev-dependencies', () => {
  const parsed = parseCargoDepsFallback(`
[package]
name = "djcs-example"

[dependencies]
djcs-domain = { path = "../domain" }

[target.'cfg(windows)'.dependencies]
win-only = "1.0"

[dev-dependencies]
djcs-test-support = { path = "../test-support" }
`);

  assert.deepEqual(parsed, ['djcs-domain', 'win-only']);
});

test('blocks @tauri-apps/* and node:* imports outside desktop-ipc.ts', () => {
  assert.deepEqual(
    validateFrontendSourceContent(
      'apps/desktop/src/lib/desktop-ipc.ts',
      "import { invoke } from '@tauri-apps/api/core';",
    ),
    [],
  );

  const violations = validateFrontendSourceContent(
    'apps/desktop/src/features/demo/Bad.tsx',
    "import { invoke } from '@tauri-apps/api/core';\nimport fs from 'node:fs';",
  );
  assert.equal(violations.length, 2);
});

test('enforces strict synchronized product version without prerelease markers', () => {
  assert.deepEqual(
    validateUnifiedVersions({
      cargoVersion: '1.0.0',
      rootPackageVersion: '1.0.0',
      desktopPackageVersion: '1.0.0',
      tauriConfVersion: '1.0.0',
    }),
    [],
  );

  const mismatch = validateUnifiedVersions({
    cargoVersion: '1.0.0',
    rootPackageVersion: '1.0.0-alpha',
    desktopPackageVersion: '0.2.0',
    tauriConfVersion: '1.0.0',
  });
  assert.ok(mismatch.some((e) => e.includes('strict semver X.Y.Z')));
  assert.ok(mismatch.some((e) => e.includes('out of sync')));
});
