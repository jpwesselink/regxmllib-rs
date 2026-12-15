import fs from 'node:fs';
import path from 'node:path';

const root = path.resolve(path.dirname(new URL(import.meta.url).pathname), '..');

const packages = [
  'regxmllib-rs',
  'regxmllib-rs-darwin-x64',
  'regxmllib-rs-darwin-arm64',
  'regxmllib-rs-linux-x64',
  'regxmllib-rs-linux-arm64',
  'regxmllib-rs-win32-x64',
  'regxmllib-rs-win32-arm64',
];

interface PackageManifest {
  name?: string;
  version?: string;
  optionalDependencies?: Record<string, string>;
}

const SCOPE = '@regxmllib-rs/';

let failed = false;
for (const pkg of packages) {
  const manifestPath = path.join(root, pkg, 'package.json');
  if (!fs.existsSync(manifestPath)) {
    console.error(`[check-packages] Missing ${manifestPath}`);
    failed = true;
    continue;
  }
  const manifest: PackageManifest = JSON.parse(fs.readFileSync(manifestPath, 'utf8'));
  if (!manifest.name || !manifest.version) {
    console.error(`[check-packages] Invalid manifest: ${manifestPath}`);
    failed = true;
  }
  for (const file of ['LICENSE', 'THIRD-PARTY-NOTICES']) {
    if (!fs.existsSync(path.join(root, pkg, file))) {
      console.error(`[check-packages] Missing ${file} in ${pkg} (copy it from the repository root)`);
      failed = true;
    }
  }
}

// The launcher must only point at platform packages that live in this
// workspace, under our own scope, at the launcher's own version. A name the
// launcher points at but nobody publishes can be claimed by anyone, and npm
// would then install that package for every user on that platform.
const read = (dir: string): PackageManifest =>
  JSON.parse(fs.readFileSync(path.join(root, dir, 'package.json'), 'utf8'));
const launcher = read('regxmllib-rs');
const platformNames = new Map(packages.slice(1).map((dir) => [read(dir).name, read(dir)]));
const deps = launcher.optionalDependencies ?? {};
for (const [name, version] of Object.entries(deps)) {
  if (!name.startsWith(SCOPE)) {
    console.error(`[check-packages] ${name} is not under ${SCOPE}; unscoped names can be claimed by others`);
    failed = true;
  }
  const pkg = platformNames.get(name);
  if (!pkg) {
    console.error(`[check-packages] launcher depends on ${name}, which is not a package in this workspace`);
    failed = true;
  } else if (version !== launcher.version || pkg.version !== launcher.version) {
    console.error(`[check-packages] ${name}: launcher wants ${version}, package is ${pkg.version}, launcher is ${launcher.version}`);
    failed = true;
  }
}
for (const name of platformNames.keys()) {
  if (name && !(name in deps)) {
    console.error(`[check-packages] ${name} is not in the launcher's optionalDependencies`);
    failed = true;
  }
}
const launcherSource = fs.readFileSync(path.join(root, 'regxmllib-rs', 'bin', 'regxmllib.js'), 'utf8');
for (const name of Object.keys(deps)) {
  if (!launcherSource.includes(`'${name}'`)) {
    console.error(`[check-packages] bin/regxmllib.js does not map any platform to ${name}`);
    failed = true;
  }
}

if (failed) process.exit(1);
console.log('[check-packages] OK');
