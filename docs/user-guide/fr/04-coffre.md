[English](../en/04-coffre.md) · [Français](04-coffre.md)

# 4. Le coffre d’identifiants

Le coffre conserve vos mots de passe et vos clés privées SSH pour que vous n’ayez jamais à les saisir dans une session. Une session ne contient qu’une **référence**, un nom que vous avez choisi comme `web-prod`. À la connexion, l’application lit elle-même le secret dans le coffre.

**Les secrets sont en écriture seule.** Une fois enregistré, un secret n’est plus jamais affiché ni renvoyé à l’interface. Vous pouvez le remplacer ou le supprimer, pas le relire.

![La fenêtre Coffre d’identifiants.](../images/vault-dialog.fr.png)

En haut de la fenêtre, **Références d’identifiants enregistrées** liste toutes les références connues de l’application : celles utilisées par vos sessions enregistrées, même si aucun secret n’est encore enregistré pour elles, et celles rangées dans le coffre. Chaque ligne indique la référence, qui l’utilise (**Utilisé par** suivi des noms de sessions, ou **Utilisé par aucune session enregistrée**) et son état : **Stocké · plateforme** ou **Stocké · portable**, ou **Aucun secret enregistré** en rouge quand une session pointe vers une référence qui n’a pas encore de secret. Le bouton **Set…** (libellé encore en anglais) d’une ligne remplit le formulaire en dessous pour cette référence : il ne reste qu’à saisir le secret. La liste n’affiche jamais un secret.

## Deux emplacements de stockage

| Stockage | Fonctionnement | Convient pour |
| --- | --- | --- |
| **Coffre portable chiffré** | Un seul fichier (`vault.bin`) dans le dossier de données de l’application, protégé par une phrase secrète de votre choix (AES-256-GCM, clé dérivée avec Argon2id). Il faut le déverrouiller avant usage. | Tout garder sous votre contrôle, et déplacer le coffre sur un autre ordinateur en copiant le fichier. |
| **Stockage sécurisé de la plateforme** | Le trousseau du système : Trousseau macOS, Gestionnaire d’identifiants Windows, Secret Service sous Linux. Pas de phrase secrète à saisir ; lié à votre session sur cet ordinateur. | La commodité sur un seul ordinateur. Les trousseaux système limitent la taille d’une entrée, ce qui compte pour les clés SSH. |

Pour les clés SSH, préférez le coffre portable chiffré.

## Créer le coffre portable

1. Ouvrez les **Réglages** et allez à **Coffre portable chiffré**. L’état indique **Non créé**.
2. Saisissez une phrase secrète dans **Phrase secrète de déverrouillage**. Elle doit comporter **au moins 12 caractères**. Choisissez-la longue et unique.
3. Cliquez sur **Créer le coffre chiffré**. Le coffre est créé et déverrouillé.

**Notez votre phrase secrète en lieu sûr : McFlyConnect ne peut pas la récupérer.** Si vous l’oubliez, le contenu du coffre est perdu.

## Déverrouiller et verrouiller

- Un coffre qui existe mais qui est fermé affiche **Verrouillé** dans les Réglages. Saisissez la phrase secrète dans **Phrase secrète de déverrouillage** et cliquez sur **Déverrouiller**. L’état devient **Déverrouillé**.
- Cliquez sur **Verrouiller le coffre** pour le fermer. La clé est retirée de la mémoire. Verrouillez le coffre dès que vous quittez l’ordinateur.
- Tant que le coffre est verrouillé, les sessions qui en dépendent ne peuvent pas lire leur secret, et le stockage portable ne peut pas être choisi dans la fenêtre Coffre d’identifiants (**Coffre portable chiffré (à déverrouiller dans les Réglages)**).

## Ajouter un mot de passe

1. Ouvrez **Outils → Coffre d’identifiants**.
2. Dans **Référence d’identifiant**, saisissez un nom composé de lettres, chiffres, points, tirets et tirets bas, par exemple `admin-ssh-password`.
3. Saisissez le mot de passe dans **Secret**. **Afficher pendant la saisie** permet de le vérifier.
4. Dans **Stockage des secrets**, choisissez **Coffre portable chiffré** (déverrouillé au préalable) ou **Stockage sécurisé de la plateforme**.
5. Cliquez sur **Enregistrer le secret**. Les champs sont vidés.

Pour changer un secret, saisissez la même référence avec un nouveau secret et enregistrez. Pour en supprimer un, saisissez sa référence et cliquez sur **Supprimer la référence**. La liste **Références d’identifiants enregistrées** montre les références, leur état et si une session enregistrée les utilise.

## Ajouter une clé SSH

1. Dans le **Coffre d’identifiants**, saisissez une **Référence d’identifiant**, par exemple `deploy-key`, et choisissez le stockage.
2. Sous **Fichier de clé privée SSH**, saisissez le chemin du fichier de clé (par exemple `~/.ssh/id_ed25519`).
3. Cliquez sur **Importer un fichier de clé dans le coffre**. Le fichier est lu par l’application et rangé sous la référence. Le fichier d’origine n’est pas modifié ; supprimez-le ou protégez-le vous-même si vous le souhaitez.

Si la clé a elle-même une phrase secrète, rangez cette phrase secrète sous une autre référence et indiquez-la dans la session (voir ci-dessous), ou laissez vide : McFlyConnect la demandera à la connexion.

## Utiliser le coffre dans une session

Pour un **mot de passe** : dans l’éditeur de session, réglez **Method** sur **Référence du mot de passe du coffre** et saisissez la référence (par exemple `admin-ssh-password`) dans **Référence d’identifiant**. Dans la connexion rapide, choisissez **Mot de passe enregistré dans le coffre**. Le bouton **Définir ou remplacer ce secret…** de l’éditeur range un nouveau secret pour la référence dans le stockage sécurisé de la plateforme.

Pour une **clé SSH** : réglez **Method** sur **Chemin de la clé privée** et saisissez `vault:` suivi de la référence comme chemin de clé, par exemple :

```text
vault:deploy-key
```

Si la clé a une phrase secrète rangée dans le coffre, indiquez sa référence dans **Référence d’identifiant de la phrase secrète**.

## Sauvegarder le coffre

- **Exporter un paquet** (**Réglages → Exporter un paquet…**) enregistre vos sessions, réglages et secrets dans un fichier chiffré. Voir [Exporter et importer un paquet](06-export-import-paquet.md).
- Ou copiez `vault.bin` (le chemin est affiché dans les Réglages, sous **Coffre portable chiffré**). Il reste protégé par la même phrase secrète.

## Bonnes pratiques

- Protégez le [coffre](04-coffre.md) par une phrase secrète longue et unique, et verrouillez-le quand vous vous absentez.
- Gardez vos [paquets](06-export-import-paquet.md) et leurs mots de passe en lieu sûr, séparément l’un de l’autre.
- Ne mettez jamais de mot de passe, de jeton ou de clé privée dans les notes d’une session, ses variables d’environnement, sa commande de démarrage ou le texte d’une macro : ce ne sont pas des stockages de secrets.
- Conservez une copie de votre paquet en lieu sûr, et rappelez-vous que son mot de passe ne peut pas être récupéré.
