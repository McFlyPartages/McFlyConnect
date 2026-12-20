[English](../en/06-export-import-paquet.md) · [Français](06-export-import-paquet.md)

# 6. Exporter et importer un paquet

Un **paquet** (fichier `.mcfpkg`) contient toute votre configuration dans un seul fichier chiffré. Utilisez-le pour sauvegarder votre travail ou changer d’ordinateur.

## Contenu d’un paquet

- vos **sessions**,
- vos **réglages** (y compris les sections de la barre latérale, le thème et la langue),
- les **secrets** (mots de passe et clés SSH) auxquels vos sessions font référence, issus du coffre portable chiffré et du trousseau du système,
- vos **extraits** et vos **macros**.

Le fichier est chiffré avec un mot de passe que vous choisissez (Argon2id et AES-256-GCM). Le mot de passe n’est enregistré nulle part : **si vous l’oubliez, le paquet ne peut plus être ouvert et le mot de passe ne peut pas être récupéré.**

## Exporter

![La fenêtre Exporter un paquet.](../images/export-package.fr.png)

1. Ouvrez les **Réglages** et allez à **Paquet de sauvegarde**, puis cliquez sur **Exporter un paquet…**.
2. Si vous utilisez le coffre portable et qu’il est verrouillé, la fenêtre demande d’abord la **Phrase secrète du coffre** : saisissez-la et cliquez sur **Déverrouiller le coffre**.
3. Saisissez un **Mot de passe du paquet** (au moins 12 caractères) et confirmez-le dans **Confirmer le mot de passe**.
4. Cliquez sur **Choisir l’emplacement et exporter**, puis choisissez où enregistrer le fichier (le nom proposé est `mcflyconnect.mcfpkg`).
5. McFlyConnect confirme avec le nombre de sessions et de secrets enregistrés.

Rangez le fichier et son mot de passe séparément, en lieu sûr.

## Importer

1. Ouvrez **Réglages → Paquet de sauvegarde** et cliquez sur **Importer un paquet…**, puis choisissez le fichier `.mcfpkg`.
2. Saisissez le **Mot de passe du paquet** et cliquez sur **Ouvrir le paquet**. Rien n’est encore modifié.
3. La fenêtre résume ce que le paquet apporte : combien de nouvelles sessions seront ajoutées, et combien d’éléments **existent déjà** sur cet ordinateur.
4. Pour chaque élément existant, choisissez **Conserver l’existant** ou **Remplacer par l’import**. Les boutons à côté de **Pour tous :** appliquent un choix à tous les éléments d’un coup. Les éléments sont regroupés en **Sessions**, **Réglages**, **Secrets**, **Extraits** et **Macros**. Par défaut, tout est conservé : rien n’est écrasé sans que vous le choisissiez.
5. Cliquez sur **Importer**.

![L’écran des conflits lors d’un import.](../images/import-conflicts.fr.png)

L’import est **atomique : tout ou rien** ; en cas de problème, rien n’est importé. Les éléments nouveaux sont ajoutés ; un élément compte comme un conflit lorsqu’il a le même identifiant, ou (pour les sessions) le même nom dans la même section, qu’un élément existant sans lui être identique.

### Le coffre et l’import

Si le paquet contient des secrets du coffre portable :

- si le coffre est **verrouillé**, l’import vous demande d’abord de **Déverrouiller le coffre** ;
- si le coffre **n’existe pas encore** sur cet ordinateur, la fenêtre propose trois actions :
    - **Créer le coffre et importer** (action principale) : saisissez une phrase secrète (12 caractères au moins) et confirmez-la. Le coffre est créé et déverrouillé, puis le paquet est importé **avec** ses secrets, en une seule opération. Si l’import échoue, rien n’est conservé : le coffre qui vient d’être créé est supprimé et vos données sont exactement comme avant ;
    - **Importer sans les secrets** : les sessions, sections, réglages, extraits et macros sont importés ; les secrets du paquet ne sont **pas** enregistrés. Les sessions importées gardent leurs références de coffre (par exemple `vault:homelab_cle`). À la fin, un message liste les références laissées de côté (des noms, jamais des valeurs) : définissez-les ensuite dans **Coffre d’identifiants**, ou réimportez le même paquet une fois le coffre créé ;
    - **Annuler**.

Un secret du paquet qui porte le même nom qu’un secret différent que vous avez déjà ailleurs (par exemple dans le trousseau du système, d’avant le coffre) est aussi un conflit : rien n’est écrasé ni masqué si vous ne choisissez pas **Remplacer**. L’import ne supprime jamais rien du trousseau du système. Dans tous les cas, le fichier du paquet n’est pas modifié. Si vous importez de nouveau le même paquet, les sessions déjà présentes ne sont pas des conflits lorsqu’elles sont identiques, les secrets manquants sont écrits, et un secret que vous avez défini à la main entre-temps n’est remplacé que si vous choisissez **Remplacer**.

## Sauvegarder et changer d’ordinateur

**Sauvegarde régulière :** exportez un paquet de temps en temps et rangez-le avec vos autres sauvegardes. Testez une restauration une fois, pour savoir qu’elle fonctionne.

**Passer à un nouvel ordinateur :**

1. Sur l’ancien ordinateur, exportez un paquet.
2. Sur le nouvel ordinateur, installez McFlyConnect. Si vous utilisez le coffre portable, vous pouvez le créer directement depuis la fenêtre d’import (**Créer le coffre et importer**).
3. Copiez le fichier `.mcfpkg` et importez-le avec son mot de passe.

L’import fusionne avec les données déjà présentes et demande avant de remplacer quoi que ce soit.
