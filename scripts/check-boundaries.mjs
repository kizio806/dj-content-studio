import { execFileSync } from 'node:child_process';
import fs from 'node:fs/promises';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

export const DOMAIN_CRATES = new Set([
  'djcs-domain',
  'djcs-projects',
  'djcs-media',
  'djcs-synchronization',
  'djcs-templates',
  'djcs-assets',
  'djcs-rendering',
  'djcs-rekordbox',
  'djcs-contracts',
]);

export const FORBIDDEN_FOR_DOMAIN_AND_APP = new Set([
  'tauri',
  'tauri-build',
  'tauri-plugin-dialog',
  'sqlx',
  'resvg',
  'usvg',
  'image',
  'djcs-storage',
  'djcs-database',
  'djcs-process-manager',
  'djcs-media-ffprobe',
  'djcs-media-ffmpeg',
  'djcs-image-processing',
  'djcs-job-system',
  'djcs-desktop',
]);

export function parseCargoDepsFallback(tomlContent) {
  const deps = [];
  let inActiveDepsSection = false;
  for (const rawLine of tomlContent.split(/\r?\n/)) {
    const line = rawLine.trim();
    if (!line || line.startsWith('#')) continue;
    if (line.startsWith('[')) {
      inActiveDepsSection =
        line === '[dependencies]' ||
        line === '[build-dependencies]' ||
        /^\[target\..+\.(?:dependencies|build-dependencies)\]$/.test(line);
      continue;
    }
    if (!inActiveDepsSection) continue;
    const eqIdx = line.indexOf('=');
    if (eqIdx > 0) deps.push(line.slice(0, eqIdx).trim());
  }
  return deps;
}

export function validateRustWorkspaceRecords(records) {
  const errors = [];
  const graph = new Map();

  for (const pkg of records) {
    const manifestDir = pkg.dir;
    const allDepNames = pkg.depNames;
    const internalDeps = allDepNames.filter((d) => d.startsWith('djcs-'));
    graph.set(pkg.name, internalDeps);

    if (manifestDir.startsWith('crates/') && pkg.name !== 'djcs-test-support') {
      if (allDepNames.includes('djcs-test-support')) {
        errors.push(`${pkg.name} must only list djcs-test-support under [dev-dependencies]`);
      }
      if (allDepNames.includes('djcs-desktop')) {
        errors.push(`${pkg.name} must never depend on desktop host djcs-desktop`);
      }
    }

    if (DOMAIN_CRATES.has(pkg.name) || pkg.name === 'djcs-application') {
      for (const dep of allDepNames) {
        if (FORBIDDEN_FOR_DOMAIN_AND_APP.has(dep)) {
          errors.push(`${pkg.name} must not depend on infrastructure/Tauri crate '${dep}'`);
        }
      }
    }

    if (pkg.name === 'djcs-domain') {
      for (const dep of internalDeps) {
        errors.push(`djcs-domain must have zero internal crate dependencies (found '${dep}')`);
      }
    }

    if (pkg.name === 'djcs-contracts') {
      for (const dep of internalDeps) {
        if (dep !== 'djcs-domain') {
          errors.push(`djcs-contracts may only depend on djcs-domain (found '${dep}')`);
        }
      }
    }
  }

  const visiting = new Set();
  const visited = new Set();
  const visit = (node, trail) => {
    if (visiting.has(node)) {
      errors.push(`Circular crate dependency: ${[...trail, node].join(' -> ')}`);
      return;
    }
    if (visited.has(node)) return;
    visiting.add(node);
    for (const dep of graph.get(node) ?? []) {
      visit(dep, [...trail, node]);
    }
    visiting.delete(node);
    visited.add(node);
  };
  for (const name of graph.keys()) {
    visit(name, []);
  }

  return errors;
}

