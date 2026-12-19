# Security policy

McFlyConnect is a desktop preview, derived from MobaRust (Apache-2.0). The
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

* **RDP is experimental and is not part of the normal installers.** The RDP
  helper (`tools/rdp-helper`, a separate Cargo workspace built on IronRDP) is
  only bundled when explicitly requested, and its real connection path has not
  been exercised against a Windows server by this project yet. Until the
  IronRDP upgrade is merged, its lockfile still contains two known advisories
  (`RUSTSEC-2023-0071`, `RUSTSEC-2026-0620`); they are tolerated only for that
  helper, with a documented and temporary ignore (see
  [the dependency audit record](docs/security/dependency-audit.md)).
* Passwords for exported packages (`.mcfpkg`) and for the portable vault must
  be at least 12 characters when they are created; older, shorter ones remain
  readable.
* Vendored SSH crates (`vendor/russh*`, `vendor/ssh-key`) are not covered by the
  automated advisory scan and are tracked by hand against upstream releases.

The [threat model](docs/security/threat-model.md),
[dependency audit record](docs/security/dependency-audit.md), and
[safe testing policy](docs/security/safe-testing.md) describe current boundaries
and limits. A clean dependency audit is not a guarantee that application code
is vulnerability-free.
