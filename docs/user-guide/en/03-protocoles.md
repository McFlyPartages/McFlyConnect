[English](03-protocoles.md) · [Français](../fr/03-protocoles.md)

# 3. Protocols

All protocols are opened from [Quick connect](01-premiers-pas.md#quick-connect) or from a saved session. Example hosts below use documentation addresses (`192.0.2.x`, `198.51.100.x`, `203.0.113.x`).

## SSH

SSH gives you a terminal, the Files panel (SFTP), tunnels and a system monitor on the same connection.

![A terminal tab (a local terminal here; an SSH terminal looks the same and can have the Files panel beside it).](../images/ssh-terminal.en.png)

### Authentication

In Quick connect, or in the **Method** field of the session editor:

| Method | What it does |
| --- | --- |
| **SSH agent** / **Local SSH agent** | Uses the keys already loaded in your SSH agent. |
| **Private key file** / **Private key path** | Uses a key file (OpenSSH, PEM and PuTTY `.ppk`). The file stays where it is. If the key has a passphrase, McFlyConnect asks for it when you connect, or reads it from the vault if you give a **Vault name of the passphrase** / **Passphrase credential reference**. |
| **Password saved in the vault** / **Vault password reference** | Reads the password from the [vault](04-coffre.md) by its reference. |
| **Password or one-time code** | You type it when the server asks. It is not saved. |
| **One-time response saved in the vault** / **Keyboard-interactive vault response** | Answers the server's hidden prompts with a secret from the vault. |

The **Browse…** button next to a key path (and next to **Known hosts file** in Quick connect) opens the system file chooser, in `~/.ssh` when it exists; only the chosen path is used, the file is not read by the chooser.

A key stored in the vault is used by writing `vault:<reference>` as the private key path (see [the vault](04-coffre.md#use-the-vault-in-a-session)).

### Jump host

In Quick connect, open **Advanced options** and fill in **Jump host** (with **Jump port** and **Jump username**). The connection goes through that bastion, authenticated with your SSH agent.

The jump host and X11 settings (below) exist only in Quick connect. The session editor does not show them, but they are kept with the session if you save it after connecting. To change them, connect again from Quick connect and save under a new name.

![Quick connect with the advanced options open.](../images/quick-connect-advanced.en.png)

### X11 forwarding

X11 forwarding displays a remote graphical program on your computer. You need a local X server (for example XQuartz on macOS, or an X server on Windows).

1. In Quick connect, open **Advanced options**.
2. Tick **Enable SSH X11 forwarding**.
3. In **Local X11 display target**, enter where your X server listens, for example `tcp://127.0.0.1:6000` (on Linux and macOS a `unix:///…` socket path is also accepted).
4. Optionally tick **Allow one X11 connection only**.

If the display cannot be reached, McFlyConnect shows "The X11 display is unavailable. Check your local X server." X11 forwarding has not been tested on every platform.

### Keepalive, reconnection and environment

- **Keepalive interval**: blank means the 15-second default; `0` disables it.
- **Remote environment**: one `NAME=value` per line, applied to this SSH shell only. Do not put passwords there.
- Automatic reconnection is configured in [Settings](07-reglages.md#ssh-resilience).

## SFTP, SCP and the Files panel

For an SSH session, the files of the server are shown in a panel docked beside the terminal (toggle it with **Files beside terminal**), and in full in the **Files** tab. The Files tab acts on the SSH session currently selected.

- **Navigate**: click folders; use **Parent directory** (it keeps working after an error), **Home folder** and **Refresh directory**. The current absolute path is shown above the list; in the **Files** tab it is an editable field: type a path and press Enter.
- **Download**: use the download button of a file, or **Download directory** on a folder.
- **Upload**: **Upload files** or **Upload folder**, or drag files and folders from your computer into the panel (**Drop files or folders to upload with SFTP**).
- **Manage**: **New folder**, rename, delete (only empty directories can be deleted), change permissions, copy the path.
- **Edit**: text files can be opened in the built-in editor and saved back; the editor warns you if the file changed on the server in the meantime.
- **Transport**: **SFTP · recommended** is the default and handles folders. **SCP · legacy files** exists for single-file compatibility; folders always use SFTP.

The **Transfers** tab shows the queue of uploads and downloads: you can cancel or retry a transfer. The list is kept only until you quit the application.

## VNC

VNC is **experimental**. Choose **VNC · experimental** in Quick connect.

- By default VNC only connects to loopback addresses (`127.0.0.1`), because plain VNC over TCP is not encrypted. To reach a remote server, go through an [SSH tunnel](#tunnels), or explicitly tick **Allow unencrypted VNC over TCP** (a confirmation is shown each time).
- **Quality**: **Balanced**, **Low latency** or **Low bandwidth**.
- **Enable clipboard redirection** is off by default.
- **Reconnect after connection loss** retries a limited number of times.

## RDP (experimental)

RDP is **experimental**. The author tested it from Fedora to a Windows machine (connection and typing work); the clipboard is unavailable and the RDS gateway is untested. The RDP helper is included in the published packages. If you build a package yourself, set `MCFLYCONNECT_BUNDLE_EXPERIMENTAL_RDP=1` to include it (see the [README](../../../README.md#install)); without the helper, RDP is not available in that package.

Choose **RDP · experimental** in Quick connect, then fill in the host, port and username. Other fields:

- **Domain** (optional).
- **Password**: used for this connection only, kept in memory, never saved. Or give a **Credential reference** (see below).
- **Server certificate SHA-256** (optional): Windows normally presents a self-signed certificate that McFlyConnect refuses. Connect once: the error shows the certificate fingerprint; paste it here to trust exactly that certificate.
- **Color depth** (16 or 32-bit), width and height, clipboard redirection (only when McFlyConnect itself runs on Windows; on Linux it is unavailable, and a design for it is in [`docs/design/rdp-clipboard-linux.md`](../../design/rdp-clipboard-linux.md), not implemented), reconnection. Audio is not supported.

### The gateway fields (Remote Desktop Gateway)

![The RDP gateway fields in the session editor.](../images/rdp-gateway-fields.en.png)

**Gateway endpoint**, **Gateway username** and **Gateway credential reference** are for a **Remote Desktop Gateway (RD Gateway, also called RDS Gateway)**: a server, often on the edge of a company network, that relays RDP connections to machines which are not reachable directly. Your RDP client talks to the gateway (for example `rdg.example.com:443`), and the gateway forwards to the target host.

**Leave all three empty** if you connect directly to the machine, which is the usual case at home or on a local network. Fill them in only if your administrator gave you a gateway address. They go together: if you fill one, all three are required.

| Field | What to enter |
| --- | --- |
| **Gateway endpoint** | The address and port of the gateway, as `host:port`, for example `rdg.example.com:443`. |
| **Gateway username** | The account that signs in to the gateway (it may differ from the one for the target machine). |
| **Gateway credential reference** | **The name of an entry in the [vault](04-coffre.md)**, not the password itself. Create that entry first in **Credential vault** (for example the reference `rdg-password` with the gateway password as the secret), then type `rdg-password` here. |

McFlyConnect only uses the gateway you enter: it never reads the gateway settings of your system. The gateway has **not been tested** with a real server.

## Telnet

Choose **Telnet · unencrypted**. Everything, including passwords, travels in clear text: use it only on a trusted network. A `telnet://` link works in Quick connect.

## Serial

Choose **Serial device**. Enter the **Device path** (for example `/dev/ttyUSB0` or `COM3`; the refresh button lists the detected ports) and set the **Baud rate**, **Data bits**, **Stop bits**, parity, **Flow control** and **Line ending**. Serial traffic is not encrypted.

## Local terminals and WSL

- **New terminal** (`Ctrl+N`) opens a local shell. The command palette also offers a shell of a given type (for example bash, zsh, fish on Unix; PowerShell or cmd on Windows).
- On **Windows**, **New WSL terminal** (menu next to **New terminal**, or the palette) opens a WSL distribution. WSL is only available in the Windows build.

## Tunnels

The **Tunnels** tab manages port forwarding through the selected SSH session.

1. Select an SSH terminal, then open the **Tunnels** tab.
2. Choose the type: **New local forward** (listen on this computer, reach a service seen from the server), **New remote forward** (listen on the server, reach a service seen from this computer) or **New SOCKS5 proxy** (a local SOCKS5 proxy through the server).
3. Fill in the bind host and port (`0` means automatic) and, except for SOCKS5, the target host and port. The bind host defaults to loopback: broaden it only if you mean to expose the listener.
4. Click **Start tunnel**. Use **Stop tunnel** to stop it.

Example: to reach a web interface on `198.51.100.20:8080` from the server `192.0.2.10`, create a local forward with bind `127.0.0.1` port `8080` and target `198.51.100.20` port `8080`, then open `http://127.0.0.1:8080` in your browser.
