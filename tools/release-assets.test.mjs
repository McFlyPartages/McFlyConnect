import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { existsSync, mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const script = fileURLToPath(new URL('./release-assets.mjs', import.meta.url));
function fixture(run) {
  const cwd = mkdtempSync(join(tmpdir(), 'mcflyconnect-release-test-'));
  const put = (name, content) => {
    const destination = join(cwd, name);
    mkdirSync(resolve(destination, '..'), { recursive: true });
    writeFileSync(destination, content);
  };
  // The CI job exports RELEASE_PACKAGES (and GITHUB_*) for the real collect step: the fixture
  // must not inherit them, only what a test passes explicitly.
  const invokeEnv = (env, ...args) => {
    const base = { ...process.env, GITHUB_REF_NAME: 'v0.1.0' };
    delete base.RELEASE_PACKAGES;
    return spawnSync(process.execPath, [script, ...args], { cwd, encoding: 'utf8', env: { ...base, ...env } });
  };
  const invoke = (...args) => invokeEnv({}, ...args);
  try {
    put('apps/desktop/src-tauri/tauri.conf.json', '{"productName":"McFlyConnect","version":"0.1.0"}');
    put('apps/desktop/package.json', '{"version":"0.1.0"}');
    put('Cargo.toml', '[workspace.package]\nversion = "0.1.0"\n');
    run({ cwd, put, invoke, invokeEnv });
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
}

test('release rejects inconsistent versions', () => fixture(({ put, invoke }) => {
  assert.equal(invoke('check-version').status, 0);
  put('apps/desktop/package.json', '{"version":"0.2.0"}');
  assert.notEqual(invoke('check-version').status, 0);
}));

test('Linux release requires all three installers and hashes the delivered bytes', () => fixture(({ cwd, put, invoke }) => {
  put('apps/desktop/src-tauri/helpers/mcflyconnect-vnc-helper', 'helper');
  put('apps/desktop/src-tauri/helpers/mcflyconnect-rdp-helper', 'helper');
  put('target/release/bundle/deb/McFlyConnect_0.1.0_amd64.deb', 'debian-package');
  assert.notEqual(invoke('collect', 'linux-x64').status, 0);
  put('target/release/bundle/appimage/McFlyConnect_0.1.0_amd64.AppImage', 'appimage-package');
  assert.notEqual(invoke('collect', 'linux-x64').status, 0);
  put('target/release/bundle/rpm/McFlyConnect-0.1.0-1.x86_64.rpm', 'rpm-package');
  assert.equal(invoke('collect', 'linux-x64').status, 0);
  const manifest = readFileSync(join(cwd, 'target/release-assets/SHA256SUMS-linux-x64.txt'), 'utf8');
  for (const line of manifest.trim().split('\n')) {
    const [hash, name] = line.split('  ');
    const bytes = readFileSync(join(cwd, 'target/release-assets', name));
    assert.equal(hash, createHash('sha256').update(bytes).digest('hex'));
  }
  rmSync(join(cwd, 'apps/desktop/src-tauri/helpers/mcflyconnect-rdp-helper'));
  const missing = invoke('collect', 'linux-x64');
  assert.notEqual(missing.status, 0, 'the RDP helper is required in every package');
  assert.match(missing.stderr, /Invalid helper staging/);
}));

test('Windows collector preserves installer bytes and hashes the delivered file', () => fixture(({ cwd, put, invoke }) => {
  put('apps/desktop/src-tauri/helpers/mcflyconnect-vnc-helper.exe', 'helper');
  put('apps/desktop/src-tauri/helpers/mcflyconnect-rdp-helper.exe', 'helper');
  put('target/release/bundle/nsis/McFlyConnect_0.1.0_x64-setup.exe', 'windows-package');
  put('target/release/bundle/portable/McFlyConnect_0.1.0_x64-portable.zip', 'portable-package');
  assert.notEqual(invoke('collect', 'windows-x64').status, 0);
  put('target/release/bundle/msi/McFlyConnect_0.1.0_x64_en-US.msi', 'msi-package');
  assert.equal(invoke('collect', 'windows-x64').status, 0);
  const name = 'McFlyConnect-0.1.0-windows-x64.exe';
  assert.equal(readFileSync(join(cwd, 'target/release-assets', name), 'utf8'), 'windows-package');
  const msi = 'McFlyConnect-0.1.0-windows-x64.msi';
  assert.equal(readFileSync(join(cwd, 'target/release-assets', msi), 'utf8'), 'msi-package');
  assert.equal(readFileSync(join(cwd, 'target/release-assets/SHA256SUMS-windows-x64.txt'), 'utf8'),
    `${createHash('sha256').update('portable-package').digest('hex')}  McFlyConnect-0.1.0-windows-x64-portable.zip\n${createHash('sha256').update('windows-package').digest('hex')}  ${name}\n${createHash('sha256').update('msi-package').digest('hex')}  ${msi}\n`);
}));

test('collector rejects source product, version and architecture mismatches before writing', () => {
  const packages = {
    'windows-x64': ['McFlyConnect_0.1.0_x64-setup.exe', 'McFlyConnect_0.1.0_x64_en-US.msi', 'McFlyConnect_0.1.0_x64-portable.zip'],
    'linux-x64': ['McFlyConnect_0.1.0_amd64.deb', 'McFlyConnect_0.1.0_amd64.AppImage', 'McFlyConnect-0.1.0-1.x86_64.rpm'],
    'macos-arm64': ['McFlyConnect_0.1.0_aarch64.dmg'],
    'macos-x64': ['McFlyConnect_0.1.0_x64.dmg'],
  };
  for (const [platform, names] of Object.entries(packages)) {
    for (const name of names) {
      const wrongArch = name.replace(/amd64|aarch64|x86_64|x64/, platform === 'macos-arm64' ? 'x64'
        : ['.dmg', '.AppImage', '.rpm'].some(ext => name.endsWith(ext)) ? 'aarch64' : 'arm64');
      for (const wrongName of [name.replace('0.1.0', '0.0.9'), name.replace('McFlyConnect', 'OtherApp'), wrongArch]) {
        fixture(({ cwd, put, invoke }) => {
          put(`apps/desktop/src-tauri/helpers/mcflyconnect-vnc-helper${platform === 'windows-x64' ? '.exe' : ''}`, 'helper');
          put(`apps/desktop/src-tauri/helpers/mcflyconnect-rdp-helper${platform === 'windows-x64' ? '.exe' : ''}`, 'helper');
          for (const original of names) put(`target/release/bundle/${original === name ? wrongName : original}`, 'package-bytes');
          const result = invoke('collect', platform);
          assert.notEqual(result.status, 0, `${platform} must refuse ${wrongName}`);
          assert.match(result.stderr, /Installer name does not match/);
          assert.equal(existsSync(join(cwd, 'target/release-assets')), false);
          assert.equal(readFileSync(join(cwd, 'target/release/bundle', wrongName), 'utf8'), 'package-bytes');
        });
      }
    }
  }
});

test('macOS collector rejects an ARM DMG labeled as Intel', () => fixture(({ cwd, put, invoke }) => {
  put('apps/desktop/src-tauri/helpers/mcflyconnect-vnc-helper', 'helper');
  put('apps/desktop/src-tauri/helpers/mcflyconnect-rdp-helper', 'helper');
  put('target/release/bundle/dmg/McFlyConnect_0.1.0_aarch64.dmg', 'arm-package');
  assert.notEqual(invoke('collect', 'macos-x64').status, 0);
  assert.equal(invoke('collect', 'macos-arm64').status, 0);
  put('target/x86_64-apple-darwin/release/bundle/dmg/McFlyConnect_0.1.0_x64.dmg', 'intel-package');
  assert.equal(invoke('collect', 'macos-x64', 'target/x86_64-apple-darwin/release/bundle').status, 0);
  const manifest = readFileSync(join(cwd, 'target/release-assets/SHA256SUMS-macos-x64.txt'), 'utf8');
  assert.equal(manifest, `${createHash('sha256').update('intel-package').digest('hex')}  McFlyConnect-0.1.0-macos-x64.dmg\n`);
}));

test('Linux collector rejects duplicate formats before writing output', () => {
  for (const extension of ['.deb', '.AppImage', '.rpm']) fixture(({ cwd, put, invoke }) => {
    put('apps/desktop/src-tauri/helpers/mcflyconnect-vnc-helper', 'helper');
    put('apps/desktop/src-tauri/helpers/mcflyconnect-rdp-helper', 'helper');
    put(`target/release/bundle/first${extension}`, 'first-package');
    put(`target/release/bundle/second${extension}`, 'second-package');
    const result = invoke('collect', 'linux-x64');
    assert.notEqual(result.status, 0, `Two ${extension} files must not replace the required pair`);
    assert.match(result.stderr, /Expected exactly one installer per format/);
    assert.equal(existsSync(join(cwd, 'target/release-assets')), false);
    assert.equal(readFileSync(join(cwd, `target/release/bundle/first${extension}`), 'utf8'), 'first-package');
    assert.equal(readFileSync(join(cwd, `target/release/bundle/second${extension}`), 'utf8'), 'second-package');
  });
});

test('collector refuses stale installers without deleting them', () => fixture(({ cwd, put, invoke }) => {
  put('apps/desktop/src-tauri/helpers/mcflyconnect-vnc-helper', 'helper');
  put('apps/desktop/src-tauri/helpers/mcflyconnect-rdp-helper', 'helper');
  put('target/release/bundle/dmg/McFlyConnect_0.1.0_aarch64.dmg', 'current-package');
  put('target/release-assets/McFlyConnect-0.0.9-macos-arm64.dmg', 'old-package');
  assert.notEqual(invoke('collect', 'macos-arm64').status, 0);
  assert.equal(readFileSync(join(cwd, 'target/release-assets/McFlyConnect-0.0.9-macos-arm64.dmg'), 'utf8'), 'old-package');
  assert.equal(invoke('collect', 'macos-arm64', 'target/release/bundle', 'target/release-assets/v0.1.0').status, 0);
  assert.equal(readFileSync(join(cwd, 'target/release-assets/v0.1.0/McFlyConnect-0.1.0-macos-arm64.dmg'), 'utf8'), 'current-package');
}));

test('merge-checksums builds one verified SHA256SUMS.txt for every artifact', () => fixture(({ cwd, put, invoke }) => {
  const hash = text => createHash('sha256').update(text).digest('hex');
  put('rel/McFlyConnect-0.1.0-windows-x64.exe', 'exe');
  put('rel/McFlyConnect-0.1.0-linux-x64.rpm', 'rpm');
  put('rel/SHA256SUMS-windows-x64.txt', `${hash('exe')}  McFlyConnect-0.1.0-windows-x64.exe\n`);
  put('rel/SHA256SUMS-linux-x64.txt', `${hash('rpm')}  McFlyConnect-0.1.0-linux-x64.rpm\n`);
  assert.equal(invoke('merge-checksums', 'rel').status, 0);
  assert.equal(readFileSync(join(cwd, 'rel/SHA256SUMS.txt'), 'utf8'),
    `${hash('rpm')}  McFlyConnect-0.1.0-linux-x64.rpm\n${hash('exe')}  McFlyConnect-0.1.0-windows-x64.exe\n`);
  put('rel/McFlyConnect-0.1.0-linux-x64.deb', 'unlisted');
  assert.notEqual(invoke('merge-checksums', 'rel').status, 0, 'an artifact without checksum must be refused');
  rmSync(join(cwd, 'rel/McFlyConnect-0.1.0-linux-x64.deb'));
  put('rel/McFlyConnect-0.1.0-windows-x64.exe', 'tampered');
  assert.notEqual(invoke('merge-checksums', 'rel').status, 0, 'a modified artifact must be refused');
}));

test('a pre-release collects only the RPM and refuses any other installer', () => fixture(({ cwd, put, invoke }) => {
  put('apps/desktop/src-tauri/tauri.conf.json', '{"productName":"McFlyConnect","version":"0.1.1-beta.1"}');
  put('apps/desktop/src-tauri/helpers/mcflyconnect-vnc-helper', 'helper');
  put('apps/desktop/src-tauri/helpers/mcflyconnect-rdp-helper', 'helper');
  put('target/release/bundle/rpm/McFlyConnect-0.1.1-beta.1-1.x86_64.rpm', 'rpm-beta');
  assert.equal(invoke('collect', 'linux-x64').status, 0);
  assert.equal(readFileSync(join(cwd, 'target/release-assets/McFlyConnect-0.1.1-beta.1-linux-x64.rpm'), 'utf8'), 'rpm-beta');
  assert.match(readFileSync(join(cwd, 'target/release-assets/SHA256SUMS-linux-x64.txt'), 'utf8'), /McFlyConnect-0\.1\.1-beta\.1-linux-x64\.rpm\n$/);
  const other = invoke('collect', 'windows-x64');
  assert.notEqual(other.status, 0, 'no Windows package for a pre-release');
  assert.match(other.stderr, /rpm-only/);
  put('target/release/bundle/deb/McFlyConnect_0.1.1-beta.1_amd64.deb', 'debian-package');
  rmSync(join(cwd, 'target/release-assets'), { recursive: true });
  const unexpected = invoke('collect', 'linux-x64');
  assert.notEqual(unexpected.status, 0);
  assert.match(unexpected.stderr, /Unexpected installer/);
  assert.equal(existsSync(join(cwd, 'target/release-assets')), false);
}));

test('RELEASE_PACKAGES widens a pre-release or narrows a stable release explicitly', () => fixture(({ put, invokeEnv }) => {
  put('apps/desktop/src-tauri/helpers/mcflyconnect-vnc-helper', 'helper');
  put('apps/desktop/src-tauri/helpers/mcflyconnect-rdp-helper', 'helper');
  put('target/release/bundle/rpm/McFlyConnect-0.1.0-1.x86_64.rpm', 'rpm');
  assert.notEqual(invokeEnv({}, 'collect', 'linux-x64').status, 0, 'stable defaults to all packages');
  assert.equal(invokeEnv({ RELEASE_PACKAGES: 'rpm-only' }, 'collect', 'linux-x64').status, 0);
  assert.notEqual(invokeEnv({ RELEASE_PACKAGES: 'everything' }, 'collect', 'linux-x64', 'target/release/bundle', 'out2').status, 0);
}));

test('every Windows installer carries the full YY.M.N version', () => fixture(({ cwd, put, invoke }) => {
  put('apps/desktop/src-tauri/tauri.conf.json', '{"productName":"McFlyConnect","version":"26.12.0"}');
  put('apps/desktop/src-tauri/helpers/mcflyconnect-vnc-helper.exe', 'helper');
  put('apps/desktop/src-tauri/helpers/mcflyconnect-rdp-helper.exe', 'helper');
  put('target/release/bundle/nsis/McFlyConnect_26.12.0_x64-setup.exe', 'exe');
  put('target/release/bundle/portable/McFlyConnect_26.12.0_x64-portable.zip', 'portable-package');
  put('target/release/bundle/msi/McFlyConnect_2026.12.0_x64_en-US.msi', 'old-scheme-name');
  assert.notEqual(invoke('collect', 'windows-x64').status, 0, 'a name with another version is refused');
  rmSync(join(cwd, 'target/release/bundle/msi/McFlyConnect_2026.12.0_x64_en-US.msi'));
  put('target/release/bundle/msi/McFlyConnect_26.12.0_x64_en-US.msi', 'msi');
  assert.equal(invoke('collect', 'windows-x64').status, 0);
  assert.equal(readFileSync(join(cwd, 'target/release-assets/McFlyConnect-26.12.0-windows-x64.msi'), 'utf8'), 'msi');
}));

test('Linux packages and a pre-release RPM accept the YY.M.N scheme', () => {
  fixture(({ cwd, put, invoke }) => {
    put('apps/desktop/src-tauri/tauri.conf.json', '{"productName":"McFlyConnect","version":"26.12.0"}');
    put('apps/desktop/src-tauri/helpers/mcflyconnect-vnc-helper', 'helper');
    put('apps/desktop/src-tauri/helpers/mcflyconnect-rdp-helper', 'helper');
    put('target/release/bundle/deb/McFlyConnect_26.12.0_amd64.deb', 'deb');
    put('target/release/bundle/appimage/McFlyConnect_26.12.0_amd64.AppImage', 'appimage');
    put('target/release/bundle/rpm/McFlyConnect-26.12.0-1.x86_64.rpm', 'rpm');
    assert.equal(invoke('collect', 'linux-x64').status, 0);
    assert.equal(readFileSync(join(cwd, 'target/release-assets/McFlyConnect-26.12.0-linux-x64.rpm'), 'utf8'), 'rpm');
  });
  fixture(({ cwd, put, invoke }) => {
    put('apps/desktop/src-tauri/tauri.conf.json', '{"productName":"McFlyConnect","version":"26.12.1-beta.1"}');
    put('apps/desktop/src-tauri/helpers/mcflyconnect-vnc-helper', 'helper');
    put('apps/desktop/src-tauri/helpers/mcflyconnect-rdp-helper', 'helper');
    put('target/release/bundle/rpm/McFlyConnect-26.12.1-beta.1-1.x86_64.rpm', 'rpm-beta');
    assert.equal(invoke('collect', 'linux-x64').status, 0);
    assert.ok(readFileSync(join(cwd, 'target/release-assets/McFlyConnect-26.12.1-beta.1-linux-x64.rpm')));
  });
});

test('the collector tests ignore RELEASE_PACKAGES exported by the CI job', () => {
  const previous = process.env.RELEASE_PACKAGES;
  process.env.RELEASE_PACKAGES = 'rpm-only';
  try {
    fixture(({ put, invoke }) => {
      put('apps/desktop/src-tauri/helpers/mcflyconnect-vnc-helper.exe', 'helper');
      put('apps/desktop/src-tauri/helpers/mcflyconnect-rdp-helper.exe', 'helper');
      put('target/release/bundle/nsis/McFlyConnect_0.1.0_x64-setup.exe', 'exe');
      put('target/release/bundle/portable/McFlyConnect_0.1.0_x64-portable.zip', 'portable-package');
      put('target/release/bundle/msi/McFlyConnect_0.1.0_x64_en-US.msi', 'msi');
      assert.equal(invoke('collect', 'windows-x64').status, 0, 'a stable Windows collect must not inherit rpm-only');
    });
  } finally {
    if (previous === undefined) delete process.env.RELEASE_PACKAGES; else process.env.RELEASE_PACKAGES = previous;
  }
});

test('a -win pre-release collects only the Windows NSIS installer', () => fixture(({ cwd, put, invoke, invokeEnv }) => {
  put('apps/desktop/src-tauri/tauri.conf.json', '{"productName":"McFlyConnect","version":"0.1.1-win.1"}');
  put('apps/desktop/src-tauri/helpers/mcflyconnect-vnc-helper.exe', 'helper');
  put('apps/desktop/src-tauri/helpers/mcflyconnect-rdp-helper.exe', 'helper');
  put('target/release/bundle/nsis/McFlyConnect_0.1.1-win.1_x64-setup.exe', 'nsis');
  put('target/release/bundle/portable/McFlyConnect_0.1.1-win.1_x64-portable.zip', 'portable-package');
  assert.equal(invoke('collect', 'windows-x64').status, 0, 'mode derived from the -win label');
  assert.equal(readFileSync(join(cwd, 'target/release-assets/McFlyConnect-0.1.1-win.1-windows-x64.exe'), 'utf8'), 'nsis');
  assert.match(readFileSync(join(cwd, 'target/release-assets/SHA256SUMS-windows-x64.txt'), 'utf8'), /McFlyConnect-0\.1\.1-win\.1-windows-x64\.exe\n$/);
  rmSync(join(cwd, 'target/release-assets'), { recursive: true });
  put('target/release/bundle/msi/McFlyConnect_26.12.1_x64_en-US.msi', 'msi');
  const withMsi = invoke('collect', 'windows-x64');
  assert.notEqual(withMsi.status, 0, 'no MSI in a windows-only pre-release');
  assert.match(withMsi.stderr, /Unexpected installer/);
  rmSync(join(cwd, 'target/release/bundle/msi'), { recursive: true });
  put('target/release/bundle/rpm/McFlyConnect-0.1.1-win.1-1.x86_64.rpm', 'rpm');
  const withRpm = invoke('collect', 'windows-x64');
  assert.notEqual(withRpm.status, 0, 'no RPM in a windows-only pre-release');
  assert.match(withRpm.stderr, /Unexpected installer/);
  assert.notEqual(invoke('collect', 'linux-x64').status, 0, 'no Linux collection for a windows-only release');
  assert.match(invoke('collect', 'linux-x64').stderr, /windows-only/);
  assert.notEqual(invokeEnv({ RELEASE_PACKAGES: 'windows-only' }, 'collect', 'macos-arm64').status, 0);
}));

test('windows-only refuses a setup installer with another name or version', () => fixture(({ put, invoke }) => {
  put('apps/desktop/src-tauri/tauri.conf.json', '{"productName":"McFlyConnect","version":"0.1.1-win.1"}');
  put('apps/desktop/src-tauri/helpers/mcflyconnect-vnc-helper.exe', 'helper');
  put('apps/desktop/src-tauri/helpers/mcflyconnect-rdp-helper.exe', 'helper');
  put('target/release/bundle/nsis/McFlyConnect_0.1.0_x64-setup.exe', 'old');
  put('target/release/bundle/portable/McFlyConnect_0.1.1-win.1_x64-portable.zip', 'portable-package');
  const result = invoke('collect', 'windows-x64');
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /Installer name does not match/);
}));

test('plan derives the packages from the tag, or from the version on a manual run', () => fixture(({ put, invokeEnv }) => {
  const planFor = (version, env = {}) => {
    put('apps/desktop/src-tauri/tauri.conf.json', JSON.stringify({ productName: 'McFlyConnect', version }));
    const run = invokeEnv({ GITHUB_REF: 'refs/heads/main', GITHUB_REF_NAME: 'main', GITHUB_OUTPUT: '', INPUT_PACKAGES: 'auto', PRERELEASE_DEFAULT: '', ...env }, 'plan');
    if (run.status !== 0) return null;
    const out = Object.fromEntries(run.stdout.toString().trim().split('\n').map(line => [line.slice(0, line.indexOf('=')), line.slice(line.indexOf('=') + 1)]));
    return `${out.mode} ${JSON.parse(out.matrix).map(job => job.bundles).join(' ')}`;
  };
  assert.equal(planFor('26.12.1-win.1'), 'windows-only nsis');
  assert.equal(planFor('26.12.1-beta.1'), 'rpm-only rpm');
  assert.equal(planFor('26.12.2-test.1'), 'windows-rpm nsis rpm');
  assert.equal(planFor('26.12.1'), 'all nsis,msi deb,appimage,rpm dmg dmg');
  assert.equal(planFor('26.12.1-win.1', { INPUT_PACKAGES: 'all' }), 'all nsis deb,appimage,rpm dmg dmg', 'no MSI in a pre-release');
  assert.equal(planFor('26.12.1', { INPUT_PACKAGES: 'windows-rpm' }), 'windows-rpm nsis rpm');
  assert.equal(planFor('26.12.1', { GITHUB_REF: 'refs/tags/v26.12.2-test.1', GITHUB_REF_NAME: 'v26.12.2-test.1' }), 'windows-rpm nsis rpm');
  assert.equal(planFor('26.12.1-rc.1'), null);
}));

test('a -test pre-release collects the NSIS installer and the RPM', () => fixture(({ put, invoke }) => {
  put('apps/desktop/src-tauri/tauri.conf.json', '{"productName":"McFlyConnect","version":"26.12.2-test.1"}');
  for (const name of ['vnc', 'rdp']) {
    put(`apps/desktop/src-tauri/helpers/mcflyconnect-${name}-helper`, 'helper');
    put(`apps/desktop/src-tauri/helpers/mcflyconnect-${name}-helper.exe`, 'helper');
  }
  put('win/nsis/McFlyConnect_26.12.2-test.1_x64-setup.exe', 'nsis');
  put('win/portable/McFlyConnect_26.12.2-test.1_x64-portable.zip', 'portable-package');
  put('linux/rpm/McFlyConnect-26.12.2-test.1-1.x86_64.rpm', 'rpm');
  assert.equal(invoke('collect', 'windows-x64', 'win', 'out').status, 0);
  assert.equal(invoke('collect', 'linux-x64', 'linux', 'out').status, 0);
  assert.notEqual(invoke('collect', 'macos-x64', 'linux', 'out').status, 0);
}));

test('AppImage build tools are not installers, and a wrong count lists what was found', () => fixture(({ put, invoke }) => {
  put('apps/desktop/src-tauri/tauri.conf.json', '{"productName":"McFlyConnect","version":"26.12.0"}');
  put('apps/desktop/src-tauri/helpers/mcflyconnect-vnc-helper', 'helper');
  put('apps/desktop/src-tauri/helpers/mcflyconnect-rdp-helper', 'helper');
  put('b/deb/McFlyConnect_26.12.0_amd64.deb', 'deb');
  put('b/rpm/McFlyConnect-26.12.0-1.x86_64.rpm', 'rpm');
  put('b/appimage/tools/linuxdeploy-x86_64.AppImage', 'tool');
  const missing = invoke('collect', 'linux-x64', 'b', 'out');
  assert.notEqual(missing.status, 0);
  assert.match(missing.stderr.toString(), /Found: .*McFlyConnect_26\.12\.0_amd64\.deb/);
  put('b/appimage/McFlyConnect_26.12.0_amd64.AppImage', 'appimage');
  assert.equal(invoke('collect', 'linux-x64', 'b', 'out').status, 0);
}));

test('stage-portable lays out the Windows folder with its flag and both helpers', () => fixture(({ cwd, put, invoke }) => {
  put('target/release/mcflyconnect.exe', 'app');
  put('LICENSE', 'license');
  put('NOTICE', 'notice');
  put('apps/desktop/src-tauri/helpers/mcflyconnect-vnc-helper.exe', 'vnc');
  const missing = invoke('stage-portable');
  assert.notEqual(missing.status, 0, 'the RDP helper is required');
  assert.match(missing.stderr, /rdp-helper/);
  assert.equal(existsSync(join(cwd, 'target/portable')), false);
  put('apps/desktop/src-tauri/helpers/mcflyconnect-rdp-helper.exe', 'rdp');
  assert.equal(invoke('stage-portable').status, 0);
  const root = join(cwd, 'target/portable/McFlyConnect');
  assert.equal(readFileSync(join(root, 'mcflyconnect.exe'), 'utf8'), 'app');
  assert.equal(readFileSync(join(root, 'helpers/mcflyconnect-rdp-helper.exe'), 'utf8'), 'rdp');
  for (const name of ['portable.flag', 'LICENSE', 'NOTICE', 'helpers/mcflyconnect-vnc-helper.exe']) assert.ok(existsSync(join(root, name)), name);
}));

test('check-complete lets macOS be missing, never Windows or Linux', () => fixture(({ cwd, put, invokeEnv }) => {
  const check = (mode = 'all') => invokeEnv({ RELEASE_PACKAGES: mode, GITHUB_OUTPUT: join(cwd, 'output') }, 'check-complete', 'rel');
  const asset = suffix => put(`rel/McFlyConnect-0.1.0-${suffix}`, 'package');
  for (const suffix of ['windows-x64.exe', 'windows-x64.msi', 'windows-x64-portable.zip', 'linux-x64.deb', 'linux-x64.rpm']) asset(suffix);
  put('rel/SHA256SUMS-windows-x64.txt', 'sums');
  put('rel/SHA256SUMS-linux-x64.txt', 'sums');
  const incomplete = check();
  assert.notEqual(incomplete.status, 0);
  assert.match(incomplete.stderr, /linux-x64\.AppImage/);
  asset('linux-x64.AppImage');
  asset('macos-arm64.dmg');
  put('rel/SHA256SUMS-macos-arm64.txt', 'sums');
  assert.equal(check().status, 0);
  assert.equal(readFileSync(join(cwd, 'output'), 'utf8'), 'missing-macos=McFlyConnect-0.1.0-macos-x64.dmg\n');
  assert.equal(check('windows-only').status, 0);
  rmSync(join(cwd, 'rel/McFlyConnect-0.1.0-windows-x64-portable.zip'));
  assert.notEqual(check('windows-only').status, 0);
}));
