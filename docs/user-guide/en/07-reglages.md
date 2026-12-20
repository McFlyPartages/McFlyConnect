[English](07-reglages.md) · [Français](../fr/07-reglages.md)

# 7. Settings

Open **Settings** with the gear icon in the top bar. Change what you need, then click **Save settings**. **Reset defaults** restores the default values; **Import settings** and **Export settings** exchange a settings file that contains no secret.

![The language and theme settings.](../images/settings-language-theme.en.png)

## Language

**Settings → General & appearance → Language**: **System (default)**, **English** or **Français**. **System** follows the language of your operating system (English if it is not supported).

## Theme

**Settings → General & appearance → Theme**: **Dark**, **Light** or **System** (follows the system). The sun or moon button in the top bar switches quickly between light and dark.

## Terminal

Also under **General & appearance**: **Font size** (8 to 32), **Terminal font**, **Terminal palette**, **Scrollback lines** (100 to 100 000), **Cursor blink**, **Copy on select**, **Right-click paste** and **Confirm multiline paste** (on by default: pasting several lines asks for confirmation).

## Updates

McFlyConnect never downloads or installs an update: it can only tell you that a newer version exists, with a link to its release page (opened in your browser after a confirmation).

- **Check for updates at launch** (on by default): at start-up, and at most once every 24 hours, one HTTPS request is sent to `api.github.com` to read the latest published release. Pre-releases (beta) are not offered unless you tick **Include pre-releases (beta)** (off by default): the request then reads the list of the 30 latest releases instead of only the latest one, still a single HTTPS request, and the highest published version is proposed, marked **(pre-release)** in the banner. Changing this box makes the next check run at once. The only information sent is the application version number, in the `User-Agent` header (`McFlyConnect/<version>`); there is no other identifier, no cookie and no account. A failure (offline, rate limit) is silent.
- When a newer version exists, a discreet banner shows **Update available: vX.Y.Z** with **View release** and **Ignore this version** (a newer version shows the banner again).
- **Check for updates now** asks immediately, even when the launch check is off, and shows the result: latest version, update available, or a readable error. With the option off and no click, nothing is ever sent.

## SSH resilience

**Enable bounded reconnect**, **Reconnect attempts** (0 to 10) and **Connect timeout ms** (100 to 60 000).

## Keyboard shortcuts

**Settings → Keyboard shortcuts** lets you change the shortcuts below. Write them as `Mod+Shift+P`: `Mod` means Ctrl on Windows and Linux and Cmd on macOS. Two actions cannot share the same shortcut. Inside a terminal on Windows and Linux, a `Ctrl+letter` shortcut is answered with `Ctrl+Shift+letter` so that the shell keeps `Ctrl+letter`.

| Action | Default |
| --- | --- |
| New terminal | `Ctrl+N` |
| Quick connect | `Ctrl+K` |
| Command palette | `Ctrl+Shift+P` |
| Close tab | `Ctrl+W` |
| Next tab | `Ctrl+Tab` |
| Previous tab | `Ctrl+Shift+Tab` |
| Split right | `Ctrl+Shift+Right arrow` |
| Split down | `Ctrl+Shift+Down arrow` |
| Focus pane | `Ctrl+1` |
| Search terminal | `Ctrl+F` |
| Toggle sidebar | `Ctrl+Shift+B` |
| Open macros | `Ctrl+Shift+M` |
| Disable broadcast | `Esc` |

These shortcuts are fixed (Windows and Linux):

| Action | Shortcut |
| --- | --- |
| Go to tab 1 to 9 | `Alt+1` to `Alt+9` |
| Move tab left / right | `Ctrl+Shift+PageUp` / `PageDown` |
| Rename tab | `Ctrl+Shift+R` |
| Reopen closed tab | `Ctrl+Shift+T` |
| Move between panes | `Alt+arrow` |
| Resize pane | `Alt+Shift+arrow` |
| Swap with next pane | `Ctrl+Shift+X` |
| Broadcast input | `Ctrl+Shift+D` |
| Focus mode | `Ctrl+Shift+Enter` |
| Copy / paste in a terminal | `Ctrl+Shift+C` / `Ctrl+Shift+V` |

On macOS, `Ctrl` becomes `Cmd` for most of them (see the [full list](../../keyboard-shortcuts.md)).

**Broadcast input** sends what you type to several terminals at once. Pick the terminals, then enable it; `Esc` stops it at any time.

## Other settings

- **Network diagnostics**: default timeout and scan concurrency.
- **Support diagnostics**: **Export sanitized diagnostics** produces a report without sessions, hosts, commands, logs, paths or credentials, to attach to a support request.
- **Encrypted vault**: **Where new secrets are stored** (the vault, recommended, or the operating-system keyring, advanced and not recommended) and **Lock the vault after inactivity** (5, 15 by default, 30, 60 minutes or never). A padlock at the top shows whether the vault is locked. See [the vault](04-coffre.md) and [packages](06-export-import-paquet.md).
