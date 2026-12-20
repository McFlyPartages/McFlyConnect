[English](08-securite-et-depannage.md) · [Français](../fr/08-securite-et-depannage.md)

# 8. Security and troubleshooting

## Host keys

A server proves its identity with a **host key**. McFlyConnect never accepts one silently.

### An unknown server

The first time you connect to a server, a **Trust this server?** window shows its fingerprint: "You have not connected here before…". If you can, compare it with the fingerprint given by the server's administrator, then click **Trust and connect**. McFlyConnect remembers it for that session.

### A changed key

If a server presents a different key later, the connection is **refused** with the message "SSH host key rejected. Observed fingerprint … Verify the server's key before retrying." This can be harmless (a reinstalled server) or a sign that someone is intercepting the connection. Do not insist: ask the administrator of the server whether the key was changed on purpose, and check the new fingerprint with them.

**How to trust a key that really changed.** McFlyConnect has no button for this in the interface. The fingerprint you accepted is stored in the saved session (and, if you filled **Known hosts file** in Quick connect, in that file), and the session editor does not let you edit it. Once you have verified the new fingerprint with the administrator, either delete the session and connect again from Quick connect (you will be asked to trust the new fingerprint), or, if the session uses a known_hosts file, remove the old entry from that file (for example with `ssh-keygen -R <host> -f <file>`). This procedure has not been tested.

## Good practice

- Protect the [vault](04-coffre.md) with a long, unique passphrase and lock it when you step away.
- Keep your [packages](06-export-import-paquet.md) and their passwords in a safe place, apart from each other.
- Do not put passwords, tokens or private keys in notes, environment variables, startup commands, snippets or macros.
- Telnet and serial are not encrypted, and plain VNC over TCP is not either: use a trusted network or an SSH tunnel.
- Pasting several lines asks for confirmation by default: read them before accepting.
- McFlyConnect **never downloads or installs an update**; it can only tell you that a new version exists. The check runs at launch by default; you can turn it off, and beta versions are only offered if you tick **Include pre-releases (beta)** (see [Settings](07-reglages.md#updates)). Install new versions from the [Releases page](https://github.com/McFlyPartages/McFlyConnect/releases) yourself.
- RDP and VNC run in separate helper processes. RDP is experimental (see below).

More details in the [threat model](../../security/threat-model.md).

## Report a vulnerability

Please do not open a public issue. Follow the instructions in [SECURITY.md](../../../SECURITY.md).

## Common problems

**The connection fails or times out.** Check the address and port, that the server is reachable from your network (firewall, VPN), and the **Connect timeout ms** value in [Settings](07-reglages.md#ssh-resilience). A jump host must be reachable too.

**"The server rejected SSH authentication."** Check the username and the selected method: reference name typed correctly, key file present, the matching key loaded in your SSH agent.

**A session cannot read its password or key.** The vault is locked (it locks itself after a period of inactivity). Click the padlock at the top, type the passphrase and click **Unlock**. See [The vault](04-coffre.md#unlock-and-lock).

**I forgot the vault passphrase.** It cannot be recovered. Create a new vault and add your secrets again, or restore a [package](06-export-import-paquet.md) if you made one.

**I forgot the password of a package.** It cannot be recovered either: the file cannot be opened. Use another backup if you have one.

**"The password is too short: use at least 12 characters."** The vault passphrase and the package password need at least 12 characters when you create them.

**Import: "Nothing was imported."** The import is all or nothing. Read the message shown with it (wrong password, vault locked or missing, unsupported file) and try again.

**The Files panel is empty or an upload fails.** The Files tab acts on the SSH session currently selected. Check the permissions of the remote folder; the **Transfers** tab shows the error and lets you retry.

**RDP does not connect.** RDP is experimental: the author tested it from Fedora to Windows (connection and typing work), but the clipboard is unavailable and the RDS gateway is untested.
- The RDP helper is included in the published packages; in a package you built yourself it is only there if you set `MCFLYCONNECT_BUNDLE_EXPERIMENTAL_RDP=1` (see the [README](../../../README.md#install)).
- If McFlyConnect refuses the certificate, read the fingerprint in the error message and paste it in **Server certificate SHA-256**.
- Remote Desktop Gateway fields are only for a gateway: leave them empty for a direct connection (see [Protocols](03-protocoles.md#rdp-experimental)).

**X11 programs do not open.** Start your local X server first and check **Local X11 display target** (see [Protocols](03-protocoles.md#x11-forwarding)).
