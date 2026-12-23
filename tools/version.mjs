// McFlyConnect version tooling: CalVer YY.M.N (two-digit year) with an optional -beta.K, -win.K or -test.K suffix
// (the label chooses the pre-release packages, see docs/release/versioning.md).
//   node tools/version.mjs check [--tag vX.Y.Z]   verify that every version place agrees
//   node tools/version.mjs set <version> [--dry-run]   update every version place (YY.M.N[-beta.K])
// See docs/release/versioning.md.
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const VERSION = /^([1-9]\d)\.([1-9]|1[0-2])\.(0|[1-9]\d*)(?:-(beta|win|test)\.([1-9]\d*))?$/;
const FIRST_YEAR = 26;
// Path crates of each Cargo.lock whose version follows the workspace version.
const WORKSPACE_CRATES = new Set([
  'mcflyconnect', 'mcflyconnect-benchmarks', 'mcflyconnect-core', 'mcflyconnect-network',
  'mcflyconnect-remote-desktop', 'mcflyconnect-serial', 'mcflyconnect-ssh', 'mcflyconnect-store',
  'mcflyconnect-telnet', 'mcflyconnect-vault', 'xtask',
]);
const LOCKFILES = ['Cargo.lock', 'tools/rdp-helper/Cargo.lock', 'tools/vnc-helper/Cargo.lock', 'fuzz/Cargo.lock'];
const TAURI_CONF = 'apps/desktop/src-tauri/tauri.conf.json';
const PACKAGE_JSON = 'apps/desktop/package.json';
const CARGO_TOML = 'Cargo.toml';

export function validateVersion(version) {
  const match = VERSION.exec(version);
  if (!match || Number(match[1]) < FIRST_YEAR) {
    throw new Error(`Invalid version "${version}": use YY.M.N or YY.M.N-beta.K / YY.M.N-win.K / YY.M.N-test.K (year on two digits, 26 or more; month 1 to 12; no leading zeros, for example 27.1.0, never 27.01.0)`);
  }
  return { year: Number(match[1]), month: Number(match[2]), counter: Number(match[3]), prerelease: match[4] ? `${match[4]}.${match[5]}` : null };
}

const read = (root, path) => readFileSync(join(root, path), 'utf8');

function currentVersions(root) {
  const found = {};
  found[TAURI_CONF] = JSON.parse(read(root, TAURI_CONF)).version;
  found[PACKAGE_JSON] = JSON.parse(read(root, PACKAGE_JSON)).version;
  found[CARGO_TOML] = /\[workspace\.package\][^[]*?\nversion = "([^"]+)"/.exec(read(root, CARGO_TOML))?.[1];
  for (const lock of LOCKFILES) {
    if (!existsSync(join(root, lock))) continue;
    for (const block of read(root, lock).split('\n\n')) {
      const name = /^name = "([^"]+)"/m.exec(block)?.[1];
      if (!WORKSPACE_CRATES.has(name) || /^source = /m.test(block)) continue;
      found[`${lock} ${name}`] = /^version = "([^"]+)"/m.exec(block)?.[1];
    }
  }
  return found;
}

export function checkVersions(root, tag) {
  const versions = currentVersions(root);
  const main = versions[TAURI_CONF];
  const problems = [];
  try { validateVersion(main); } catch (error) { problems.push(error.message); }
  for (const [place, value] of Object.entries(versions)) {
    const expected = main;
    if (value !== expected) problems.push(`${place}: found ${value ?? 'nothing'}, expected ${expected}`);
  }
  if (tag !== undefined && tag !== `v${main}`) problems.push(`tag ${tag} does not match version v${main}`);
  return { version: main, places: Object.keys(versions).length, problems };
}

function replaceOnce(text, pattern, replacement, place) {
  const matches = text.match(new RegExp(pattern.source, `${pattern.flags.replace('g', '')}g`)) ?? [];
  if (matches.length < 1) throw new Error(`Version line not found in ${place}`);
  return text.replace(pattern, replacement);
}

export function setVersion(root, version, { dryRun = false } = {}) {
  validateVersion(version);
  const writes = new Map();
  const edit = (path, change) => writes.set(path, change(writes.get(path) ?? read(root, path), path));
  edit(TAURI_CONF, (text, place) => replaceOnce(text, /^(\s*"version":\s*")[^"]+(")/m, `$1${version}$2`, place));
  edit(PACKAGE_JSON, (text, place) => replaceOnce(text, /^(\s*"version":\s*")[^"]+(")/m, `$1${version}$2`, place));
  edit(CARGO_TOML, (text, place) => replaceOnce(text, /(\[workspace\.package\][^[]*?\nversion = ")[^"]+(")/, `$1${version}$2`, place));
  for (const lock of LOCKFILES) {
    if (!existsSync(join(root, lock))) continue;
    edit(lock, text => text.split('\n\n').map(block => {
      const name = /^name = "([^"]+)"/m.exec(block)?.[1];
      if (!WORKSPACE_CRATES.has(name) || /^source = /m.test(block)) return block;
      return block.replace(/^(version = ")[^"]+(")/m, `$1${version}$2`);
    }).join('\n\n'));
  }
  if (!dryRun) for (const [path, text] of writes) writeFileSync(join(root, path), text);
  return { version, files: [...writes.keys()] };
}

if (import.meta.url === `file://${process.argv[1]}` || process.argv[1]?.endsWith('version.mjs')) {
  const [command, ...rest] = process.argv.slice(2);
  try {
    if (command === 'check') {
      const tagIndex = rest.indexOf('--tag');
      const result = checkVersions(process.cwd(), tagIndex >= 0 ? rest[tagIndex + 1] : undefined);
      if (result.problems.length) throw new Error(`Version check failed:\n  ${result.problems.join('\n  ')}`);
      console.log(`Version ${result.version} is consistent in ${result.places} places.`);
    } else if (command === 'set' && rest[0]) {
      const result = setVersion(process.cwd(), rest[0], { dryRun: rest.includes('--dry-run') });
      console.log(`${rest.includes('--dry-run') ? 'Would set' : 'Set'} version ${result.version} in ${result.files.length} files:\n  ${result.files.join('\n  ')}`);
    } else {
      throw new Error('Usage: node tools/version.mjs check [--tag vX.Y.Z] | set <YY.M.N[-beta.K]> [--dry-run]');
    }
  } catch (error) {
    console.error(error.message);
    process.exit(1);
  }
}
