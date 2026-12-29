[English](../en/01-premiers-pas.md) · [Français](01-premiers-pas.md)

# 1. Premiers pas

## Installation

Les installateurs sont publiés sur la [page des versions](https://github.com/McFlyPartages/McFlyConnect/releases) du projet lorsqu’une version sort.

| Système | Format | Remarques |
| --- | --- | --- |
| Windows, 64 bits | Installateur (`.exe`) et `.msi` | Non signé : Windows peut afficher un avertissement. |
| Windows, 64 bits, portable | `-portable.zip` | Sans installation, voir [plus bas](#version-portable-windows). |
| Debian et Ubuntu, x64 | `.deb` | |
| Autres Linux, x64 | AppImage | Rendez-le exécutable (`chmod +x`) puis lancez-le. |
| Fedora et autres systèmes RPM | `.rpm` | Publié avec chaque version, préversions comprises. Pour `dnf`, le paquet s’appelle `mc-fly-connect`. |
| macOS | `.dmg` | Construit par le workflow de publication, **non testé** par McFlyConnect. |

Les versions sont numérotées `AA.M.N` (par exemple `26.12.0`, voir le [versionnement](../../release/versioning.md)) ; une préversion ne contient que le paquet de son suffixe (`-beta.N` : le `.rpm`, `-win.N` : le `.exe` et le `.zip` portable Windows). Chaque version comporte un fichier `SHA256SUMS.txt` pour vérifier votre téléchargement (voir le [README](../../../README.fr.md#téléchargement)).

Pour compiler depuis les sources ou construire un RPM, voir [Installation dans le README](../../../README.fr.md#installation). Le helper RDP est inclus dans les paquets, mais RDP est expérimental (voir [Protocoles](03-protocoles.md#rdp-expérimental)).

### Version portable (Windows)

1. Extrayez tout le `.zip` dans un dossier où vous pouvez écrire (une clé USB par exemple), pas dans `Program Files`.
2. Lancez `mcflyconnect.exe`. Gardez `portable.flag` et le dossier `helpers` à côté de lui.

Les sessions, les réglages, le coffre et le profil du moteur Web sont rangés dans `portable-data`, dans le même dossier. L’option du trousseau du système, si vous la choisissez, reste sur l’ordinateur : gardez le coffre chiffré pour emporter vos secrets. Le composant Microsoft WebView2 doit être présent (il fait partie de Windows 11 et de la plupart des Windows 10).

Pour mettre à jour, fermez McFlyConnect et extrayez le nouveau `.zip` par-dessus le dossier : `portable-data` n’est pas dans l’archive et il est conservé.

## Premier lancement

Au premier lancement, la barre latérale affiche un panneau **Ajoutez vos serveurs** avec trois boutons :

- **Importer depuis MobaXterm** et **Importer une configuration OpenSSH** reprennent vos sessions existantes (voir [Sessions et sections](02-sessions-et-sections.md#importer-des-sessions)).
- **Connectez-vous à un serveur** ouvre la connexion rapide.

Au premier lancement, McFlyConnect propose aussi de créer votre coffre chiffré (voir [Le coffre](04-coffre.md#créer-le-coffre)) ; **Plus tard** le reporte.

Vous pouvez aussi ouvrir un terminal local à tout moment avec **Nouveau terminal**.

## L’interface

![La fenêtre de McFlyConnect : sections et sessions dans la barre latérale, un terminal local et les onglets de l’espace de travail.](../images/sidebar-sections.fr.png)

- **Barre supérieure.** **Connexion rapide**, **Commandes** (la palette de commandes), le menu **Outils** (**Macros**, **Extraits**, **Coffre d’identifiants**, **Diagnostics réseau**, **Historique d’audit**), le bouton de thème (soleil ou lune), **Aide** et **Réglages**.
- **Barre latérale.** **Nouveau terminal**, une zone **Rechercher des sessions**, les filtres **Toutes**, **Favoris** et **Récentes**, puis vos sessions regroupées en sections. Le menu **Importer** sert à importer et exporter des sessions. La barre latérale peut être repliée et redimensionnée.
- **Onglets de l’espace de travail.** **Terminal**, **Fichiers**, **Tunnels** et **Transferts**. Pour une session SSH, un onglet **Moniteur** apparaît aussi (un instantané en lecture seule du système distant). Les onglets Fichiers et Tunnels agissent sur la session SSH actuellement sélectionnée.
- **Onglets de terminal.** Chaque connexion s’ouvre dans son propre onglet. Un terminal peut être divisé vers la droite ou vers le bas.

Les diagnostics réseau et l’historique d’audit ne sont pas couverts par ce guide.

## Connexion rapide

La connexion rapide ouvre une nouvelle connexion sans session enregistrée. Ouvrez-la avec le bouton **Connexion rapide** ou avec le raccourci affiché dessus (par défaut `Ctrl+K`).

1. Choisissez le **Protocole** : **SSH**, **Telnet · non chiffré**, **RDP · expérimental**, **VNC · expérimental** ou **Périphérique série**.
2. Renseignez l’hôte, le port et l’utilisateur. Vous pouvez aussi coller un lien comme `ssh://admin@192.0.2.10:22` dans **Raccourci SSH ou URI de connexion** puis cliquer sur **Appliquer** ; les liens `ssh://`, `telnet://`, `rdp://` et `vnc://` sont acceptés.
3. Pour SSH, choisissez l’**Authentification** : **Mot de passe ou code à usage unique** (saisi quand le serveur le demande, jamais enregistré), **Fichier de clé privée**, **Agent SSH**, **Mot de passe enregistré dans le coffre** ou **Réponse à usage unique enregistrée dans le coffre**.
4. Ouvrez les **Options avancées** si vous avez besoin d’un hôte de rebond, d’une empreinte de clé d’hôte épinglée, d’un intervalle de maintien de connexion, de variables d’environnement ou de la redirection X11.
5. Cliquez sur **Se connecter en SSH** (le bouton porte le nom du protocole : **Se connecter en Telnet**, **Se connecter en RDP**, **Se connecter en VNC**, **Se connecter au port série**). Si le serveur est nouveau, McFlyConnect vous demande d’abord de confirmer son empreinte (voir [Sécurité](08-securite-et-depannage.md#clés-dhôte)).
6. Une fois connecté, McFlyConnect propose d’enregistrer la session (**Enregistrer cette session SSH sous**). Saisissez un nom pour la garder dans la barre latérale, ou laissez le champ vide pour passer.

![La fenêtre de connexion rapide avec le protocole SSH sélectionné.](../images/quick-connect.fr.png)

## Palette de commandes

Ouvrez la palette avec **Commandes** (par défaut `Ctrl+Shift+P`) et saisissez du texte pour filtrer. Elle liste les actions principales (nouveau terminal local, nouveau shell d’un type donné, connexion rapide, ouvrir SFTP, réglages, coffre d’identifiants, extraits, macros, historique d’audit, diviser à droite ou vers le bas, renommer, fermer ou rouvrir un onglet, diffuser la saisie, afficher ou masquer la barre latérale, enregistrer la sortie du terminal) ainsi que vos sessions enregistrées : choisissez-en une pour vous y connecter.

Tous les raccourcis par défaut sont listés dans les [Réglages](07-reglages.md#raccourcis-clavier).
