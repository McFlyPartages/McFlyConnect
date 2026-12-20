import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { basename, join } from 'node:path';

const config = JSON.parse(readFileSync('apps/desktop/src-tauri/tauri.conf.json', 'utf8'));
const KNOWN_INSTALLER_EXTENSIONS = ['.exe', '.msi', '.deb', '.AppImage', '.rpm', '.dmg'];
const escapeRegExp = text => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

if (process.argv[2] === 'check-version') {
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
  // The pre-release label chooses the packages: -win.K = Windows installer, anything else (-beta.K) = RPM.
  const label = /-([a-z]+)\.\d+$/.exec(config.version)?.[1];
  const mode = process.env.RELEASE_PACKAGES || (prerelease ? (label === 'win' ? 'windows-only' : 'rpm-only') : 'all');
  if (!['all', 'rpm-only', 'windows-only'].includes(mode)) throw new Error(`Unknown RELEASE_PACKAGES value: ${mode}`);
  if (mode === 'rpm-only' && platform !== 'linux-x64') throw new Error('An rpm-only release builds linux-x64 only');
  if (mode === 'windows-only' && platform !== 'windows-x64') throw new Error('A windows-only release builds windows-x64 only');
  // The experimental RDP helper ships in every package next to the VNC helper.
  const helperDir = 'apps/desktop/src-tauri/helpers';
  const suffix = platform.startsWith('windows') ? '.exe' : '';
  const helpers = ['vnc', 'rdp'].map(name => `mcflyconnect-${name}-helper${suffix}`);
  if (helpers.some(helper => !existsSync(join(helperDir, helper)))) throw new Error('Invalid helper staging: the VNC and RDP helpers are both required');
  const extensions = mode === 'rpm-only' ? ['.rpm'] : mode === 'windows-only' ? ['.exe']
    : platform.startsWith('windows') ? ['.exe', '.msi'] : platform.startsWith('linux') ? ['.deb', '.AppImage', '.rpm'] : ['.dmg'];
  function walk(dir) {
    return readdirSync(dir, { withFileTypes: true }).flatMap(entry => entry.isDirectory() ? walk(join(dir, entry.name)) : [join(dir, entry.name)]);
  }
  const all = walk(process.argv[4] ?? 'target/release/bundle');
  const unexpected = all.find(path => KNOWN_INSTALLER_EXTENSIONS.some(ext => path.endsWith(ext)) && !extensions.some(ext => path.endsWith(ext)));
  if (unexpected) throw new Error(`Unexpected installer for this release (${mode}, ${platform}): ${basename(unexpected)}`);
  const files = all.filter(path => extensions.some(ext => path.endsWith(ext)));
  if (extensions.some(ext => files.filter(path => path.endsWith(ext)).length !== 1)) {
    throw new Error(`Expected exactly one installer per format: ${extensions.join(', ')}`);
  }
  const stem = `${config.productName}_${config.version}`;
  const core = escapeRegExp(config.version.split('-')[0]);
  const rpmName = prerelease
    ? new RegExp(`^${escapeRegExp(config.productName)}-${core}[-~_.][A-Za-z0-9._~-]*-1\\.x86_64\\.rpm$`)
    : `${config.productName}-${config.version}-1.x86_64.rpm`;
  // NSIS: McFlyConnect_<version>_x64-setup.exe, the Tauri 2 pattern (see docs/release/packaging.md).
  const expectedNames = mode === 'rpm-only' ? [rpmName]
    : mode === 'windows-only' ? [`${stem}_x64-setup.exe`]
    : platform === 'windows-x64' ? [`${stem}_x64-setup.exe`, `${stem}_x64_en-US.msi`]
      : platform === 'linux-x64' ? [`${stem}_amd64.deb`, `${stem}_amd64.AppImage`, rpmName]
        : [`${stem}_${platform === 'macos-arm64' ? 'aarch64' : 'x64'}.dmg`];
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
    const name = `McFlyConnect-${config.version}-${platform}${extensions.find(ext => path.endsWith(ext))}`;
    copyFileSync(path, join(out, name));
    return `${createHash('sha256').update(readFileSync(path)).digest('hex')}  ${basename(name)}`;
  });
  writeFileSync(join(out, `SHA256SUMS-${platform}.txt`), `${checksums.sort((x, y) => (x.split('  ')[1] < y.split('  ')[1] ? -1 : 1)).join('\n')}\n`);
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
  throw new Error('Use check-version, collect <platform> or merge-checksums <dir>');
}
