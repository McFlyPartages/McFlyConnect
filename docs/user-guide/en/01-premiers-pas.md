[English](01-premiers-pas.md) · [Français](../fr/01-premiers-pas.md)

# 1. Getting started

## Install

Installers are published on the project's [Releases page](https://github.com/McFlyPartages/McFlyConnect/releases) when a version is released.

| System | Format | Notes |
| --- | --- | --- |
| Windows, 64-bit | Installer (`.exe`) and `.msi` | Not signed: Windows may show a warning. |
| Windows, 64-bit, portable | `-portable.zip` | No installation, see [below](#portable-version-windows). |
| Debian and Ubuntu, x64 | `.deb` | |
| Other Linux, x64 | AppImage | Make it executable (`chmod +x`) and run it. |
| Fedora and other RPM systems | `.rpm` | Published with every release, pre-releases included. The package is named `mc-fly-connect` for `dnf`. |
| macOS | `.dmg` | Built by the release workflow, **not tested** by McFlyConnect. |

Versions are numbered `YY.M.N` (for example `26.12.0`, see [versioning](../../release/versioning.md)); a pre-release only contains the package of its label (`-beta.N`: the `.rpm`, `-win.N`: the Windows `.exe` and portable `.zip`). Every release has a `SHA256SUMS.txt` file to verify your download (see the [README](../../../README.md#download)).

To build from source or to build an RPM, see [Install in the README](../../../README.md#install). The RDP helper is included in the packages, but RDP is experimental (see [Protocols](03-protocoles.md#rdp-experimental)).

### Portable version (Windows)

1. Extract the whole `.zip` to a folder you can write to (a USB stick for example), not to `Program Files`.
2. Run `mcflyconnect.exe`. Keep `portable.flag` and the `helpers` folder next to it.

Sessions, settings, the vault and the web engine profile are stored in `portable-data`, in the same folder. The system keyring option, if you choose it, stays on the computer: keep the encrypted vault to carry your secrets with you. The Microsoft WebView2 runtime must be present (it is part of Windows 11, and of most Windows 10 computers).

To update, close McFlyConnect and extract the new `.zip` over the folder: `portable-data` is not in the archive and is kept.

## First launch

The first time, the sidebar shows an **Add your servers** panel with three buttons:

- **Import from MobaXterm** and **Import OpenSSH config** bring your existing sessions in (see [Sessions and sections](02-sessions-et-sections.md#import-sessions)).
- **Connect to a server** opens Quick connect.

At the first launch McFlyConnect also offers to create your encrypted vault (see [The vault](04-coffre.md#create-the-vault)); **Later** postpones it.

You can also open a local terminal at any time with **New terminal**.

## The interface

![The McFlyConnect window: sections and sessions in the sidebar, a local terminal and the workspace tabs.](../images/sidebar-sections.en.png)

- **Top bar.** **Quick connect**, **Commands** (the command palette), the **Tools** menu (**Macros**, **Snippets**, **Credential vault**, **Network diagnostics**, **Audit history**), the theme toggle (sun or moon), **Help** and **Settings**.
- **Sidebar.** **New terminal**, a **Search sessions** box, the filters **All**, **Favorites** and **Recent**, then your sessions grouped in sections. The **Import** menu lets you import and export sessions. The sidebar can be collapsed and resized.
- **Workspace tabs.** **Terminal**, **Files**, **Tunnels** and **Transfers**. For an SSH session a **Monitor** tab also appears (a read-only snapshot of the remote system). The Files and Tunnels tabs act on the SSH session currently selected.
- **Terminal tabs.** Each connection opens in its own tab. A terminal can be split to the right or downwards.

Network diagnostics and the audit history are not covered by this guide.

## Quick connect

Quick connect opens a new connection without a saved session. Open it with the **Quick connect** button or the shortcut shown on it (by default `Ctrl+K`).

1. Choose the **Protocol**: **SSH**, **Telnet · unencrypted**, **RDP · experimental**, **VNC · experimental** or **Serial device**.
2. Fill in the host, port and username. You can also paste a link such as `ssh://admin@192.0.2.10:22` into **SSH shorthand or connection URI** and click **Apply**; `ssh://`, `telnet://`, `rdp://` and `vnc://` links are accepted.
3. For SSH, choose the **Authentication**: **Password or one-time code** (typed when the server asks, never saved), **Private key file**, **SSH agent**, **Password saved in the vault**, or **One-time response saved in the vault**.
4. Open **Advanced options** if you need a jump host, a pinned host key fingerprint, a keepalive interval, environment variables or X11 forwarding.
5. Click **Connect SSH** (the button is named after the protocol: **Connect Telnet**, **Connect RDP**, **Connect VNC**, **Connect Serial**). If the server is new, McFlyConnect asks you to confirm its fingerprint first (see [Security](08-securite-et-depannage.md#host-keys)).
6. Once connected, McFlyConnect offers to save the session (**Save this SSH session as**). Enter a name to keep it in the sidebar, or leave the field empty to skip.

![Quick connect dialog with the SSH protocol selected.](../images/quick-connect.en.png)

## Command palette

Open the palette with **Commands** (by default `Ctrl+Shift+P`) and type to filter. It lists the main actions (new local terminal, new shell of a given type, Quick connect, Open SFTP, Settings, Credential vault, Snippets, Macros, Audit history, split right or down, rename, close or reopen a tab, broadcast input, toggle the sidebar, save the terminal output) and your saved sessions: pick one to connect.

All default shortcuts are listed in [Settings](07-reglages.md#keyboard-shortcuts).
