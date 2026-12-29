# Versioning and releases / Versions et publications

[English](#english) · [Français](#français)

## English

### Scheme

McFlyConnect uses calendar versioning with a two-digit year: **`YY.M.N`**.

- `YY` is the year on two digits (`26` for 2026) and `M` the month of the release (1 to 12), **without a leading zero**.
- `N` is a counter that starts at `0` and is incremented by 1 for every published version of the month. The first public version is `26.12.0`, then `26.12.1`, and so on.
- Assumption: `N` restarts at `0` for the first release of each new month (`27.1.0` follows `26.12.7`).
- **No leading zero in any component.** Write `27.1.0`, never `27.01.0` or `26.12.00`: semver (which Cargo, Tauri and npm require) rejects them. A month above 12 and a year below 26 are refused by the tooling.
- Git tags are the version prefixed by `v`: `v26.12.0`.
- Pre-releases add a semver suffix `-<label>.K`, with `K` starting at 1 and no leading zero. Only three labels exist (any other is refused): `beta`, `win` and `test` (see below). Examples: `26.12.1-beta.1`, `26.12.1-win.1`; tag `v26.12.1-win.1`. A pre-release sorts before its final version, and semver compares labels alphabetically: `26.12.1-win.1` > `26.12.1-test.1` > `26.12.1-beta.1` > `26.12.0`, and `26.12.1` > `26.12.1-win.1`.

| Example | Meaning |
| --- | --- |
| `26.12.0` | first release of December 2026 |
| `26.12.1` | second release of December 2026 |
| `27.1.0` | first release of January 2027 (counter back to 0) |
| `26.12.1-beta.1` | first beta of `26.12.1` (Linux RPM only) |
| `26.12.1-win.1` | first Windows test build of `26.12.1` (NSIS installer only) |
| `26.12.2-test.1` | first Windows + RPM test build of `26.12.2` |

The in-app update notice compares versions with semver, so `26.12.0` is newer than the former `0.3.0`, `26.12.10` is newer than `26.12.9`, and a pre-release is never offered to users of a stable version.

### Package formats

The version `26.12.0` is valid for every format: a Windows MSI needs `major.minor.patch` with major and minor at most 255 and patch at most 65535, which `YY.M.N` meets, so **no derived MSI version is needed** and every installer carries the same number. The scheme therefore works until the year 2255 (major ≤ 255). One caveat: Tauri only accepts numeric pre-release identifiers for an MSI, so a `-beta.K` version cannot be built as an MSI (pre-releases only build the RPM by default).

### Where the version lives

`cargo xtask set-version <version>` updates all of these together; `cargo xtask check-version` verifies them (both run `tools/version.mjs`, which also works with plain `node`):

- `apps/desktop/src-tauri/tauri.conf.json` and `apps/desktop/package.json`;
- `Cargo.toml` (`[workspace.package]`, inherited by every project crate and `xtask`);
- the project crates in the four lockfiles (`Cargo.lock`, `fuzz/Cargo.lock`, `tools/rdp-helper/Cargo.lock`, `tools/vnc-helper/Cargo.lock`); third-party crates are never touched.

The two helpers (`mcflyconnect-rdp-helper`, `mcflyconnect-vnc-helper`) and the fuzz crate carry their own internal versions, which are not the product version and stay unchanged.

### What a tag publishes

- **Stable tag** (no `-` in it, for example `v26.12.0`): Windows `.exe`, `.msi` and portable `.zip`, Linux `.deb`, AppImage and `.rpm`, macOS `.dmg` (untested), `SHA256SUMS.txt` and one checksum file per platform. The GitHub release is a normal one (neither draft nor pre-release), so it is the "latest release" seen by the GitHub API and by the update notice.
- **Pre-release tag** (a `-` in it): the label chooses the packages, published as a pre-release with `SHA256SUMS.txt`. `-beta.K` (for example `v26.12.1-beta.1`) builds only the Linux `.rpm`; `-win.K` (for example `v26.12.1-win.1`) builds only the Windows NSIS installer and the portable `.zip`. `-test.K` (for example `v26.12.2-test.1`) builds both of them, to test before building everything. **There is no MSI in a pre-release**: Tauri only accepts numeric pre-release identifiers for an MSI version, so even `all` builds only the NSIS installer on Windows. A tag with any other label fails the plan step.
- **macOS never blocks a release.** If a macOS build fails or gets no runner, the release is published without that `.dmg` and the notes say so; the run stays red. A missing Windows or Linux package still stops the publication.
- The experimental RDP helper is built and included in every package.
- To build more (or fewer) packages without rewriting the workflow: start the workflow by hand with the `packages` input (`auto`, `all`, `windows-rpm`, `rpm-only`, `windows-only`), or set the repository variable `PRERELEASE_PACKAGES` (`all`, `windows-rpm`, `rpm-only` or `windows-only`) to change what pre-releases build. A manual run with `auto` applies the tag rules to the version of `tauri.conf.json`; it publishes nothing.
- The in-app notice does not filter labels: users who include pre-releases are offered `-test` builds too. For one same number, `beta` < `test` < `win`, so a test build must use a higher number than an installed `-win` one.

### Publishing a version, step by step

1. Choose the version (`YY.M.N`, counter +1, back to 0 in a new month, or `…-beta.K`).
2. On a branch: `cargo xtask set-version 26.12.1` (add `--dry-run` to preview), then `cargo xtask check-version`.
3. Update the documentation and `docs/release/release-notes.md` if needed, run the checks, open a pull request and merge it.
   - **Targeted test builds** need no GitHub access beyond pushing a tag: tag `-beta.K` to get only the RPM, `-win.K` to get only the Windows installer, `-test.K` to get both.
4. On the merged `main`, create the tag: `git tag v26.12.1 && git push origin v26.12.1`. The workflow checks that the tag equals the version in every file, runs the audits and tests, builds, and publishes.
5. Follow the workflow in GitHub Actions; check the release page and the checksums.

### Deleting a failed tag

If the workflow fails or a wrong tag was pushed (and no release was published):

```bash
git tag -d v26.12.1                 # local tag
git push origin :refs/tags/v26.12.1 # remote tag
```

If a GitHub release was already created, delete it first (`gh release delete v26.12.1`). Fix the problem on a branch, merge it, and tag again. A counter is **not** reused once a version has really been published.

## Français

### Schéma

McFlyConnect utilise un versionnement calendaire avec l'année sur deux chiffres : **`AA.M.N`**.

- `AA` est l'année sur deux chiffres (`26` pour 2026) et `M` le mois de la version (1 à 12), **sans zéro initial**.
- `N` est un compteur qui démarre à `0` et augmente de 1 à chaque version publiée du mois. La première version publique est `26.12.0`, puis `26.12.1`, etc.
- Hypothèse : `N` repart à `0` à la première version de chaque nouveau mois (`27.1.0` suit `26.12.7`).
- **Aucun zéro initial dans aucun composant.** Écrivez `27.1.0`, jamais `27.01.0` ni `26.12.00` : semver (exigé par Cargo, Tauri et npm) les rejette. Un mois supérieur à 12 et une année inférieure à 26 sont refusés par l'outillage.
- Les tags Git sont la version précédée de `v` : `v26.12.0`.
- Les préversions ajoutent un suffixe semver `-<label>.K`, `K` commençant à 1 sans zéro initial. Il n'existe que trois labels (tout autre est refusé) : `beta`, `win` et `test` (voir plus bas). Exemples : `26.12.1-beta.1`, `26.12.1-win.1` ; tag `v26.12.1-win.1`. Une préversion est classée avant sa version finale, et semver compare les labels par ordre alphabétique : `26.12.1-win.1` > `26.12.1-test.1` > `26.12.1-beta.1` > `26.12.0`, et `26.12.1` > `26.12.1-win.1`.

| Exemple | Signification |
| --- | --- |
| `26.12.0` | première version de décembre 2026 |
| `26.12.1` | deuxième version de décembre 2026 |
| `27.1.0` | première version de janvier 2027 (compteur remis à 0) |
| `26.12.1-beta.1` | première bêta de `26.12.1` (RPM Linux seul) |
| `26.12.1-win.1` | première version de test Windows de `26.12.1` (installateur NSIS seul) |
| `26.12.2-test.1` | première version de test Windows + RPM de `26.12.2` |

La notification de mise à jour compare les versions en semver : `26.12.0` est plus récente que l'ancienne `0.3.0`, `26.12.10` plus récente que `26.12.9`, et une préversion n'est jamais proposée aux utilisateurs d'une version stable.

### Formats de paquets

La version `26.12.0` est valide pour tous les formats : un MSI Windows exige `majeur.mineur.correctif` avec majeur et mineur au plus 255 et correctif au plus 65535, ce que respecte `AA.M.N`. **Aucune version MSI dérivée n'est donc nécessaire** et tous les installateurs portent le même numéro. Le schéma fonctionne jusqu'à l'année 2255 (majeur ≤ 255). Une réserve : Tauri n'accepte que des identifiants de préversion numériques pour un MSI, donc une version `-beta.K` ne peut pas être construite en MSI (les préversions ne construisent que le RPM par défaut).

### Où se trouve la version

`cargo xtask set-version <version>` met tout cela à jour ensemble ; `cargo xtask check-version` le vérifie (les deux exécutent `tools/version.mjs`, utilisable aussi avec `node` seul) :

- `apps/desktop/src-tauri/tauri.conf.json` et `apps/desktop/package.json` ;
- `Cargo.toml` (`[workspace.package]`, héritée par toutes les crates du projet et `xtask`) ;
- les crates du projet dans les quatre fichiers de verrouillage (`Cargo.lock`, `fuzz/Cargo.lock`, `tools/rdp-helper/Cargo.lock`, `tools/vnc-helper/Cargo.lock`) ; les dépendances tierces ne sont jamais modifiées.

Les deux helpers (`mcflyconnect-rdp-helper`, `mcflyconnect-vnc-helper`) et la crate de fuzzing ont leur propre version interne, qui n'est pas la version du produit et ne change pas.

### Ce que publie un tag

- **Tag stable** (sans `-`, par exemple `v26.12.0`) : Windows `.exe`, `.msi` et `.zip` portable, Linux `.deb`, AppImage et `.rpm`, macOS `.dmg` (non testé), `SHA256SUMS.txt` et un fichier de sommes par plateforme. La release GitHub est normale (ni brouillon ni préversion) : c'est la « dernière version » vue par l'API GitHub et par la notification de mise à jour.
- **Tag de préversion** (avec un `-`) : le suffixe choisit les paquets, publiés en préversion avec `SHA256SUMS.txt`. `-beta.K` (par exemple `v26.12.1-beta.1`) ne construit que le `.rpm` Linux ; `-win.K` (par exemple `v26.12.1-win.1`) ne construit que l'installateur Windows NSIS et le `.zip` portable. `-test.K` (par exemple `v26.12.2-test.1`) construit les deux, pour essayer avant de tout construire. **Il n'y a pas de MSI en préversion** : Tauri n'accepte que des identifiants de préversion numériques pour une version MSI, donc même `all` ne construit que l'installateur NSIS sous Windows. Un tag avec un autre suffixe fait échouer l'étape de plan.
- **macOS ne bloque jamais une publication.** Si un build macOS échoue ou n'obtient pas de machine, la version sort sans ce `.dmg` et les notes l'indiquent ; l'exécution reste en rouge. Un paquet Windows ou Linux manquant arrête toujours la publication.
- Le helper RDP expérimental est construit et inclus dans tous les paquets.
- Pour construire plus (ou moins) de paquets sans réécrire le workflow : lancez le workflow à la main avec l'entrée `packages` (`auto`, `all`, `windows-rpm`, `rpm-only`, `windows-only`), ou définissez la variable de dépôt `PRERELEASE_PACKAGES` (`all`, `windows-rpm`, `rpm-only` ou `windows-only`) pour changer ce que construisent les préversions. Un lancement manuel en `auto` applique les règles du tag à la version de `tauri.conf.json` ; il ne publie rien.
- La notification dans l'application ne filtre pas les suffixes : les utilisateurs qui incluent les préversions se voient aussi proposer les `-test`. À numéro égal, `beta` < `test` < `win` : une version de test doit donc porter un numéro supérieur à une `-win` installée.

### Publier une version, pas à pas

1. Choisissez la version (`AA.M.N`, compteur +1, remis à 0 au changement de mois, ou `…-beta.K`).
2. Sur une branche : `cargo xtask set-version 26.12.1` (ajoutez `--dry-run` pour prévisualiser), puis `cargo xtask check-version`.
3. Mettez à jour la documentation et `docs/release/release-notes.md` si besoin, lancez les contrôles, ouvrez une demande de fusion et fusionnez-la.
   - **Tests ciblés** : aucun accès GitHub n'est nécessaire à part pousser un tag : `-beta.K` pour n'obtenir que le RPM, `-win.K` pour n'obtenir que l'installateur Windows, `-test.K` pour obtenir les deux.
4. Sur `main` à jour, créez le tag : `git tag v26.12.1 && git push origin v26.12.1`. Le workflow vérifie que le tag égale la version de tous les fichiers, lance les audits et les tests, construit et publie.
5. Suivez le workflow dans GitHub Actions ; vérifiez la page de la release et les sommes de contrôle.

### Supprimer un tag raté

Si le workflow échoue ou si un mauvais tag a été poussé (et qu'aucune release n'a été publiée) :

```bash
git tag -d v26.12.1                 # tag local
git push origin :refs/tags/v26.12.1 # tag distant
```

Si une release GitHub a déjà été créée, supprimez-la d'abord (`gh release delete v26.12.1`). Corrigez le problème sur une branche, fusionnez, puis retaguez. Un compteur n'est **pas** réutilisé une fois qu'une version a réellement été publiée.
