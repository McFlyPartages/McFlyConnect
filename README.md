[English](README.md) · [Français](README.fr.md)

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="branding/banners/github-banner.png">
  <img src="docs/branding/theme-clair/github/McFlyConnect-GitHub-banner-light.png" alt="McFlyConnect — Remote Access • System Management" width="100%" />
</picture>

**Remote Access • System Management**

[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
![Platforms: Windows, Linux](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux-informational)

</div>

**McFlyConnect is free, and it will stay that way.**

McFlyConnect is a desktop client for remote access and system administration. It brings SSH, file transfer, remote desktop and serial access into one window, with a password-protected vault for your credentials and SSH keys.

McFlyConnect started as a fork of [MobaRust](https://github.com/OthmaneBlial/MobaRust) by Othmane Blial, but it no longer has anything to do with it: it has been adapted to its author's own needs, with a great many deep changes. The author still thanks the MobaRust project for its base work. McFlyConnect does not take in the future changes of MobaRust and moves further away from it with every commit (see [McFlyConnect vs MobaRust](#mcflyconnect-vs-mobarust)).

<img src="docs/screenshots/main-window-dark.png" alt="McFlyConnect main window in the dark theme: collapsible sections (Homelab, Lab, Network, Production open, Storage collapsed) with SSH, RDP and VNC sessions and service icons in the left sidebar, and a local terminal on the right" width="100%" />

## What it does

- **Protocols**: SSH (with X11 forwarding), SFTP, SCP, RDP, VNC, Telnet, serial, and local terminals. On Windows, WSL distributions can be opened too.
- **Credential vault**: passwords and SSH private keys live in a vault protected by a password. Sessions refer to them by name; the interface never gets the secret back.
- **Sections**: the sidebar groups sessions into collapsible sections (sub-sections with `/`, drag and drop, rename, delete).
- **Encrypted package** (`.mcfpkg`): export and import sessions, sections, settings, snippets, macros and secrets as one encrypted file, to back up or move to another computer.
- **Snippets and macros**: reusable commands, and macros made of typed actions that ask for your approval before they run.
- **Themes and language**: dark and light themes, interface in English or French.

RDP is **experimental** and has not been tested against a real Windows server yet. Its helper is included in every published package. VNC is experimental too.

<img src="docs/screenshots/vault-light.png" alt="McFlyConnect in the light theme with the Credential vault dialog open: credential reference, masked secret, storage backend, and SSH private key import" width="100%" />

## McFlyConnect vs MobaRust

McFlyConnect was built on the MobaRust base, but it has been deeply modified, in its features as well as in its graphical interface. This table is meant to be an honest summary, not a ranking.

| | MobaRust (upstream) | McFlyConnect |
| --- | --- | --- |
| SSH, SFTP, tunnels, X11 forwarding, Telnet, serial, VNC, local terminals | Yes | Inherited |
| Known-hosts checking, MobaXterm and OpenSSH import | Yes | Inherited |
| Credential vault | Platform keyring, plus an encrypted portable vault in portable mode | Encrypted vault (Argon2id, AES-256-GCM) with automatic lock; SSH private keys can be stored in it (`vault:<reference>`) |
| RDP | Experimental, kept out of installers | Experimental; certificate pinning, and the helper is included in every package |
| Sidebar sections | Folders | Collapsible sections with drag and drop and per-session icons |
| Full export and import (sessions, sections, settings, snippets, macros, and the vault's keys and secrets) in one encrypted package, which makes changing computers easier | Partial: sessions and settings can be exported and imported as two separate JSON files, without secrets (snippets and macros are not part of them) | One encrypted `.mcfpkg` package with everything, secrets included |
| Interface language | English | English and French |
| Look | Upstream theme | McFlyConnect graphic identity, dark and light themes |
| Target platforms | Mainly tested on macOS | Windows and Linux (macOS builds still come from the inherited workflow) |

McFlyConnect is a fork that has completely broken away from the future changes of MobaRust. Many thanks to Othmane Blial and the contributors of MobaRust for the base work.

## Security

The full model is in the [threat model](docs/security/threat-model.md). In short:

- **SSH host keys**: an unknown server is never trusted silently. You compare its fingerprint and choose to trust it; a changed key is refused.
- **Vault**: the encrypted vault is the default way to keep secrets (AES-256-GCM, key derived from your passphrase by Argon2id); it locks itself after inactivity and its key is wiped from memory. The operating-system keyring is an advanced, not recommended option.
- **Encrypted package**: `.mcfpkg` files use the same scheme (Argon2id and AES-256-GCM), with their own password.
- **No automatic update**: the application never downloads or installs an update; it can only tell you that a new version exists. By default it checks once at launch (at most every 24 hours, a single HTTPS request to `api.github.com` carrying only the version number); you can turn this off and use the manual **Check for updates now** button. Beta versions are only offered if you tick **Include pre-releases (beta)** (off by default).
- **Isolated helpers**: RDP and VNC run in separate helper processes. Secrets reach them through a native channel, not through the interface.

### Past advisory: RUSTSEC-2023-0071 (fixed)

The RDP helper depends on IronRDP, which pulls in `picky` and a pre-release of the `rsa` crate. That crate is affected by [RUSTSEC-2023-0071](https://rustsec.org/advisories/RUSTSEC-2023-0071) (the "Marvin" attack): a timing leak when an RSA **private key** is used to decrypt.

- The RDP client does not decrypt with a private key whose timing an attacker could measure, so we think the practical exposure is null or very low. This is our assessment, not a formal proof.
- The helper has since been updated to a newer IronRDP (stable `rsa` 0.10 through `picky` 7.0.1): `cargo audit` no longer reports this advisory, and no ignore remains.
- RDP nevertheless stays experimental. The author tested it from Fedora to Windows (connection and typing work); the clipboard is unavailable and the RDS gateway is untested. Its helper is included in the published packages.

The up-to-date status is in [SECURITY.md](SECURITY.md) and in the [dependency audit](docs/security/dependency-audit.md). To report a vulnerability, follow [SECURITY.md](SECURITY.md).

## Using the vault

1. **Create the vault.** The vault is the default way to keep secrets: at the first launch, McFlyConnect offers to create it. Choose a passphrase of at least 12 characters and click **Create vault**. The vault is a single file protected by that passphrase; copy it to another computer to move it (same passphrase). **If you lose the passphrase, your secrets are lost: export a package regularly.** The operating-system keyring (Keychain, Credential Manager or Secret Service) remains an advanced, not recommended option, and a migration moves the secrets it holds into the vault.
2. **Add a secret.** Open **Credential vault**. Type a reference of your choice (letters, numbers, dots, dashes and underscores), for example `web-prod`, type the secret, check the **Storage backend** (**Encrypted vault (recommended)**, the default) and click **Save secret**. Secrets are write-only: stored values are never shown again, you can only replace them or use **Delete reference**. For an SSH key, give the key file path under **SSH private key file** and click **Import key file into vault**; it is stored under the reference above.
3. **Use it in a session.** For a key, set the session's private key path to `vault:<reference>`, for example `vault:deploy-key`. For a password, enter the reference as the vault password reference.
4. **Lock and unlock.** The padlock at the top (or **Lock vault**) releases the key from memory; the vault also locks itself after 15 minutes of inactivity by default (configurable). Unlocking asks for the passphrase again.
5. **Back up.** Use **Export package…** (with a package password) to save sessions and secrets in a `.mcfpkg` file, and **Import package…** to restore them. Exporting needs an unlocked vault.

## Install

### Download

Installers are published on the [Releases page](https://github.com/McFlyPartages/McFlyConnect/releases) when a version is released. Versions look like `26.12.0` (see [versioning](docs/release/versioning.md)); a pre-release only contains the package of its label (`-beta.N`: the RPM, `-win.N`: the Windows installer and the portable `.zip`). Each release contains:

| System | Files |
| --- | --- |
| Windows, 64-bit | Installer `.exe` (NSIS) and `.msi`; portable `.zip` |
| Debian and Ubuntu, x64 | `.deb` |
| Other Linux, x64 | AppImage |
| Fedora and other RPM-based systems, x64 | `.rpm` |
| macOS (Apple silicon and Intel) | `.dmg`: built by the release workflow but **not tested** |

Every release also has checksum files (`SHA256SUMS.txt` for all files, plus one per platform). To verify a download on Linux, run `sha256sum -c --ignore-missing SHA256SUMS.txt` in the folder that holds it; on Windows, compare the output of `Get-FileHash` with the matching line. The checksums detect a corrupted download, they are not a publisher signature, and the installers are not signed, so your system may show a warning.

The experimental RDP helper is included in every package.

The portable Windows version runs without installation and keeps its data in its own folder: see the [user guide](docs/user-guide/en/01-premiers-pas.md#portable-version-windows). A Flatpak is under consideration.

### Build from source

You need Rust 1.90 or newer, Node.js 22, pnpm 10 and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). On Debian and Ubuntu, the CI installs `libwebkit2gtk-4.1-dev`, `build-essential`, `libxdo-dev`, `libssl-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev` and `patchelf`.

```bash
git clone https://github.com/McFlyPartages/McFlyConnect.git
cd McFlyConnect
pnpm --dir apps/desktop install --frozen-lockfile
pnpm --dir apps/desktop tauri dev
```

To build a package, run `pnpm tauri build --bundles rpm` (or `deb`, `appimage`) from `apps/desktop`. To include the experimental RDP helper in a package you build yourself, set `MCFLYCONNECT_BUNDLE_EXPERIMENTAL_RDP=1` before the command (the release workflow does).

Run `cargo xtask check` before sending a change; see [CONTRIBUTING.md](CONTRIBUTING.md).

## Documentation

The [user guide](docs/user-guide/en/index.md) covers installation, sessions, protocols, the vault, snippets and macros, packages and settings. See also: [keyboard shortcuts](docs/keyboard-shortcuts.md), [architecture](docs/architecture.md), [roadmap (inherited from MobaRust)](ROADMAP.md).

## Support the project

McFlyConnect is free. If it is useful to you and you wish to help, you can support it here:

<a href="https://ko-fi.com/mcflypartages"><img src="https://storage.ko-fi.com/cdn/kofi3.png?v=3" alt="Support on Ko-fi" height="36" /></a> <a href="https://fr.tipeee.com/mcflypartages"><img src="docs/assets/support-tipeee.svg" alt="Support on Tipeee" height="36" /></a>

**Follow me**: [website](https://mcflypartages.fr/) · [Mastodon](https://mastodon.social/@McFlyPartages) · [Facebook](https://www.facebook.com/McFlyPartages) · [X](https://x.com/McFlyPartages)

## License and attribution

McFlyConnect is licensed under the [Apache License 2.0](LICENSE). It originates from a fork of [MobaRust](https://github.com/OthmaneBlial/MobaRust) by Othmane Blial. The [NOTICE](NOTICE) file keeps the copyright and attribution notices, including those of the vendored `russh` and `russh-sftp`.

McFlyConnect is independent and not affiliated with Mobatek or MobaXterm.
