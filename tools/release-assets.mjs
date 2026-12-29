import { createHash } from 'node:crypto';
import { appendFileSync, copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { basename, join } from 'node:path';

const config = JSON.parse(readFileSync('apps/desktop/src-tauri/tauri.conf.json', 'utf8'));
const KNOWN_INSTALLER_EXTENSIONS = ['.exe', '.msi', '.zip', '.deb', '.AppImage', '.rpm', '.dmg'];
const MODES = ['all', 'windows-rpm', 'rpm-only', 'windows-only'];
// The pre-release label chooses the packages.
const LABEL_MODES = { beta: 'rpm-only', win: 'windows-only', test: 'windows-rpm' };
// Platforms that must be complete before a release is published. macOS (untested) is optional:
// a missing macOS runner must not block the Windows and Linux packages.
const REQUIRED_PLATFORMS = { all: ['windows-x64', 'linux-x64'], 'windows-rpm': ['windows-x64', 'linux-x64'], 'rpm-only': ['linux-x64'], 'windows-only': ['windows-x64'] };
const escapeRegExp = text => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

/** Package formats of one platform. The portable .zip comes with every Windows build. */
function formats(mode, platform, prerelease) {
  if (platform === 'windows-x64') return mode === 'all' && !prerelease ? ['.exe', '.msi', '.zip'] : ['.exe', '.zip'];
  if (platform === 'linux-x64') return mode === 'all' ? ['.deb', '.AppImage', '.rpm'] : ['.rpm'];
  return ['.dmg'];
}
/** Name of a published file. */
const assetName = (platform, ext) => `McFlyConnect-${config.version}-${platform}${ext === '.zip' ? '-portable' : ''}${ext}`;

/** What a run builds: from its tag, else (manual run) from the version of tauri.conf.json. */
function plan(env) {
  const version = env.GITHUB_REF?.startsWith('refs/tags/') ? env.GITHUB_REF_NAME.replace(/^v/, '') : config.version;
  const prerelease = version.includes('-');
  let mode = env.INPUT_PACKAGES || 'auto';
  if (mode === 'auto') {
    if (!prerelease) mode = 'all';
    else {
      const label = version.slice(version.indexOf('-') + 1).split('.')[0];
      mode = env.PRERELEASE_DEFAULT || (Object.hasOwn(LABEL_MODES, label) ? LABEL_MODES[label] : undefined);
      if (!mode) throw new Error(`Unknown pre-release label '${label}' in ${version} (use -beta.N, -win.N or -test.N)`);
    }
  }
  if (!MODES.includes(mode)) throw new Error(`Unknown package mode: ${mode}`);
  // An MSI only accepts numeric pre-release identifiers: a pre-release never builds one.
  const windows = { runner: 'windows-latest', platform: 'windows-x64', bundles: mode === 'all' && !prerelease ? 'nsis,msi' : 'nsis' };
  const linux = { runner: 'ubuntu-22.04', platform: 'linux-x64', bundles: mode === 'all' ? 'deb,appimage,rpm' : 'rpm' };
  const mac = [{ runner: 'macos-15', platform: 'macos-arm64', bundles: 'dmg' }, { runner: 'macos-15-intel', platform: 'macos-x64', bundles: 'dmg' }];
  const matrix = { all: [windows, linux, ...mac], 'windows-rpm': [windows, linux], 'rpm-only': [linux], 'windows-only': [windows] }[mode];
  return { mode, prerelease, matrix };
}

if (process.argv[2] === 'plan') {
  const result = plan(process.env);
  const lines = `mode=${result.mode}\nprerelease=${result.prerelease}\nmatrix=${JSON.stringify(result.matrix)}\n`;
  if (process.env.GITHUB_OUTPUT) appendFileSync(process.env.GITHUB_OUTPUT, lines);
  process.stdout.write(lines);
} else if (process.argv[2] === 'check-version') {
  const tag = process.env.GITHUB_REF_NAME;
  const frontend = JSON.parse(readFileSync('apps/desktop/package.json', 'utf8'));
  const cargo = readFileSync('Cargo.toml', 'utf8').match(/\[workspace.package\]\s+version = "([^"]+)"/)[1];
  if (tag !== `v${config.version}` || frontend.version !== config.version || cargo !== config.version) {
    throw new Error('Tag, Tauri, Cargo, and frontend versions must match');
  }
} else if (process.argv[2] === 'collect') {
  const platform = process.argv[3];
  if (!['windows-x64', 'linux-x64', 'macos-arm64', 'macos-x64'].includes(platform)) throw new Error('Unknown platform');
  // "all": every package of the platform. "rpm-only": pre-releases publish only the Linux RPM.
  const prerelease = config.version.includes('-');
  const label = /-([a-z]+)\.\d+$/.exec(config.version)?.[1];
  const mode = process.env.RELEASE_PACKAGES || (prerelease ? (LABEL_MODES[label] ?? 'rpm-only') : 'all');
  if (!MODES.includes(mode)) throw new Error(`Unknown RELEASE_PACKAGES value: ${mode}`);
  if (mode === 'rpm-only' && platform !== 'linux-x64') throw new Error('An rpm-only release builds linux-x64 only');
  if (mode === 'windows-only' && platform !== 'windows-x64') throw new Error('A windows-only release builds windows-x64 only');
  if (mode === 'windows-rpm' && !['windows-x64', 'linux-x64'].includes(platform)) throw new Error('A windows-rpm release builds windows-x64 and linux-x64 only');
  // The experimental RDP helper ships in every package next to the VNC helper.
  const helperDir = 'apps/desktop/src-tauri/helpers';
  const suffix = platform.startsWith('windows') ? '.exe' : '';
  const helpers = ['vnc', 'rdp'].map(name => `mcflyconnect-${name}-helper${suffix}`);
  if (helpers.some(helper => !existsSync(join(helperDir, helper)))) throw new Error('Invalid helper staging: the VNC and RDP helpers are both required');
  const extensions = formats(mode, platform, prerelease);
  function walk(dir) {
    return readdirSync(dir, { withFileTypes: true }).flatMap(entry => {
      // Tauri leaves its AppImage build tools (linuxdeploy*.AppImage) in appimage/tools.
      if (entry.isDirectory() && entry.name === 'tools' && basename(dir) === 'appimage') return [];
      return entry.isDirectory() ? walk(join(dir, entry.name)) : [join(dir, entry.name)];
    });
  }
  const all = walk(process.argv[4] ?? 'target/release/bundle');
  const unexpected = all.find(path => KNOWN_INSTALLER_EXTENSIONS.some(ext => path.endsWith(ext)) && !extensions.some(ext => path.endsWith(ext)));
  if (unexpected) throw new Error(`Unexpected installer for this release (${mode}, ${platform}): ${basename(unexpected)}`);
  const files = all.filter(path => extensions.some(ext => path.endsWith(ext)));
  if (extensions.some(ext => files.filter(path => path.endsWith(ext)).length !== 1)) {
    throw new Error(`Expected exactly one installer per format: ${extensions.join(', ')}. Found: ${files.map(path => path.replaceAll('\\', '/')).join(', ') || 'none'}`);
  }
  const stem = `${config.productName}_${config.version}`;
  const core = escapeRegExp(config.version.split('-')[0]);
  const rpmName = prerelease
    ? new RegExp(`^${escapeRegExp(config.productName)}-${core}[-~_.][A-Za-z0-9._~-]*-1\\.x86_64\\.rpm$`)
    : `${config.productName}-${config.version}-1.x86_64.rpm`;
  // NSIS: McFlyConnect_<version>_x64-setup.exe, the Tauri 2 pattern (see docs/release/packaging.md).
  const names = { '.exe': `${stem}_x64-setup.exe`, '.msi': `${stem}_x64_en-US.msi`, '.zip': `${stem}_x64-portable.zip`, '.deb': `${stem}_amd64.deb`, '.AppImage': `${stem}_amd64.AppImage`, '.rpm': rpmName, '.dmg': `${stem}_${platform === 'macos-arm64' ? 'aarch64' : 'x64'}.dmg` };
  const expectedNames = extensions.map(ext => names[ext]);
  for (const path of files) {
    if (!expectedNames.some(expected => expected instanceof RegExp ? expected.test(basename(path)) : expected === basename(path))) {
      throw new Error(`Installer name does not match ${platform} product, version or architecture: ${basename(path)}`);
    }
  }
  const out = process.argv[5] ?? 'target/release-assets';
  if (existsSync(out)) {
    const stale = readdirSync(out).find(name => name.startsWith('McFlyConnect-') && !name.startsWith(`McFlyConnect-${config.version}-`));
    if (stale) throw new Error(`Release output contains a different version: ${stale}`);
  }
  mkdirSync(out, { recursive: true });
  const checksums = files.map(path => {
    const name = assetName(platform, extensions.find(ext => path.endsWith(ext)));
    copyFileSync(path, join(out, name));
    return `${createHash('sha256').update(readFileSync(path)).digest('hex')}  ${basename(name)}`;
  });
  writeFileSync(join(out, `SHA256SUMS-${platform}.txt`), `${checksums.sort((x, y) => (x.split('  ')[1] < y.split('  ')[1] ? -1 : 1)).join('\n')}\n`);
} else if (process.argv[2] === 'stage-portable') {
  // Lay out the Windows portable folder; the workflow then zips it. portable.flag makes the
  // application keep its data in portable-data, next to the executable.
  const release = process.argv[3] ?? 'target/release';
  const out = process.argv[4] ?? 'target/portable/McFlyConnect';
  if (existsSync(out)) throw new Error(`Portable staging already exists: ${out}`);
  const helpers = ['vnc', 'rdp'].map(name => `mcflyconnect-${name}-helper.exe`);
  const sources = [[join(release, 'mcflyconnect.exe'), 'mcflyconnect.exe'], ['LICENSE', 'LICENSE'], ['NOTICE', 'NOTICE'],
    ...helpers.map(name => [join('apps/desktop/src-tauri/helpers', name), join('helpers', name)])];
  const missing = sources.find(([source]) => !existsSync(source));
  if (missing) throw new Error(`Missing file for the portable package: ${missing[0]}`);
  mkdirSync(join(out, 'helpers'), { recursive: true });
  for (const [source, target] of sources) copyFileSync(source, join(out, target));
  writeFileSync(join(out, 'portable.flag'), 'Keep this file: it makes McFlyConnect store its data in the portable-data folder.\r\nGardez ce fichier : grace a lui, McFlyConnect range ses donnees dans le dossier portable-data.\r\n');
} else if (process.argv[2] === 'check-complete') {
  // Before publishing: every required package must be there; missing macOS ones are only reported.
  const dir = process.argv[3] ?? 'release-assets';
  const mode = process.env.RELEASE_PACKAGES;
  if (!MODES.includes(mode)) throw new Error(`Unknown RELEASE_PACKAGES value: ${mode}`);
  const prerelease = config.version.includes('-');
  const absent = platforms => platforms.flatMap(platform => [...formats(mode, platform, prerelease).map(ext => assetName(platform, ext)), `SHA256SUMS-${platform}.txt`])
    .filter(name => !existsSync(join(dir, name)));
  const required = absent(REQUIRED_PLATFORMS[mode]);
  if (required.length) throw new Error(`Required release files are missing: ${required.join(', ')}`);
  const macos = mode === 'all' ? absent(['macos-arm64', 'macos-x64']).filter(name => name.endsWith('.dmg')) : [];
  if (process.env.GITHUB_OUTPUT) appendFileSync(process.env.GITHUB_OUTPUT, `missing-macos=${macos.join(' ')}\n`);
  process.stdout.write(macos.length ? `Published without: ${macos.join(', ')}\n` : 'Every package is present\n');
} else if (process.argv[2] === 'merge-checksums') {
  // Merge the per-platform manifests of a release directory into one SHA256SUMS.txt
  // and check that every listed file is present and matches its hash.
  const dir = process.argv[3] ?? 'release-assets';
  const manifests = readdirSync(dir).filter(name => /^SHA256SUMS-.+\.txt$/.test(name)).sort();
  if (manifests.length === 0) throw new Error('No per-platform checksum manifest found');
  const lines = manifests.flatMap(name => readFileSync(join(dir, name), 'utf8').trim().split('\n'));
  const listed = new Set();
  for (const line of lines) {
    const [hash, file] = line.split('  ');
    if (!/^[0-9a-f]{64}$/.test(hash) || !file || listed.has(file)) throw new Error(`Invalid or duplicate checksum entry: ${line}`);
    if (!existsSync(join(dir, file))) throw new Error(`Checksummed file is missing: ${file}`);
    if (createHash('sha256').update(readFileSync(join(dir, file))).digest('hex') !== hash) throw new Error(`Checksum mismatch: ${file}`);
    listed.add(file);
  }
  const unlisted = readdirSync(dir).find(name => !name.startsWith('SHA256SUMS') && !listed.has(name));
  if (unlisted) throw new Error(`Release file without checksum: ${unlisted}`);
  writeFileSync(join(dir, 'SHA256SUMS.txt'), `${lines.join('\n')}\n`);
} else {
  throw new Error('Use plan, check-version, collect <platform>, stage-portable, check-complete <dir> or merge-checksums <dir>');
}
