[English](../en/02-sessions-et-sections.md) · [Français](02-sessions-et-sections.md)

# 2. Sessions et sections

Une **session** est un profil de connexion enregistré (hôte, port, utilisateur, authentification, options). Les **sections** regroupent les sessions dans la barre latérale.

## Créer une session

La méthode habituelle est la [connexion rapide](01-premiers-pas.md#connexion-rapide) : après une connexion réussie, McFlyConnect demande un nom (**Enregistrer cette session SSH sous**, ou l’équivalent pour Telnet, série, RDP et VNC) et ajoute la session à la barre latérale. Pour RDP et VNC, le mot de passe saisi n’est jamais enregistré.

Vous pouvez aussi [importer](#importer-des-sessions) des sessions depuis MobaXterm ou depuis un fichier de configuration OpenSSH.

## Ouvrir, modifier, dupliquer, supprimer

- **Ouvrir** : cliquez sur la session dans la barre latérale.
- **Modifier** : utilisez le crayon sur la ligne de la session (**Modifier la session**). Dans l’éditeur, vous pouvez changer le nom de la session, l’icône, la section, les étiquettes, la couleur, le dossier et la commande de démarrage (sessions SSH et locales), les notes et, pour SSH, l’authentification et les variables d’environnement.
- **Dupliquer** : dans l’éditeur, cliquez sur **Dupliquer le profil enregistré** et saisissez un nom pour la copie.
- **Supprimer** : utilisez la corbeille sur la ligne de la session (**Supprimer la session**) ; une confirmation est demandée.
- **Plusieurs à la fois** : le menu **Importer** de la barre latérale propose **Modifier plusieurs sessions…**.

![L’éditeur de session SSH.](../images/session-editor-ssh.fr.png)

Le champ **Section** de l’éditeur correspond à la section où la session est rangée ; **Étiquettes** et **Notes** servent à la retrouver et à la documenter.

L’éditeur affiche le **Point de terminaison** (hôte et port) en lecture seule. **L’hôte, le port, l’hôte de rebond et la redirection X11 ne peuvent pas y être modifiés.** Ils se règlent dans la [connexion rapide](01-premiers-pas.md#connexion-rapide) (**Options avancées**) et sont conservés avec la session quand vous l’enregistrez. Pour en changer un, reconnectez-vous depuis la connexion rapide, enregistrez la session sous un nouveau nom et supprimez l’ancienne.

### Icônes, favoris et couleurs

- **Icône** : choisissez l’une des icônes de service dans l’éditeur, ou dès la création de la session dans la connexion rapide.
- **Favoris** : l’étoile sur la ligne de la session (**Ajouter aux favoris**) marque un favori. Le filtre **Favoris** en haut de la barre latérale n’affiche que ceux-là ; **Récentes** montre les sessions utilisées dernièrement.
- **Couleur de la session** : marque la session et ses onglets sur cet ordinateur uniquement.

### Commande de démarrage

Une session SSH ou locale peut exécuter une **Commande de démarrage** à son ouverture. Par défaut, McFlyConnect demande de la confirmer à chaque fois. **Exécuter la commande de démarrage sans demander** supprime la question sur cet ordinateur jusqu’à ce que la commande change.

## Sections

Les sections sont les dossiers de la barre latérale. Elles peuvent être imbriquées (jusqu’à 8 niveaux) et peuvent être vides.

Il n’y a pas de menu clic droit. Les actions de section sont de petits boutons qui apparaissent sur la ligne de la section quand vous la survolez, chacun avec une infobulle :

1. **Créer** : cliquez sur l’icône **Nouvelle section** à côté de **Sessions** et saisissez un nom. Utilisez `/` pour une sous-section, par exemple `Production/Web`.
2. **Placer une session dans une section** : faites glisser la session sur une section (glisser-déposer), ou renseignez le champ **Section** dans l’éditeur de session.
3. **Renommer** : le bouton crayon de la ligne de la section, infobulle **Renommer cette section**. Vous pouvez déplacer la section dans l’arborescence en changeant le chemin avec `/`.
4. **Supprimer** : le bouton corbeille de la ligne de la section, infobulle **Supprimer cette section (ses sessions sont conservées)**. Ses sessions sont conservées et remontent dans la section parente (ou dans **Sans section**).
5. **Replier et déplier** : cliquez sur le nom d’une section, ou utilisez **Replier toutes les sections** et **Déplier toutes les sections**. McFlyConnect se souvient des sections repliées.

La même ligne propose aussi des boutons pour ouvrir toutes ses sessions SSH d’un coup, choisir celles à ouvrir, et épingler le groupe en haut, et affiche le nombre de sessions qu’elle contient.

![Les sections dans la barre latérale : quatre dépliées, une repliée.](../images/sidebar-sections.fr.png)

## Recherche et filtres

La zone **Rechercher des sessions** filtre par nom, adresse, protocole et étiquettes. Les boutons **Toutes**, **Favoris** et **Récentes** affinent encore la liste.

## Importer des sessions

Le menu **Importer** de la barre latérale propose :

- **Importer depuis MobaXterm…** : choisissez un export de sessions MobaXterm (`.mxtsessions`, `.moba` ou `.ini`). Relisez les sessions importables et les entrées ignorées, puis importez. **Les mots de passe ne sont jamais lus.**
- **Importer une configuration OpenSSH…** : importe les hôtes d’un fichier de configuration OpenSSH.
- **Importer un export McFlyConnect…** et **Exporter les sessions…** : échangent un fichier de sessions **sans secrets**. Pour déplacer aussi les secrets, utilisez [un paquet chiffré](06-export-import-paquet.md).
