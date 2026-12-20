# RDP clipboard on Linux: feasibility

Status: **not implemented** (analysis only). Tested against a real Windows server: no.

## Today

- The user-visible message "Clipboard unavailable" comes from four gates that all say "Windows only":
  `supportsNativeRdpClipboard()` (interface), `capabilities.clipboard = cfg!(windows)` and the
  `--clipboard-enabled` refusal in `tools/rdp-helper/src/main.rs` (`unsupported_option`), and the
  `!cfg!(windows)` check in `apps/desktop/src-tauri/src/remote_desktop.rs`.
- The helper uses `ironrdp-client` with `ClipboardType::Enable`, i.e. "the best backend of the platform".
  In the pinned versions (`ironrdp-cliprdr-native` 0.10) there is a **Linux backend** (`LinuxClipboard`:
  Wayland `data-control` or X11 selections) next to the Windows one. Windows is built with
  `WinClipboard::with_file_transfer` (files!); the Linux backend does not implement file contents.
- The protocol between helper and application already has `Clipboard { text }` events and commands, bounded
  to 1 MiB, with redacted `Debug` output; the clipboard is opt-in per session (`clipboard_enabled`, off by
  default).

## What enabling it would take

1. Open the four gates for Linux, still behind the per-session opt-in.
2. Prove the Linux backend with the local `ironrdp-server` fixture: the server side needs a CLIPRDR backend
   and the helper test needs a display with a selection owner (Xvfb + `xclip`). Text both ways, a format that
   is not text (must be ignored), an oversized text (must be refused), and "session without opt-in sends nothing".
3. Replace "best backend" by a **text-only** backend (own `CliprdrBackend`, UTF-16 `CF_UNICODETEXT` only, size
   limit through `max_message_size`) so that no future backend change can introduce file transfer.
4. A visible indicator while the clipboard is shared, and a per-session setting that stays off by default.

Estimated effort: 1 to 2 days with tests, more if a custom text-only backend is written.

## Risks

- **Exfiltration**: a shared clipboard lets the remote machine read whatever is copied locally while the session
  is open (passwords from a manager included). Hence opt-in per session, off by default, visible while active,
  text only, bounded, never logged.
- **Wayland**: GNOME (Mutter, the Fedora default) does not offer the `wlr-data-control` protocol the native
  backend relies on; it would fall back on X11/Xwayland, whose clipboard is only synchronised under conditions.
  The result on a Fedora desktop is uncertain and cannot be validated in the build container.
- The Linux backend is recent and unreviewed by this project.

## Decision

Do not ship it blind. Next step, if wanted: implement steps 2 and 3 first (fixture test and text-only backend),
then open the gates.