export function validateFrontendSourceContent(relPath, content) {
  const errors = [];
  if (/from\s+['"]node:/.test(content)) {
    errors.push(`${relPath} imports Node.js built-in module`);
  }
  if (
    relPath !== 'apps/desktop/src/lib/desktop-ipc.ts' &&
    /from\s+['"]@tauri-apps\//.test(content)
  ) {
    errors.push(`${relPath} imports '@tauri-apps/*' directly; use src/lib/desktop-ipc.ts`);
  }
  return errors;
}

export function validateUnifiedVersions({
  cargoVersion,
  rootPackageVersion,
  desktopPackageVersion,
  tauriConfVersion,
}) {
  const errors = [];
  const entries = [
    ['Cargo.toml', cargoVersion],
    ['package.json', rootPackageVersion],
    ['apps/desktop/package.json', desktopPackageVersion],
    ['apps/desktop/src-tauri/tauri.conf.json', tauriConfVersion],
  ];
  for (const [label, version] of entries) {
    if (!version || typeof version !== 'string') {
      errors.push(`${label} is missing product version`);
      continue;
    }
    if (!/^\d+\.\d+\.\d+$/.test(version)) {
      errors.push(`${label} version '${version}' must be strict semver X.Y.Z without prerelease`);
    }
  }
  const unique = new Set(entries.map(([, v]) => v));
  if (unique.size > 1) {
    errors.push(
      `Product versions out of sync across manifests: ${entries.map(([k, v]) => `${k}=${v}`).join(', ')}`,
    );
  }
  return errors;
}

async function readManifestRecords(root) {
  try {
    const rawMetadata = execFileSync('cargo', ['metadata', '--no-deps', '--format-version', '1'], {
      cwd: root,
      encoding: 'utf8',
      maxBuffer: 16 * 1024 * 1024,
      stdio: ['ignore', 'pipe', 'ignore'],
    });
    const metadata = JSON.parse(rawMetadata);
    const records = [];
    for (const pkg of metadata.packages ?? []) {
      const manifestDir = path.relative(root, path.dirname(pkg.manifest_path)).replace(/\\/g, '/');
      if (!manifestDir.startsWith('crates/') && manifestDir !== 'apps/desktop/src-tauri') continue;
      const depNames = (pkg.dependencies ?? []).filter((d) => d.kind !== 'dev').map((d) => d.name);
      records.push({ name: pkg.name, dir: manifestDir, depNames, mode: 'cargo metadata' });
    }
    return records;
  } catch {
    const records = [];
    const cratesDir = path.join(root, 'crates');
    for (const entry of await fs.readdir(cratesDir, { withFileTypes: true })) {
      if (!entry.isDirectory()) continue;
      const content = await fs.readFile(path.join(cratesDir, entry.name, 'Cargo.toml'), 'utf8');
      const nameMatch = /^name\s*=\s*"([^"]+)"/m.exec(content);
      if (nameMatch) {
        records.push({
          name: nameMatch[1],
          dir: `crates/${entry.name}`,
          depNames: parseCargoDepsFallback(content),
          mode: 'toml fallback',
        });
      }
    }
    const tauriToml = await fs.readFile(
      path.join(root, 'apps/desktop/src-tauri/Cargo.toml'),
      'utf8',
    );
    const tauriMatch = /^name\s*=\s*"([^"]+)"/m.exec(tauriToml);
    if (tauriMatch) {
      records.push({
        name: tauriMatch[1],
        dir: 'apps/desktop/src-tauri',
        depNames: parseCargoDepsFallback(tauriToml),
        mode: 'toml fallback',
      });
    }
    return records;
  }
}

async function checkFrontendBoundaries(root) {
  const errors = [];
  const desktopPkgRaw = await fs.readFile(path.join(root, 'apps/desktop/package.json'), 'utf8');
  const desktopPkg = JSON.parse(desktopPkgRaw);
  const allDeps = { ...(desktopPkg.dependencies ?? {}), ...(desktopPkg.devDependencies ?? {}) };

  for (const dep of Object.keys(allDeps)) {
    if (dep.startsWith('@dj-content-studio/')) {
      errors.push(`apps/desktop must not depend on external workspace package '${dep}'`);
    }
  }

  const srcRoot = path.join(root, 'apps/desktop/src');
  async function walk(dir) {
    const items = await fs.readdir(dir, { withFileTypes: true });
    for (const item of items) {
      const full = path.join(dir, item.name);
      if (item.isDirectory()) {
        await walk(full);
      } else if (/\.(ts|tsx)$/.test(item.name) && !/\.test\./.test(item.name)) {
        const rel = path.relative(root, full).replace(/\\/g, '/');
        const txt = await fs.readFile(full, 'utf8');
        errors.push(...validateFrontendSourceContent(rel, txt));
      }
    }
  }
  await walk(srcRoot);
  return errors;
}

async function checkVersions(root) {
  const cargoToml = await fs.readFile(path.join(root, 'Cargo.toml'), 'utf8');
  const rootPkg = JSON.parse(await fs.readFile(path.join(root, 'package.json'), 'utf8'));
  const desktopPkg = JSON.parse(
    await fs.readFile(path.join(root, 'apps/desktop/package.json'), 'utf8'),
  );
  const tauriConf = JSON.parse(
    await fs.readFile(path.join(root, 'apps/desktop/src-tauri/tauri.conf.json'), 'utf8'),
  );
  const workspaceSection = cargoToml.split('[workspace.package]')[1] ?? '';
  const cargoVerMatch = /^version\s*=\s*"([^"]+)"/m.exec(workspaceSection);
  return validateUnifiedVersions({
    cargoVersion: cargoVerMatch?.[1],
    rootPackageVersion: rootPkg.version,
    desktopPackageVersion: desktopPkg.version,
    tauriConfVersion: tauriConf.version,
  });
}

async function main() {
  const root = process.cwd();
  const records = await readManifestRecords(root);
  const rustErrors = validateRustWorkspaceRecords(records);
  const feErrors = await checkFrontendBoundaries(root);
  const versionErrors = await checkVersions(root);
  const allErrors = [...rustErrors, ...feErrors, ...versionErrors];
  const mode = records[0]?.mode ?? 'cargo metadata';

  if (allErrors.length > 0) {
    console.error('Architecture/version boundary violations:');
    for (const err of allErrors) console.error(`  - ${err}`);
    process.exit(1);
  }
  console.log(
    `Boundary & version check passed (${records.length} Rust crates + frontend verified [${mode}], 0 violations).`,
  );
}

const isEntrypoint =
  process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href;
if (isEntrypoint) {
  void main();
}
