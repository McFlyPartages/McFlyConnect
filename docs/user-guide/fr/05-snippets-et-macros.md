[English](../en/05-snippets-et-macros.md) · [Français](05-snippets-et-macros.md)

# 5. Extraits et macros

Les deux vous évitent de retaper les mêmes commandes, mais ils fonctionnent différemment. Dans l’interface française, les « snippets » s’appellent **Extraits**.

| | Extrait | Macro |
| --- | --- | --- |
| Ce que c’est | Une commande que vous réutilisez, avec des variables facultatives. | Une suite d’actions (taper, appuyer sur une touche, attendre…) rejouée dans un terminal. |
| Comment l’utiliser | Vous renseignez les variables, **copiez** le résultat et le **collez** vous-même. | Vous sélectionnez les terminaux et cliquez sur **Exécuter sur la sélection**. |
| S’exécute-t-il tout seul ? | **Jamais.** Rien n’est envoyé à un terminal. | Oui, mais seulement après votre confirmation, étape par étape si vous le choisissez. |
| Utile pour | Les commandes longues ou difficiles à retenir. | Une routine de plusieurs étapes que vous faites souvent. |

## Extraits

Ouvrez-les avec **Outils → Extraits**. Un extrait a un **Titre**, une **Description**, la **Commande**, des **Étiquettes** et des **Variables**. Une variable s’écrit `${nom}` dans la commande : un nom composé de lettres, chiffres et tirets bas, commençant par une lettre. McFlyConnect détecte lui-même les variables et les liste.

### Exemple : « Journaux d’un service »

Objectif : afficher les 100 dernières lignes du journal de n’importe quel service systemd, en ne saisissant que le nom du service.

1. Ouvrez **Outils → Extraits** et cliquez sur **Nouveau**.
2. **Titre** : `Journaux d’un service`
3. **Description** : `100 dernières lignes du journal d’un service systemd`
4. **Commande** :

   ```text
   journalctl -u ${service} -n 100 --no-pager
   ```

5. **Étiquettes** : `systemd, journaux` (séparées par des virgules).
6. **Variables** : laissez vide. La variable `service` est détectée dans la commande et apparaît dans la zone **Aperçu**.
7. Cliquez sur **Enregistrer l’extrait**.

Pour l’utiliser :

1. Ouvrez l’extrait. Dans la zone **Aperçu**, saisissez `ssh` dans le champ **Valeur de service**. L’aperçu affiche alors `journalctl -u ssh -n 100 --no-pager`.
2. Cliquez sur **Copier le rendu**.
3. Cliquez dans votre terminal et collez (`Ctrl+Shift+V` sous Windows et Linux, `Cmd+V` sous macOS). La ligne apparaît après l’invite, prête à être relue puis validée avec Entrée :

   ```text
   mcflyconnect@mcflyconnect-build:~$ journalctl -u ssh -n 100 --no-pager
   ```

Si vous laissez une variable vide, `${service}` reste tel quel dans le texte copié. Ne mettez ni mot de passe ni jeton dans un extrait.

![La fenêtre Extraits avec l’extrait « Journaux d’un service ».](../images/snippets.fr.png)

## Macros

Ouvrez-les avec **Outils → Macros** (par défaut `Ctrl+Shift+M`). Une macro a un **Titre**, une **Description**, des **Étiquettes**, une **Politique d’approbation** et jusqu’à 64 **actions**.

### Les actions

Ajoutez-les avec les boutons sous la liste. Chaque étape s’exécute dans l’ordre.

| Bouton | Action | Ce qui se passe |
| --- | --- | --- |
| **Texte** | **Envoyer du texte** | Le texte est tapé dans le terminal exactement tel que saisi, **sans** appuyer sur Entrée. |
| **Commande** | **Exécuter une commande** | Le texte est tapé puis Entrée est pressée : la commande s’exécute. |
| **Touche** | **Envoyer une touche** | Une seule touche : Entrée, Échap, Tabulation, Retour arrière, Ctrl+C, Ctrl+D ou une flèche. |
| **Attendre** | **Attendre** | Fait une pause de quelques millisecondes (de 1 à 300 000 ; 1 000 = une seconde). |
| **Ouvrir** | **Ouvrir une session enregistrée** | Ouvre une session enregistrée. |
| **Basculer** | **Changer d’espace de travail** | Met un autre onglet de terminal au premier plan. |

