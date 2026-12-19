[English](../en/index.md) · [Français](index.md)

# Guide utilisateur de McFlyConnect

McFlyConnect est un client de bureau pour l’accès à distance et l’administration de systèmes : SSH, SFTP/SCP, RDP, VNC, Telnet, série et terminaux locaux, avec un coffre protégé par mot de passe pour vos identifiants.

Ce guide décrit ce que fait l’application aujourd’hui. Les points marqués **non testé** existent dans le code mais n’ont pas été vérifiés par le projet en conditions réelles (par exemple les versions macOS, ou RDP face à un vrai serveur Windows).

## Libellés non traduits

Dans l’interface française, certains libellés ne sont pas encore traduits et s’affichent en anglais ; ce guide les cite tels quels. C’est le cas de : l’éditeur de session (Folder, Tags, Notes, Startup directory, Startup command, Keepalive interval, Remote environment, Method, Domain, Password, Server certificate SHA-256, Gateway endpoint, Gateway username, Gateway credential reference, Width, Height) ; la connexion rapide (Protocol, Host, Port, Username, Authentication, Jump host, Known hosts file, Pinned SHA-256 fingerprint, Local X11 display target, Connect SSH…) ; les listes d’extraits et de macros (« 2 saved », « Send text · … ») ; le bouton « Set… » du coffre ; l’import de paquet (messages de conflit, « Application settings »). Une traduction complète est prévue.

## Sommaire

1. [Premiers pas](01-premiers-pas.md) : installation, premier lancement, l’interface, la connexion rapide, la palette de commandes.
2. [Sessions et sections](02-sessions-et-sections.md) : créer, modifier, organiser et rechercher vos sessions ; importer depuis MobaXterm.
3. [Protocoles](03-protocoles.md) : SSH, SFTP/SCP et le panneau Fichiers, VNC, RDP (expérimental), Telnet, série, terminaux locaux et WSL, tunnels.
4. [Le coffre d’identifiants](04-coffre.md) : créer le coffre, y ranger mots de passe et clés SSH, les utiliser dans les sessions.
5. [Extraits et macros](05-snippets-et-macros.md) : à quoi ils servent, avec un exemple pas à pas de chacun.
6. [Exporter et importer un paquet](06-export-import-paquet.md) : sauvegarder ou déplacer toute votre configuration dans un fichier `.mcfpkg` chiffré.
7. [Réglages](07-reglages.md) : langue, thème, raccourcis clavier et autres réglages.
8. [Sécurité et dépannage](08-securite-et-depannage.md) : clés d’hôte, bonnes pratiques, problèmes courants.

Retour au [README du projet](../../../README.fr.md).

## Soutenir et suivre

McFlyConnect est gratuit. S’il vous est utile, vous pouvez le soutenir sur [Ko-fi](https://ko-fi.com/mcflypartages) ou [Tipeee](https://fr.tipeee.com/mcflypartages).

Suivre McFlyPartages : [site](https://mcflypartages.fr/) · [Mastodon](https://mastodon.social/@McFlyPartages) · [Facebook](https://www.facebook.com/McFlyPartages) · [X](https://x.com/McFlyPartages)
