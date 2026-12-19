# Release validation checklist

Run `cargo xtask release-check` first (see [Usage](#usage)); it ticks what can be automated and writes
`target/release-check/report.md`. Everything marked **manual** must still be done by a person before a release.

Legend: **auto a-e** = covered by a `release-check` module (a core, b protocols, c data and security, d package,
e interface); **manual** = not automated; **partial** = the automated part is stated.

## 1. Installation and launch
- [ ] Clean RPM install on Fedora/RHEL: **manual** (module d only inspects the package and starts the extracted binary under xvfb)
- [ ] Package contents, modes 0755/0644, licence and NOTICE: **auto d**
- [ ] Application starts with brand-new data: **auto d/e** (xvfb)
- [ ] Data files are mode 600: **auto c** (vault; other data files: manual)
- [ ] Upgrade keeps existing data; data written by older versions still opens: **partial** (c: old short vault passphrases and older package formats open; real upgrade: manual)

## 2. Vault
- [ ] Creation requires at least 12 characters: **auto c**
- [ ] Lock / unlock in the interface: **manual**
- [ ] Wrong password refused: **auto c**
- [ ] Add a password / a key, associate a `vault:` reference, delete: **partial** (c: key held in the vault authenticates, b; interface flow: manual)
- [ ] Real system keyring: **manual** unless `gnome-keyring-daemon` is installed (reported as skipped otherwise)

## 3. Sessions and sections
- [ ] Create / edit / delete a session, icon: **manual**
- [ ] Sections create, rename, delete, drag, collapse, persistence; invalid names: **partial** (front unit tests in a; interface gestures: manual)

## 4. Protocols
- [ ] SSH password, key, vault key, jump host: **auto b**
- [ ] SSH unknown then changed host key refused: **auto b**
- [ ] X11 forwarding (channel, real Xvfb display, refused by server, local display errors): **auto b**
- [ ] SFTP/SCP upload, download, symbolic links never followed: **auto b**; SFTP rename: **manual**
- [ ] VNC: **partial** (b: helper protocol fixture; a real VNC server is skipped if none is installed)
- [ ] Telnet, serial (pseudo-terminal pair), local terminal: **auto b**
- [ ] RDP: **partial** (b: IronRDP loopback fixture); **real Windows server: manual** (RDP stays experimental)
- [ ] Native file dialogs: **manual**

## 5. Snippets and macros
- [ ] Variables, never executed without a user action, macro approval: **partial** (c: snippets and macros travel in packages; front tests in a; behaviour in the interface: manual)

## 6. `.mcfpkg` package
- [ ] Export (overwrite confirmation: manual), password of 12+ characters: **auto c**
- [ ] Round trip of sessions, sections, snippets, macros, secrets: **auto c**
- [ ] Conflicts keep / replace / all: **auto c**
- [ ] Wrong password, altered file, locked vault, newer package: **auto c**
- [ ] Empty import and old packages: **partial** (c: old packages decode; empty import in the interface: manual)

## 7. Interface
- [ ] Themes and languages render, no residual "MOBA" text: **partial** (e: source text check and captures EN/FR, dark/light, two sizes in `target/release-check/`; reading them: manual)
- [ ] Clipped text, English text left in French mode, resizing, multiple tabs: **manual**
- [ ] Interactive scenario (Settings, language and theme switch, console errors): **manual** (no WebDriver tooling installed)
- [ ] Feel of the interface: **manual**

## 8. Security
- [ ] `cargo audit` of the 4 lockfiles, `cargo deny`, `pnpm audit --prod`: **auto a** (skipped with a reason if a tool or the network is missing)
- [ ] No secret in data files, packages or debug output (sentinel values): **auto c**
- [ ] Files mode 600: **auto c** (vault, package); release CSP: **manual** (check `tauri.release.conf.json`)

## 9. Distribution
- [ ] `SECURITY.md` and README up to date, version consistent everywhere: **manual**
- [ ] NOTICE and licence shipped: **auto d** (RPM)
- [ ] SHA-256 of every artifact published: **manual**
- [ ] Final builds exe/MSI, deb, rpm: **manual** (only the RPM is inspected, module d)
- [ ] macOS and Windows: **manual** (not tested by the project)

## Usage
```sh
cargo xtask release-check                 # everything
cargo xtask release-check --modules a,c   # some modules only
cargo xtask release-check --rpm path/to/McFlyConnect.rpm --app target/release/mcflyconnect
```
- Build first: `tools/build-rpm.sh` (RPM) and `cd apps/desktop && pnpm tauri build --no-bundle` (binary for the captures).
- Console output plus `target/release-check/report.md` (passed / failed / skipped with the reason for each skip); per-step logs in `target/release-check/logs/`; captures in `target/release-check/*.png`.
- Exit code is non-zero if a check fails. The two failures already present on `main` (`terminal::tests::a_non_reading_pty_does_not_block_async_input_or_close`, `ssh::backpressure_tests::finite_session_operations_settle_before_transport_cleanup`) are tolerated and listed in the report.
- Protocol and data checks reuse the workspace tests: a check fails if a required test is missing (renamed) or failing. Tests that skip themselves when a tool is missing (Xvfb, xauth) are reported as skipped here when the tool is absent.
- Optional tools that unlock more checks: `x11vnc` or TigerVNC (real VNC server), `gnome-keyring-daemon` (real keyring), `cargo-audit`, `cargo-deny`.
