/** @type {import('@stryker-mutator/api/core').PartialStrykerOptions} */
export default {
  packageManager: 'pnpm',
  plugins: ['@stryker-mutator/vitest-runner'],
  testRunner: 'vitest',
  vitest: {
    configFile: 'apps/desktop/vitest.config.ts',
    related: false,
  },
  ignorePatterns: ['target', 'crates', 'coverage', 'reports', 'dist'],
  checkers: [],
  mutate: [
    'apps/desktop/src/lib/desktop-ipc.ts',
    'apps/desktop/src/lib/utils.ts',
    'apps/desktop/src/features/studio/model/studioStore.ts',
    'apps/desktop/src/features/synchronization/hooks/useAudioVideoSync.ts',
  ],
  coverageAnalysis: 'perTest',
  reporters: ['progress', 'clear-text', 'json'],
  jsonReporter: {
    fileName: 'reports/mutation/mutation.json',
  },
  thresholds: {
    high: 85,
    low: 70,
    break: 80,
  },
};
