[English](../en/04-coffre.md) · [Français](04-coffre.md)

# 4. Le coffre d’identifiants

Le coffre conserve vos mots de passe et vos clés privées SSH pour que vous n’ayez jamais à les saisir dans une session. Une session ne contient qu’une **référence**, un nom que vous avez choisi comme `web-prod`. À la connexion, l’application lit elle-même le secret dans le coffre.

**Les secrets sont en écriture seule.** Une fois enregistré, un secret n’est plus jamais affiché ni renvoyé à l’interface. Vous pouvez le remplacer ou le supprimer, pas le relire.

![La fenêtre Coffre d’identifiants.](../images/vault-dialog.fr.png)

En haut de la fenêtre, **Références d’identifiants enregistrées** liste toutes les références connues de l’application : celles utilisées par vos sessions enregistrées, même si aucun secret n’est encore enregistré pour elles, et celles rangées dans le coffre. Chaque ligne indique la référence, qui l’utilise (**Utilisé par** suivi des noms de sessions, ou **Utilisé par aucune session enregistrée**) et son état : **Enregistré · coffre** ou **Enregistré · trousseau**, ou **Aucun secret enregistré** en rouge quand une session pointe vers une référence qui n’a pas encore de secret. Le bouton **Définir…** d’une ligne remplit le formulaire en dessous pour cette référence : il ne reste qu’à saisir le secret. La liste n’affiche jamais un secret.

## Le coffre est le mode par défaut

Les nouveaux secrets vont par défaut dans le **coffre chiffré** : un seul fichier (`vault.bin`) dans le dossier de données de l’application, protégé par une phrase secrète de votre choix (AES-256-GCM, clé dérivée avec Argon2id). Rien d’autre à activer.

| Stockage | Fonctionnement | Statut |
| --- | --- | --- |
| **Coffre chiffré** | Vous le déverrouillez avec votre phrase secrète ; il se verrouille tout seul après un temps d’inactivité. Vous pouvez le déplacer sur un autre ordinateur en copiant le fichier. | **Par défaut, recommandé.** |
| **Trousseau du système** | Trousseau macOS, Gestionnaire d’identifiants Windows, Secret Service sous Linux. Pas de phrase secrète, mais lié à votre session sur cet ordinateur, taille d’entrée limitée (clés SSH) et absent des paquets de sauvegarde. | **Avancé, non recommandé** ; il sera supprimé dans une prochaine version. À choisir dans **Réglages → Où stocker les nouveaux secrets**. |