Une macro **ne sait pas quand une commande est terminée** : **Attendre** est un délai fixe, choisissez-le donc avec de la marge.

### Politique d’approbation

| Politique | Ce qu’elle fait |
| --- | --- |
| **Confirmer avant l’exécution** | Une confirmation avant toute la séquence. Le message liste les terminaux cibles. |
| **Confirmer chaque action** | Une confirmation avant **chaque** action. Refuser arrête la macro : les actions suivantes ne s’exécutent pas. |

Les commandes tapées dans un terminal s’exécutent avec vos droits sur la machine distante. C’est pourquoi une macro qui contient **Exécuter une commande**, **Ouvrir une session enregistrée** ou **Changer d’espace de travail** affiche un avertissement renforcé (« comprend des actions de commande ou de contrôle de session ») avant de démarrer, et pourquoi rien ne démarre jamais sans confirmation. Choisissez **Confirmer chaque action** pour tout ce qui est destructeur ou que vous lancez pour la première fois. Une macro en cours affiche un bandeau avec **Annuler la macro** ; les actions précédentes ont pu déjà s’exécuter.

### Choisir les cibles

Sous **Cibles explicites**, cochez les terminaux connectés sur lesquels la macro agira (terminaux locaux et SSH ; les onglets RDP et VNC ne sont pas éligibles). Ouvrez la connexion **avant** de lancer la macro : **Ouvrir une session enregistrée** ouvre une session mais ne modifie pas les cibles sélectionnées auparavant.

### Exemple : « Mise à jour Debian »

Objectif : actualiser la liste des paquets, attendre, puis mettre à jour les paquets d’un serveur Debian, avec une vérification à chaque étape.

Avant de commencer : connectez-vous au serveur (par exemple la session enregistrée `web-01` sur `192.0.2.10`). La macro s’exécute dans ce terminal, dont l’invite ressemble à ceci :

```text
mcflyconnect@mcflyconnect-build:~$
```

**Important :** cette macro suppose que `sudo` ne demande **pas** de mot de passe (sudo sans mot de passe pour ce compte, ou session root). Si `sudo` demandait un mot de passe, le texte suivant envoyé par la macro serait tapé dans l’invite du mot de passe. Ne mettez jamais de mot de passe dans une macro.

1. Ouvrez **Outils → Macros** et cliquez sur **Nouveau**.
2. **Titre** : `Mise à jour Debian`
3. **Description** : `apt update, attente, puis apt upgrade`
4. **Étiquettes** : `ops, maintenance`
5. **Politique d’approbation** : **Confirmer chaque action**.
6. Cliquez sur **Commande** et saisissez `sudo apt update`.
7. Cliquez sur **Attendre** et saisissez `30000` (30 secondes).
8. Cliquez sur **Commande** et saisissez `sudo apt upgrade`.
9. Sous **Cibles explicites**, cochez le terminal du serveur.
10. Cliquez sur **Enregistrer la macro**, puis sur **Exécuter sur la sélection**.

McFlyConnect vous demande d’abord de confirmer l’exécution sur le terminal sélectionné. Puis, avant chacune des trois actions, il demande « Approuver l’action de macro 1/3 … » : répondez oui pour continuer, ou annulez pour arrêter. Quand `apt upgrade` a démarré, il attend votre réponse à sa propre question (« Do you want to continue? [Y/n] ») dans le terminal : la macro est terminée, le terminal est à vous. Si vous préférez une mise à jour sans intervention, utilisez `sudo apt upgrade -y`, uniquement sur un serveur de confiance.

![La fenêtre Macros avec la macro « Mise à jour Debian ».](../images/macros.fr.png)

### Enregistrer une macro

Au lieu de saisir les actions, vous pouvez les enregistrer : dans le terminal, ouvrez le menu **…** et choisissez **Enregistrer une macro**, tapez ce que vous voulez, puis **Arrêter l’enregistrement de la macro**. Les actions capturées s’ouvrent pour relecture avant l’enregistrement. L’enregistrement s’arrête à 64 actions.
