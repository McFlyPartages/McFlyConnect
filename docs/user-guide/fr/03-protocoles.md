[English](../en/03-protocoles.md) · [Français](03-protocoles.md)

# 3. Protocoles

Tous les protocoles s’ouvrent depuis la [connexion rapide](01-premiers-pas.md#connexion-rapide) ou depuis une session enregistrée. Les hôtes des exemples utilisent des adresses de documentation (`192.0.2.x`, `198.51.100.x`, `203.0.113.x`).

## SSH

SSH donne, sur une même connexion, un terminal, le panneau Fichiers (SFTP), des tunnels et un moniteur système.

![Un onglet de terminal (ici un terminal local ; un terminal SSH a le même aspect et peut avoir le panneau Fichiers à côté).](../images/ssh-terminal.fr.png)

### Authentification

Dans la connexion rapide, ou dans le champ **Méthode** de l’éditeur de session :

| Méthode | Ce qu’elle fait |
| --- | --- |
| **Agent SSH** / **Agent SSH local** | Utilise les clés déjà chargées dans votre agent SSH. |
| **Fichier de clé privée** / **Chemin de la clé privée** | Utilise un fichier de clé (OpenSSH, PEM et PuTTY `.ppk`). Le fichier reste où il est. Si la clé a une phrase secrète, McFlyConnect la demande à la connexion, ou la lit dans le coffre si vous indiquez un **Nom de la phrase secrète dans le coffre** / une **Référence d’identifiant de la phrase secrète**. |
| **Mot de passe enregistré dans le coffre** / **Référence du mot de passe du coffre** | Lit le mot de passe dans le [coffre](04-coffre.md) grâce à sa référence. |
| **Mot de passe ou code à usage unique** | Vous le saisissez quand le serveur le demande. Il n’est pas enregistré. |
| **Réponse à usage unique enregistrée dans le coffre** / **Réponse du coffre au clavier interactif** | Répond aux invites masquées du serveur avec un secret du coffre. |

Le bouton **Parcourir…** à côté d’un chemin de clé (et de **Fichier known_hosts** dans la connexion rapide) ouvre le sélecteur de fichiers du système, dans `~/.ssh` s’il existe ; seul le chemin choisi est utilisé, le sélecteur ne lit pas le fichier.

Une clé rangée dans le coffre s’utilise en écrivant `vault:<référence>` comme chemin de la clé privée (voir [le coffre](04-coffre.md#utiliser-le-coffre-dans-une-session)).

### Hôte de rebond

Dans la connexion rapide, ouvrez les **Options avancées** et renseignez **Hôte de rebond** (avec **Port de rebond** et **Utilisateur de rebond**). La connexion passe par ce bastion, authentifié avec votre agent SSH.

![La connexion rapide avec les options avancées ouvertes.](../images/quick-connect-advanced.fr.png)

Les réglages d’hôte de rebond et de X11 (ci-dessous) n’existent que dans la connexion rapide. L’éditeur de session ne les affiche pas, mais ils sont conservés avec la session si vous l’enregistrez après la connexion. Pour les changer, reconnectez-vous depuis la connexion rapide et enregistrez sous un nouveau nom.

### Redirection X11

La redirection X11 affiche sur votre ordinateur un programme graphique distant. Il faut un serveur X local (par exemple XQuartz sous macOS, ou un serveur X sous Windows).

1. Dans la connexion rapide, ouvrez les **Options avancées**.
2. Cochez **Activer la redirection X11 via SSH**.
3. Dans **Affichage X11 local (cible)**, indiquez où écoute votre serveur X, par exemple `tcp://127.0.0.1:6000` (sous Linux et macOS, un chemin de socket `unix:///…` est aussi accepté).
4. Cochez éventuellement **N’autoriser qu’une seule connexion X11**.

Si l’affichage est inaccessible, McFlyConnect indique « L’affichage X11 est indisponible. Vérifiez votre serveur X local. » La redirection X11 n’a pas été testée sur toutes les plateformes.

### Maintien de connexion, reconnexion et environnement

- **Intervalle keepalive** : vide = valeur par défaut de 15 secondes ; `0` désactive les messages keepalive.
- **Environnement distant** : une variable `NOM=valeur` par ligne, appliquée à ce shell SSH uniquement. N’y mettez pas de mots de passe.
- La reconnexion automatique se règle dans les [Réglages](07-reglages.md#résilience-ssh).

## SFTP, SCP et le panneau Fichiers

Pour une session SSH, les fichiers du serveur s’affichent dans un panneau accolé au terminal (affichez-le ou masquez-le avec **Fichiers à côté du terminal**), et en grand dans l’onglet **Fichiers**. L’onglet Fichiers agit sur la session SSH actuellement sélectionnée.

- **Naviguer** : cliquez sur les dossiers ; utilisez **Dossier parent** (qui fonctionne encore après une erreur), **Dossier personnel** et **Actualiser le dossier**. Le chemin absolu courant s’affiche au-dessus de la liste ; dans l’onglet **Fichiers**, c’est un champ modifiable : saisissez un chemin et validez avec Entrée.
- **Télécharger** : utilisez le bouton de téléchargement d’un fichier, ou **Télécharger le dossier** sur un dossier.
- **Envoyer** : **Envoyer des fichiers** ou **Envoyer un dossier**, ou faites glisser des fichiers et dossiers de votre ordinateur dans le panneau (**Déposez des fichiers ou des dossiers pour les envoyer par SFTP**).
- **Gérer** : **Nouveau dossier**, renommer, supprimer (seuls les dossiers vides peuvent l’être), changer les permissions, copier le chemin.
- **Modifier** : les fichiers texte s’ouvrent dans l’éditeur intégré et s’enregistrent sur le serveur ; l’éditeur vous avertit si le fichier a changé sur le serveur entre-temps.
- **Transport** : **SFTP · recommandé** est la valeur par défaut et gère les dossiers. **SCP · fichiers (ancien protocole)** existe pour la compatibilité avec des fichiers isolés ; les dossiers passent toujours par SFTP.

L’onglet **Transferts** montre la file des envois et téléchargements : vous pouvez annuler ou relancer un transfert. La liste n’est conservée que jusqu’à la fermeture de l’application.

## VNC

VNC est **expérimental**. Choisissez **VNC · expérimental** dans la connexion rapide.

- Par défaut, VNC ne se connecte qu’à des adresses de bouclage (`127.0.0.1`), car VNC en clair sur TCP n’est pas chiffré. Pour joindre un serveur distant, passez par un [tunnel SSH](#tunnels), ou cochez explicitement **Autoriser VNC non chiffré sur TCP** (une confirmation s’affiche à chaque connexion).
- **Qualité** : **Équilibré**, **Faible latence** ou **Faible bande passante**.
- **Activer la redirection du presse-papiers** est désactivé par défaut.
- **Reconnecter après une perte de connexion** réessaie un nombre limité de fois.

## RDP (expérimental)

RDP est **expérimental**. L’auteur l’a testé depuis Fedora vers Windows (connexion et saisie OK) ; le presse-papiers est indisponible et la passerelle RDS n’est pas testée. Le helper RDP est inclus dans les paquets publiés. Si vous construisez un paquet vous-même, définissez `MCFLYCONNECT_BUNDLE_EXPERIMENTAL_RDP=1` pour l’inclure (voir le [README](../../../README.fr.md#installation)) ; sans le helper, RDP n’est pas disponible dans ce paquet.

Choisissez **RDP · expérimental** dans la connexion rapide, puis renseignez l’hôte, le port et l’utilisateur. Autres champs :

- **Domaine** (facultatif).
- **Mot de passe** : utilisé pour cette connexion uniquement, gardé en mémoire, jamais enregistré. Ou indiquez une **Référence d’identifiant** (voir plus bas).
- **Certificat du serveur SHA-256** (facultatif) : Windows présente normalement un certificat auto-signé que McFlyConnect refuse. Connectez-vous une fois : l’erreur affiche l’empreinte du certificat ; collez-la ici pour faire confiance exactement à ce certificat.
- **Profondeur de couleur** (16 ou 32 bits), largeur et hauteur, redirection du presse-papiers (uniquement quand McFlyConnect tourne lui-même sous Windows ; sous Linux elle est indisponible, et une étude de faisabilité figure dans [`docs/design/rdp-clipboard-linux.md`](../../design/rdp-clipboard-linux.md), non implémentée), reconnexion. L’audio n’est pas pris en charge.

### Les champs de passerelle (Passerelle Bureau à distance)

![Les champs de passerelle RDP dans l’éditeur de session.](../images/rdp-gateway-fields.fr.png)

**Point de terminaison de la passerelle**, **Nom d’utilisateur de la passerelle** et **Référence d’identifiant de la passerelle** servent à une **passerelle Bureau à distance (RD Gateway, aussi appelée passerelle RDS)** : un serveur, souvent en bordure d’un réseau d’entreprise, qui relaie les connexions RDP vers des machines qu’on ne peut pas joindre directement. Votre client RDP parle à la passerelle (par exemple `rdg.example.com:443`), et la passerelle transmet à la machine cible.

**Laissez les trois champs vides** si vous vous connectez directement à la machine, ce qui est le cas courant à la maison ou sur un réseau local. Ne les remplissez que si votre administrateur vous a donné l’adresse d’une passerelle. Ils vont ensemble : si vous en remplissez un, les trois sont obligatoires.

| Champ | Que saisir |
| --- | --- |
| **Point de terminaison de la passerelle** | L’adresse et le port de la passerelle, sous la forme `hôte:port`, par exemple `rdg.example.com:443`. |
| **Nom d’utilisateur de la passerelle** | Le compte qui s’authentifie auprès de la passerelle (il peut différer de celui de la machine cible). |
| **Référence d’identifiant de la passerelle** | **Le nom d’une entrée du [coffre](04-coffre.md)**, pas le mot de passe lui-même. Créez d’abord cette entrée dans le **Coffre d’identifiants** (par exemple la référence `rdg-password` avec le mot de passe de la passerelle comme secret), puis saisissez `rdg-password` ici. |

McFlyConnect n’utilise que la passerelle que vous saisissez : il ne lit jamais les réglages de passerelle de votre système. La passerelle **n’a pas été testée** avec un vrai serveur.

## Telnet

Choisissez **Telnet · non chiffré**. Tout, mots de passe compris, circule en clair : ne l’utilisez que sur un réseau de confiance. Un lien `telnet://` fonctionne dans la connexion rapide.

## Série

Choisissez **Périphérique série**. Saisissez le **Chemin du périphérique** (par exemple `/dev/ttyUSB0` ou `COM3` ; le bouton d’actualisation liste les ports détectés) et réglez le **Débit en bauds**, les **Bits de données**, les **Bits d’arrêt**, la parité, le **Contrôle de flux** et la **Fin de ligne**. Le trafic série n’est pas chiffré.

## Terminaux locaux et WSL

- **Nouveau terminal** (`Ctrl+N`) ouvre un shell local. La palette de commandes propose aussi un shell d’un type donné (par exemple bash, zsh, fish sous Unix ; PowerShell ou cmd sous Windows).
- Sous **Windows**, **Nouveau terminal WSL** (menu à côté de **Nouveau terminal**, ou la palette) ouvre une distribution WSL. WSL n’est disponible que dans la version Windows.

## Tunnels

L’onglet **Tunnels** gère la redirection de ports à travers la session SSH sélectionnée.

1. Sélectionnez un terminal SSH, puis ouvrez l’onglet **Tunnels**.
2. Choisissez le type : **Nouvelle redirection locale** (écoute sur cet ordinateur, atteint un service vu depuis le serveur), **Nouvelle redirection distante** (écoute sur le serveur, atteint un service vu depuis cet ordinateur) ou **Nouveau proxy SOCKS5** (un proxy SOCKS5 local à travers le serveur).
3. Renseignez l’hôte et le port d’écoute (`0` = automatique) et, sauf pour SOCKS5, l’hôte et le port cibles. L’hôte d’écoute est par défaut le bouclage : ne l’élargissez que si vous voulez exposer l’écouteur.
4. Cliquez sur **Démarrer le tunnel**. **Arrêter le tunnel** l’interrompt.

Exemple : pour atteindre une interface web sur `198.51.100.20:8080` depuis le serveur `192.0.2.10`, créez une redirection locale avec l’écoute `127.0.0.1` port `8080` et la cible `198.51.100.20` port `8080`, puis ouvrez `http://127.0.0.1:8080` dans votre navigateur.
