[English](README.md) · [Français](README.fr.md)

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="branding/banners/github-banner.png">
  <img src="docs/branding/theme-clair/github/McFlyConnect-GitHub-banner-light.png" alt="McFlyConnect — Remote Access • System Management" width="100%" />
</picture>

**Remote Access • System Management**

[![Licence : Apache-2.0](https://img.shields.io/badge/licence-Apache--2.0-blue.svg)](LICENSE)
![Plateformes : Windows, Linux](https://img.shields.io/badge/plateformes-Windows%20%7C%20Linux-informational)

</div>

**McFlyConnect est gratuit, et le restera.**

McFlyConnect est un client de bureau pour l'accès à distance et l'administration de systèmes. Il réunit dans une seule fenêtre SSH, transfert de fichiers, bureau à distance et accès série, avec un coffre protégé par mot de passe pour vos identifiants et vos clés SSH.

McFlyConnect est parti d'un fork de [MobaRust](https://github.com/OthmaneBlial/MobaRust) d'Othmane Blial, mais n'a plus rien à voir avec lui : il a été adapté aux besoins de son auteur, avec énormément de changements de fond. L'auteur remercie malgré tout le projet MobaRust pour son travail de base. McFlyConnect ne reprend pas les évolutions futures de MobaRust et s'en détache un peu plus à chaque commit (voir [McFlyConnect et MobaRust](#mcflyconnect-et-mobarust)).

<img src="docs/screenshots/main-window-dark.png" alt="Fenêtre principale de McFlyConnect en thème sombre : sections repliables (Homelab, Lab, Network, Production dépliées, Storage repliée) avec des sessions SSH, RDP et VNC et leurs icônes de service dans la barre latérale gauche, et un terminal local à droite" width="100%" />

## Fonctions

- **Protocoles** : SSH (avec transfert X11), SFTP, SCP, RDP, VNC, Telnet, série et terminaux locaux. Sous Windows, les distributions WSL peuvent aussi être ouvertes.
- **Coffre d'identifiants** : mots de passe et clés privées SSH sont conservés dans un coffre protégé par un mot de passe. Les sessions y font référence par un nom ; l'interface ne récupère jamais le secret.
- **Sections** : la barre latérale regroupe les sessions en sections repliables (sous-sections avec `/`, glisser-déposer, renommage, suppression).
- **Paquet chiffré** (`.mcfpkg`) : export et import des sessions, sections, réglages, extraits, macros et secrets dans un seul fichier chiffré, pour sauvegarder ou changer d'ordinateur.
- **Extraits et macros** : commandes réutilisables, et macros composées d'actions typées qui demandent votre accord avant de s'exécuter.
- **Thèmes et langue** : thèmes sombre et clair, interface en anglais ou en français.

RDP est **expérimental** et n'a pas encore été testé face à un vrai serveur Windows. Son helper est inclus dans tous les paquets publiés. VNC est lui aussi expérimental.

<img src="docs/screenshots/vault-light.png" alt="McFlyConnect en thème clair avec le dialogue « Coffre d’identifiants » ouvert : référence d’identifiant, secret masqué, stockage des secrets, et import d’une clé privée SSH" width="100%" />

## McFlyConnect et MobaRust

McFlyConnect s'est appuyé sur la base de MobaRust, mais a été profondément modifié, dans ses fonctions comme dans son interface graphique. Ce tableau se veut un résumé honnête, pas un classement.

| | MobaRust (amont) | McFlyConnect |
| --- | --- | --- |
| SSH, SFTP, tunnels, transfert X11, Telnet, série, VNC, terminaux locaux | Oui | Hérité |
| Vérification des clés d'hôte, import MobaXterm et OpenSSH | Oui | Hérité |
| Coffre d'identifiants | Trousseau du système, plus un coffre portable chiffré en mode portable | Coffre chiffré (Argon2id, AES-256-GCM) avec verrouillage automatique ; les clés privées SSH peuvent y être stockées (`vault:<référence>`) |
| RDP | Expérimental, hors des installateurs | Expérimental ; épinglage du certificat, et le helper est inclus dans tous les paquets |
| Sections de la barre latérale | Dossiers | Sections repliables, glisser-déposer et icône par session |
| Export et import complets (sessions, sections, réglages, extraits, macros, et clés et secrets du coffre) dans un paquet chiffré unique, ce qui facilite le changement de matériel sans tout refaire | Partiel : les sessions et les réglages s'exportent et s'importent dans deux fichiers JSON distincts, sans secrets (les extraits et les macros n'en font pas partie) | Un paquet `.mcfpkg` chiffré avec tout, secrets compris |
| Langue de l'interface | Anglais | Anglais et français |
| Apparence | Thème d'origine | Charte graphique McFlyConnect, thèmes sombre et clair |
| Plateformes visées | Surtout testé sur macOS | Windows et Linux (les versions macOS viennent toujours du workflow hérité) |

McFlyConnect est un fork qui s'est complètement détaché des évolutions futures de MobaRust. Un grand merci à Othmane Blial et aux contributeurs de MobaRust pour le travail de base.

## Sécurité

Le modèle complet est décrit dans le [modèle de menaces](docs/security/threat-model.md) (en anglais). En bref :

- **Clés d'hôte SSH** : un serveur inconnu n'est jamais approuvé silencieusement. Vous comparez son empreinte et choisissez de lui faire confiance ; une clé modifiée est refusée.
- **Coffre** : le coffre chiffré est le mode par défaut pour conserver les secrets (AES-256-GCM, clé dérivée de votre phrase secrète par Argon2id) ; il se verrouille tout seul après inactivité et sa clé est effacée de la mémoire. Le trousseau du système est une option avancée, non recommandée.
- **Paquet chiffré** : les fichiers `.mcfpkg` utilisent le même schéma (Argon2id et AES-256-GCM), avec leur propre mot de passe.
- **Pas de mise à jour automatique** : l’application ne télécharge ni n’installe jamais de mise à jour ; elle peut seulement vous informer qu’une nouvelle version existe. Par défaut, elle vérifie une fois au démarrage (au plus toutes les 24 heures, par une seule requête HTTPS vers `api.github.com` qui ne contient que le numéro de version) ; vous pouvez le désactiver et utiliser le bouton manuel **Vérifier les mises à jour**. Les versions bêta ne sont proposées que si vous cochez **Inclure les préversions (bêta)** (décochée par défaut).
- **Helpers isolés** : RDP et VNC tournent dans des processus séparés. Les secrets leur parviennent par un canal natif, pas par l'interface.

### Avis passé : RUSTSEC-2023-0071 (corrigé)

Le helper RDP dépend d'IronRDP, qui embarque `picky` et une préversion de la bibliothèque `rsa`. Celle-ci est concernée par [RUSTSEC-2023-0071](https://rustsec.org/advisories/RUSTSEC-2023-0071) (attaque « Marvin ») : une fuite d'information par le temps de calcul lors d'un déchiffrement RSA avec une **clé privée**.

- Le client RDP ne déchiffre pas avec une clé privée dont un attaquant pourrait mesurer les temps de calcul ; nous estimons donc l'exposition pratique nulle ou très faible. C'est notre évaluation, pas une preuve formelle.
- Le helper a depuis été mis à jour vers un IronRDP plus récent (`rsa` 0.10 stable via `picky` 7.0.1) : `cargo audit` ne signale plus cet avis, et plus aucune exception n'est en place.
- RDP reste néanmoins expérimental. L’auteur l’a testé depuis Fedora vers Windows (connexion et saisie OK) ; le presse-papiers est indisponible et la passerelle RDS n’est pas testée. Son helper est inclus dans les paquets publiés.

L'état à jour figure dans [SECURITY.md](SECURITY.md) et dans l'[audit des dépendances](docs/security/dependency-audit.md) (en anglais). Pour signaler une faille, suivez [SECURITY.md](SECURITY.md).

## Utiliser le coffre

1. **Créer le coffre.** Le coffre est le mode par défaut pour conserver les secrets : au premier lancement, McFlyConnect propose de le créer. Choisissez une phrase secrète d’au moins 12 caractères et cliquez sur **Créer le coffre**. Le coffre est un seul fichier protégé par cette phrase secrète ; copiez-le sur un autre ordinateur pour le déplacer (même phrase secrète). **Si vous perdez la phrase secrète, vos secrets sont perdus : exportez régulièrement un paquet.** Le trousseau du système (Trousseau macOS, Gestionnaire d’identifiants Windows ou Secret Service) reste une option avancée, non recommandée, et une migration déplace dans le coffre les secrets qu’il contient.
2. **Ajouter un secret.** Ouvrez **Coffre d'identifiants**. Saisissez une référence de votre choix (lettres, chiffres, points, tirets et tirets bas), par exemple `web-prod`, saisissez le secret, vérifiez le **stockage des secrets** (**Coffre chiffré (recommandé)**, le choix par défaut) et cliquez sur **Enregistrer le secret**. Les secrets sont en écriture seule : les valeurs enregistrées ne sont jamais réaffichées, on peut seulement les remplacer ou utiliser **Supprimer la référence**. Pour une clé SSH, indiquez le chemin du fichier sous **Fichier de clé privée SSH** et cliquez sur **Importer un fichier de clé dans le coffre** ; elle est stockée sous la référence saisie plus haut.
3. **L'utiliser dans une session.** Pour une clé, indiquez `vault:<référence>` comme chemin de la clé privée de la session, par exemple `vault:deploy-key`. Pour un mot de passe, saisissez la référence comme référence du mot de passe du coffre.
4. **Verrouiller et déverrouiller.** Le cadenas en haut (ou **Verrouiller le coffre**) retire la clé de la mémoire ; le coffre se verrouille aussi tout seul après 15 minutes d’inactivité par défaut (réglable). Le déverrouillage redemande la phrase secrète.
5. **Sauvegarder.** Utilisez **Exporter un paquet…** (avec un mot de passe de paquet) pour enregistrer sessions et secrets dans un fichier `.mcfpkg`, et **Importer un paquet…** pour les restaurer. L'export demande un coffre déverrouillé.

## Installation

### Téléchargement

Les installateurs sont publiés sur la [page des versions](https://github.com/McFlyPartages/McFlyConnect/releases) lorsqu'une version sort. Les versions ressemblent à `26.12.0` (voir [versionnement](docs/release/versioning.md)) ; une préversion ne contient que le paquet de son suffixe (`-beta.N` : le RPM, `-win.N` : l'installateur Windows et le `.zip` portable). Chaque version contient :

| Système | Fichiers |
| --- | --- |
| Windows, 64 bits | Installateur `.exe` (NSIS) et `.msi` ; `.zip` portable |
| Debian et Ubuntu, x64 | `.deb` |
| Autres Linux, x64 | AppImage |
| Fedora et autres systèmes RPM, x64 | `.rpm` |
| macOS (Apple silicon et Intel) | `.dmg` : construit par le workflow de publication mais **non testé** |

Chaque version comporte aussi des fichiers de sommes de contrôle (`SHA256SUMS.txt` pour tous les fichiers, plus un par plateforme). Pour vérifier un téléchargement sous Linux, lancez `sha256sum -c --ignore-missing SHA256SUMS.txt` dans le dossier qui le contient ; sous Windows, comparez la sortie de `Get-FileHash` avec la ligne correspondante. Les sommes de contrôle détectent un téléchargement corrompu, elles ne sont pas une signature de l'éditeur, et les installateurs ne sont pas signés : votre système peut afficher un avertissement.

Le helper RDP expérimental est inclus dans tous les paquets.

La version portable pour Windows s'utilise sans installation et garde ses données dans son propre dossier : voir le [guide](docs/user-guide/fr/01-premiers-pas.md#version-portable-windows). Un Flatpak est à l'étude.

### Compilation depuis les sources

Il faut Rust 1.90 ou plus récent, Node.js 22, pnpm 10 et les [prérequis de Tauri](https://v2.tauri.app/start/prerequisites/). Sous Debian et Ubuntu, la CI installe `libwebkit2gtk-4.1-dev`, `build-essential`, `libxdo-dev`, `libssl-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev` et `patchelf`.

```bash
git clone https://github.com/McFlyPartages/McFlyConnect.git
cd McFlyConnect
pnpm --dir apps/desktop install --frozen-lockfile
pnpm --dir apps/desktop tauri dev
```

Pour construire un paquet, lancez `pnpm tauri build --bundles rpm` (ou `deb`, `appimage`) depuis `apps/desktop`. Pour y inclure le helper RDP expérimental dans un paquet que vous construisez vous-même, définissez `MCFLYCONNECT_BUNDLE_EXPERIMENTAL_RDP=1` avant la commande (le workflow de publication le fait).

Lancez `cargo xtask check` avant de proposer une modification ; voir [CONTRIBUTING.md](CONTRIBUTING.md).

## Documentation

Le [guide utilisateur](docs/user-guide/fr/index.md) couvre l’installation, les sessions, les protocoles, le coffre, les extraits et macros, les paquets et les réglages. Voir aussi : [raccourcis clavier](docs/keyboard-shortcuts.md), [architecture](docs/architecture.md), [feuille de route (héritée de MobaRust)](ROADMAP.md) (en anglais).

## Soutenir le projet

McFlyConnect est gratuit. S'il vous est utile et que vous souhaitez aider, vous pouvez le soutenir ici :

<a href="https://ko-fi.com/mcflypartages"><img src="https://storage.ko-fi.com/cdn/kofi3.png?v=3" alt="Soutenir sur Ko-fi" height="36" /></a> <a href="https://fr.tipeee.com/mcflypartages"><img src="docs/assets/support-tipeee.fr.svg" alt="Soutenir sur Tipeee" height="36" /></a>

**Me suivre** : [site](https://mcflypartages.fr/) · [Mastodon](https://mastodon.social/@McFlyPartages) · [Facebook](https://www.facebook.com/McFlyPartages) · [X](https://x.com/McFlyPartages)

## Licence et attribution

McFlyConnect est distribué sous [licence Apache 2.0](LICENSE). Il est issu d'un fork de [MobaRust](https://github.com/OthmaneBlial/MobaRust) d'Othmane Blial. Le fichier [NOTICE](NOTICE) conserve les mentions de droits d'auteur et d'attribution, y compris celles des bibliothèques `russh` et `russh-sftp` incluses dans le dépôt.

McFlyConnect est indépendant et n'est pas affilié à Mobatek ni à MobaXterm.