Les secrets déjà enregistrés dans le trousseau continuent de fonctionner : quand une session en a besoin, McFlyConnect lit d’abord le coffre, puis le trousseau. Vous pouvez les déplacer avec [la migration](#migrer-vos-secrets-du-trousseau).

Dans les **Réglages**, l’état du coffre affiche le nom du fichier ; survolez-le pour voir le chemin complet sur votre ordinateur. Évitez de publier ce chemin dans une capture d’écran : il révèle votre dossier de données.

## Créer le coffre

Au premier lancement (ou dès qu’un secret doit être enregistré alors qu’aucun coffre n’existe), McFlyConnect propose de le créer :

1. Saisissez une phrase secrète d’**au moins 12 caractères** et confirmez-la.
2. Cliquez sur **Créer le coffre**. Le coffre est créé et déverrouillé. **Plus tard** laisse l’application utilisable ; la fenêtre revient quand un secret doit être enregistré. Vous pouvez aussi cliquer sur le cadenas en haut.

**Si vous perdez cette phrase secrète, vos secrets sont perdus : McFlyConnect ne peut pas la récupérer.** Exportez régulièrement un paquet de sauvegarde (voir plus bas).

## Déverrouiller et verrouiller

- Si le coffre existe et qu’il est verrouillé, McFlyConnect propose de le déverrouiller au démarrage, puis à nouveau quand vous ouvrez une session qui utilise un secret enregistré. **Plus tard** ferme la fenêtre.
- Le cadenas en haut indique l’état (verrouillé ou déverrouillé) ; cliquez dessus pour verrouiller le coffre tout de suite, ou le déverrouiller. **Verrouiller le coffre** dans les Réglages fait la même chose. Le verrouillage retire la clé de la mémoire ; les sessions déjà connectées restent ouvertes.
- **Verrouillage automatique :** après un temps d’inactivité dans l’application (**Réglages → Verrouiller le coffre après inactivité** : 5, 15 par défaut, 30 ou 60 minutes, ou jamais), le coffre se verrouille tout seul.

## Migrer vos secrets du trousseau

Si des sessions enregistrées pointent encore vers des secrets du trousseau du système, McFlyConnect propose de les migrer quand le coffre est déverrouillé ; le bouton **Migrer mes secrets du trousseau vers le coffre** du **Coffre d’identifiants** le fait à tout moment.

- La fenêtre liste les **noms** des références concernées (jamais leurs valeurs).
- Chaque secret est copié dans le coffre puis **relu pour vérifier la copie**. Un secret déjà présent dans le coffre n’est jamais écrasé. L’échec d’une référence n’arrête pas les autres ; le rapport indique combien ont été migrées, ignorées et en échec.
- Le trousseau est **laissé intact** par défaut. Ensuite, **Supprimer du trousseau…** (après confirmation) efface les entrées dont la copie a été vérifiée.
- Les secrets d’une ancienne installation sous l’ancien nom de l’application (MobaRust) sont recherchés aussi.

## Ajouter un mot de passe

1. Ouvrez **Outils → Coffre d’identifiants**.
2. Dans **Référence d’identifiant**, saisissez un nom composé de lettres, chiffres, points, tirets et tirets bas, par exemple `admin-ssh-password`.
3. Saisissez le mot de passe dans **Secret**. **Afficher pendant la saisie** permet de le vérifier.
4. **Stockage des secrets** propose par défaut **Coffre chiffré (recommandé)** (l’application vous propose de le créer ou de le déverrouiller si besoin) ; **Trousseau du système (avancé, non recommandé)** est l’option avancée.
5. Cliquez sur **Enregistrer le secret**. Les champs sont vidés.

Pour changer un secret, saisissez la même référence avec un nouveau secret et enregistrez. Pour en supprimer un, saisissez sa référence et cliquez sur **Supprimer la référence**. La liste **Références d’identifiants enregistrées** montre les références, leur état et si une session enregistrée les utilise.

## Ajouter une clé SSH

1. Dans le **Coffre d’identifiants**, saisissez une **Référence d’identifiant**, par exemple `deploy-key`, et choisissez le stockage.
2. Sous **Fichier de clé privée SSH**, saisissez le chemin du fichier de clé (par exemple `~/.ssh/id_ed25519`), ou cliquez sur **Parcourir…** pour le choisir dans le sélecteur de fichiers du système (il s’ouvre dans `~/.ssh` si ce dossier existe).
3. Cliquez sur **Importer un fichier de clé dans le coffre**. Le fichier est lu par l’application et rangé sous la référence. Le fichier d’origine n’est pas modifié ; supprimez-le ou protégez-le vous-même si vous le souhaitez.

Si la clé a elle-même une phrase secrète, rangez cette phrase secrète sous une autre référence et indiquez-la dans la session (voir ci-dessous), ou laissez vide : McFlyConnect la demandera à la connexion.

## Utiliser le coffre dans une session

Pour un **mot de passe** : dans l’éditeur de session, réglez **Méthode** sur **Référence du mot de passe du coffre** et saisissez la référence (par exemple `admin-ssh-password`) dans **Référence d’identifiant**. Dans la connexion rapide, choisissez **Mot de passe enregistré dans le coffre**. Le bouton **Définir ou remplacer ce secret…** de l’éditeur range un nouveau secret pour la référence dans le stockage choisi dans les Réglages (le coffre par défaut).

Pour une **clé SSH** : réglez **Méthode** sur **Chemin de la clé privée** et saisissez `vault:` suivi de la référence comme chemin de clé, par exemple :

```text
vault:deploy-key
```

Si la clé a une phrase secrète rangée dans le coffre, indiquez sa référence dans **Référence d’identifiant de la phrase secrète**.

## Sauvegarder le coffre

- **Exporter un paquet** (**Réglages → Exporter un paquet…**) enregistre vos sessions, réglages et secrets dans un fichier chiffré. Voir [Exporter et importer un paquet](06-export-import-paquet.md). Quand vous importez un paquet qui contient des secrets du coffre sur un ordinateur sans coffre, la fenêtre d’import peut créer le coffre pour vous, ou tout importer sauf les secrets (vous les définissez ensuite dans **Coffre d’identifiants**).
- Ou copiez `vault.bin` (le chemin est affiché dans les Réglages, sous **Coffre portable chiffré**). Il reste protégé par la même phrase secrète.

## Bonnes pratiques

- Protégez le [coffre](04-coffre.md) par une phrase secrète longue et unique, et verrouillez-le quand vous vous absentez.
- Gardez vos [paquets](06-export-import-paquet.md) et leurs mots de passe en lieu sûr, séparément l’un de l’autre.
- Ne mettez jamais de mot de passe, de jeton ou de clé privée dans les notes d’une session, ses variables d’environnement, sa commande de démarrage ou le texte d’une macro : ce ne sont pas des stockages de secrets.
- Conservez une copie de votre paquet en lieu sûr, et rappelez-vous que son mot de passe ne peut pas être récupéré.
