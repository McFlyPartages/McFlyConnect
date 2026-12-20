# Security policy

McFlyConnect is a desktop preview. It started as a fork of MobaRust (Apache-2.0) and is now an independent project. The
latest source and latest platform installer can differ; report the exact
version, OS, architecture, and affected workflow. Older previews are not
promised backported fixes.

## Reporting a vulnerability

Please report vulnerabilities **privately**:

1. Preferred: GitHub's private vulnerability reporting on the mirror,
   <https://github.com/McFlyPartages/McFlyConnect/security/advisories/new>.
2. Otherwise by e-mail to <mcfly@mcflypartages.fr> (put "McFlyConnect security"
   in the subject).

The reference repository is the Forgejo project `McFly/McFlyConnect`; the GitHub
repository `McFlyPartages/McFlyConnect` is a mirror. Please do not open a public
issue on either of them for a vulnerability. Problems that are specific to the
original MobaRust code base and not to this fork can also be reported to the
upstream project, but the McFlyConnect channel above is the one monitored here.

Do not put passwords, keys, passphrases, tokens, production targets, profile
exports, terminal transcripts, or unredacted logs in public issues. Include a
reproduction using disposable fixtures, the impact, and whether the problem
affects source or a packaged build. Do not test on third-party servers or
production infrastructure.

This is a personal project maintained on a best-effort basis: expect an
acknowledgement within about a week, not a fixed response time.

## Current limits worth knowing

* **RDP is experimental and its helper is included in every published package.** The RDP
  helper (`tools/rdp-helper`, a separate Cargo workspace built on IronRDP) is
  bundled in every release package, and the author has only tested its real connection path from
  Fedora to Windows (connection and typing work; clipboard unavailable, RDS
  gateway untested). The
  IronRDP upgrade removed the two advisories that affected its lockfile
  (`RUSTSEC-2023-0071`, `RUSTSEC-2026-0620`), and `cargo audit` now passes on it
  without any ignore (see
  [the dependency audit record](docs/security/dependency-audit.md)). RDP stays
  experimental regardless.
* **Update notification (network).** The application never downloads or installs
  an update and never launches a downloaded program; it can only tell you that a
  newer version exists. The check is on by default at launch; it can be turned off in Settings, and beta versions are only offered if "Include pre-releases (beta)" is ticked (off by default). When on, it sends at
  most one HTTPS `GET` a day (and one per click on "Check for updates now") to
  `api.github.com`, with `User-Agent: McFlyConnect/<version>` and no other
  identifier. The request is made by the native side (the webview CSP is
  unchanged), certificates are verified, redirects outside `api.github.com` and
  `github.com` are refused, the answer is limited to 256 KiB and 10 seconds, and
  only a validated version number and date are displayed: the link to the
  release page is rebuilt by the application from a validated tag, never copied
  from the answer.
* Passwords for exported packages (`.mcfpkg`) and the passphrase of the vault must
  be at least 12 characters when they are created; older, shorter ones remain
  readable.
* Vendored SSH crates (`vendor/russh*`, `vendor/ssh-key`) are not covered by the
  automated advisory scan and are tracked by hand against upstream releases.

The [threat model](docs/security/threat-model.md),
[dependency audit record](docs/security/dependency-audit.md), and
[safe testing policy](docs/security/safe-testing.md) describe current boundaries
and limits. A clean dependency audit is not a guarantee that application code
is vulnerability-free.
