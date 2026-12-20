[English](../en/07-reglages.md) · [Français](07-reglages.md)

# 7. Réglages

Ouvrez les **Réglages** avec l’icône d’engrenage de la barre supérieure. Modifiez ce dont vous avez besoin, puis cliquez sur **Enregistrer les réglages**. **Rétablir les valeurs par défaut** restaure les valeurs d’origine ; **Importer les réglages** et **Exporter les réglages** échangent un fichier de réglages qui ne contient aucun secret.

![Les réglages de langue et de thème.](../images/settings-language-theme.fr.png)

## Langue

**Réglages → Général et apparence → Langue** : **Système (par défaut)**, **English** ou **Français**. **Système** suit la langue de votre système d’exploitation (l’anglais si elle n’est pas prise en charge).

## Thème

**Réglages → Général et apparence → Thème** : **Sombre**, **Clair** ou **Système** (suit le système). Le bouton soleil ou lune de la barre supérieure bascule rapidement entre clair et sombre.

## Terminal

Également sous **Général et apparence** : **Taille de police** (8 à 32), **Police du terminal**, **Palette du terminal**, **Lignes d’historique de défilement** (100 à 100 000), **Clignotement du curseur**, **Copier à la sélection**, **Coller par clic droit** et **Confirmer le collage multiligne** (activé par défaut : coller plusieurs lignes demande une confirmation).

## Mises à jour

McFlyConnect ne télécharge ni n’installe jamais de mise à jour : il peut seulement vous signaler qu’une version plus récente existe, avec un lien vers sa page de release (ouverte dans votre navigateur après confirmation).

- **Rechercher les mises à jour au démarrage** (activé par défaut) : au démarrage, et au plus une fois toutes les 24 heures, une requête HTTPS est envoyée à `api.github.com` pour lire la dernière release publiée. Les préversions (bêta) ne sont pas proposées, sauf si vous cochez **Inclure les préversions (bêta)** (désactivé par défaut) : la requête lit alors la liste des 30 dernières releases au lieu de la seule dernière, toujours une seule requête HTTPS, et la version publiée la plus haute est proposée, signalée **(préversion)** dans la bannière. Changer cette case déclenche la vérification suivante immédiatement. La seule information transmise est le numéro de version de l’application, dans l’en-tête `User-Agent` (`McFlyConnect/<version>`) ; aucun autre identifiant, aucun cookie, aucun compte. Un échec (hors ligne, limite de débit) est silencieux.
- Quand une version plus récente existe, une bannière discrète indique **Mise à jour disponible : vX.Y.Z** avec **Voir la release** et **Ignorer cette version** (une version encore plus récente réaffiche la bannière).
- **Vérifier les mises à jour** interroge tout de suite, même si la vérification au démarrage est désactivée, et affiche le résultat : dernière version, mise à jour disponible ou erreur lisible. Option désactivée et sans clic, rien n’est jamais envoyé.

## Résilience SSH

**Activer la reconnexion bornée**, **Tentatives de reconnexion** (0 à 10) et **Délai de connexion (ms)** (100 à 60 000).

## Raccourcis clavier

**Réglages → Raccourcis clavier** permet de modifier les raccourcis ci-dessous. Écrivez-les sous la forme `Mod+Shift+P` : `Mod` signifie Ctrl sous Windows et Linux et Cmd sous macOS. Deux actions ne peuvent pas partager le même raccourci. Dans un terminal sous Windows et Linux, un raccourci `Ctrl+lettre` répond à `Ctrl+Shift+lettre`, afin que le shell garde `Ctrl+lettre`.

| Action | Par défaut |
| --- | --- |
| Nouveau terminal | `Ctrl+N` |
| Connexion rapide | `Ctrl+K` |
| Palette de commandes | `Ctrl+Shift+P` |
| Fermer l’onglet | `Ctrl+W` |
| Onglet suivant | `Ctrl+Tab` |
| Onglet précédent | `Ctrl+Shift+Tab` |
| Diviser vers la droite | `Ctrl+Shift+Flèche droite` |
| Diviser vers le bas | `Ctrl+Shift+Flèche bas` |
| Mettre le volet au premier plan | `Ctrl+1` |
| Rechercher dans le terminal | `Ctrl+F` |
| Afficher ou masquer la barre latérale | `Ctrl+Shift+B` |
| Ouvrir les macros | `Ctrl+Shift+M` |
| Désactiver la diffusion | `Échap` |

Ces raccourcis sont fixes (Windows et Linux) :

| Action | Raccourci |
| --- | --- |
| Aller à l’onglet 1 à 9 | `Alt+1` à `Alt+9` |
| Déplacer l’onglet à gauche / à droite | `Ctrl+Shift+PageUp` / `PageDown` |
| Renommer l’onglet | `Ctrl+Shift+R` |
| Rouvrir l’onglet fermé | `Ctrl+Shift+T` |
| Passer d’un volet à l’autre | `Alt+flèche` |
| Redimensionner le volet | `Alt+Shift+flèche` |
| Échanger avec le volet suivant | `Ctrl+Shift+X` |
| Diffuser la saisie | `Ctrl+Shift+D` |
| Mode focus | `Ctrl+Shift+Entrée` |
| Copier / coller dans un terminal | `Ctrl+Shift+C` / `Ctrl+Shift+V` |

Sous macOS, `Ctrl` devient `Cmd` pour la plupart d’entre eux (voir la [liste complète](../../keyboard-shortcuts.md), en anglais).

**Diffuser la saisie** envoie ce que vous tapez à plusieurs terminaux à la fois. Choisissez les terminaux, puis activez-la ; `Échap` l’arrête à tout moment.

## Autres réglages

- **Diagnostics réseau** : délai par défaut et simultanéité d’analyse.
- **Diagnostics d’assistance** : **Exporter un diagnostic épuré** produit un rapport sans sessions, hôtes, commandes, journaux, chemins ni identifiants, à joindre à une demande d’assistance.
- **Coffre chiffré** : **Où stocker les nouveaux secrets** (le coffre, recommandé, ou le trousseau du système, avancé et non recommandé) et **Verrouiller le coffre après inactivité** (5, 15 par défaut, 30, 60 minutes ou jamais). Un cadenas en haut indique si le coffre est verrouillé. Voir [le coffre](04-coffre.md) et [les paquets](06-export-import-paquet.md).
