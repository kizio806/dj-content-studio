import { spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const currentDir = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(currentDir, '..');

function resolveDesktopBinary() {
  const explicit = process.env.DJCS_DESKTOP_BINARY;
  if (explicit) {
    return path.resolve(explicit);
  }
  const binaryName = process.platform === 'win32' ? 'djcs-desktop.exe' : 'djcs-desktop';
  const releaseCandidate = path.join(repoRoot, 'target', 'release', binaryName);
  if (fs.existsSync(releaseCandidate)) {
    return releaseCandidate;
  }
  return path.join(repoRoot, 'target', 'debug', binaryName);
}

let tauriDriverProcess = null;
const testDataDir = fs.mkdtempSync(path.join(os.tmpdir(), 'djcs-desktop-e2e-'));

export const config = {
  runner: 'local',
  hostname: '127.0.0.1',
  port: 4444,
  specs: ['./specs/**/*.e2e.mjs'],
  maxInstances: 1,
  capabilities: [
    {
      maxInstances: 1,
      'tauri:options': {
        application: resolveDesktopBinary(),
      },
    },
  ],
  reporters: ['spec'],
  framework: 'mocha',
  mochaOpts: {
    ui: 'bdd',
    timeout: 60000,
  },
  onPrepare() {
    const binary = resolveDesktopBinary();
    if (!fs.existsSync(binary)) {
      throw new Error(
        `Built Tauri desktop binary not found at ${binary}. Run 'pnpm --filter @dj-content-studio/desktop exec tauri build --no-bundle' first.`,
      );
    }
  },
  beforeSession() {
    tauriDriverProcess = spawn('tauri-driver', ['--port', '4444'], {
      stdio: ['ignore', 'pipe', 'pipe'],
      env: {
        ...process.env,
        DJCS_DATA_DIR: testDataDir,
      },
    });
  },
  afterSession() {
    if (tauriDriverProcess) {
      tauriDriverProcess.kill('SIGTERM');
      tauriDriverProcess = null;
    }
  },
  onComplete() {
    fs.rmSync(testDataDir, { recursive: true, force: true });
  },
};
