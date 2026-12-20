[English](../en/08-securite-et-depannage.md) · [Français](08-securite-et-depannage.md)

# 8. Sécurité et dépannage

## Clés d’hôte

Un serveur prouve son identité par sa **clé d’hôte**. McFlyConnect n’en accepte jamais une silencieusement.

### Un serveur inconnu

La première fois que vous vous connectez à un serveur, une fenêtre **Faire confiance à ce serveur ?** affiche son empreinte : « Vous ne vous êtes jamais connecté ici… ». Si vous le pouvez, comparez-la à l’empreinte donnée par l’administrateur du serveur, puis cliquez sur **Approuver et se connecter**. McFlyConnect la mémorise pour cette session.

### Une clé modifiée

Si un serveur présente plus tard une clé différente, la connexion est **refusée** avec le message « Clé d’hôte SSH refusée. Empreinte observée : … Vérifiez la clé du serveur avant de réessayer. ». Cela peut être anodin (un serveur réinstallé) ou le signe que quelqu’un intercepte la connexion. N’insistez pas : demandez à l’administrateur du serveur si la clé a été changée volontairement, et vérifiez avec lui la nouvelle empreinte.

**Comment faire confiance à une clé réellement changée.** McFlyConnect n’a pas de bouton pour cela dans l’interface. L’empreinte que vous avez acceptée est conservée dans la session enregistrée (et, si vous avez rempli **Fichier known_hosts** dans la connexion rapide, dans ce fichier), et l’éditeur de session ne permet pas de la modifier. Une fois la nouvelle empreinte vérifiée auprès de l’administrateur, supprimez la session et reconnectez-vous depuis la connexion rapide (on vous demandera d’approuver la nouvelle empreinte) ou, si la session utilise un fichier known_hosts, retirez l’ancienne entrée de ce fichier (par exemple avec `ssh-keygen -R <hôte> -f <fichier>`). Cette procédure n’a pas été testée.

## Bonnes pratiques

- Protégez le [coffre](04-coffre.md) par une phrase secrète longue et unique, et verrouillez-le quand vous vous absentez.
- Gardez vos [paquets](06-export-import-paquet.md) et leurs mots de passe en lieu sûr, séparément l’un de l’autre.
- Ne mettez ni mot de passe, ni jeton, ni clé privée dans les notes, les variables d’environnement, les commandes de démarrage, les extraits ou les macros.
- Telnet et série ne sont pas chiffrés, et VNC en clair sur TCP non plus : utilisez un réseau de confiance ou un tunnel SSH.
- Coller plusieurs lignes demande une confirmation par défaut : relisez-les avant d’accepter.
- McFlyConnect **ne télécharge ni n’installe jamais de mise à jour** ; il peut seulement vous signaler qu’une nouvelle version existe. La vérification a lieu au démarrage par défaut ; vous pouvez la désactiver, et les versions bêta ne sont proposées que si vous cochez **Inclure les préversions (bêta)** (voir les [Réglages](07-reglages.md#mises-à-jour)). Installez les nouvelles versions vous-même depuis la [page des versions](https://github.com/McFlyPartages/McFlyConnect/releases).
- RDP et VNC s’exécutent dans des processus d’assistance séparés. RDP est expérimental (voir plus bas).

Plus de détails dans le [modèle de menaces](../../security/threat-model.md) (en anglais).

## Signaler une faille

N’ouvrez pas de ticket public. Suivez les instructions de [SECURITY.md](../../../SECURITY.md).

## Problèmes courants

**La connexion échoue ou expire.** Vérifiez l’adresse et le port, que le serveur est joignable depuis votre réseau (pare-feu, VPN) et la valeur **Délai de connexion (ms)** dans les [Réglages](07-reglages.md#résilience-ssh). Un hôte de rebond doit lui aussi être joignable.

**« Le serveur a refusé l’authentification SSH. »** Vérifiez l’utilisateur et la méthode choisie : nom de référence correctement saisi, fichier de clé présent, bonne clé chargée dans votre agent SSH.

**Une session ne peut pas lire son mot de passe ou sa clé.** Le coffre est verrouillé (il se verrouille tout seul après un temps d’inactivité). Cliquez sur le cadenas en haut, saisissez la phrase secrète et cliquez sur **Déverrouiller**. Voir [Le coffre](04-coffre.md#déverrouiller-et-verrouiller).

**J’ai oublié la phrase secrète du coffre.** Elle ne peut pas être récupérée. Créez un nouveau coffre et ajoutez de nouveau vos secrets, ou restaurez un [paquet](06-export-import-paquet.md) si vous en avez fait un.

**J’ai oublié le mot de passe d’un paquet.** Il ne peut pas non plus être récupéré : le fichier ne peut pas être ouvert. Utilisez une autre sauvegarde si vous en avez une.

**Mot de passe ou phrase secrète trop court.** La phrase secrète du coffre et le mot de passe d’un paquet doivent comporter au moins 12 caractères à leur création.

**Import : « Rien n’a été importé. »** L’import est atomique : tout ou rien. Lisez le message affiché avec (mauvais mot de passe, coffre verrouillé ou absent, fichier non pris en charge) et réessayez.

**Le panneau Fichiers est vide ou un envoi échoue.** L’onglet Fichiers agit sur la session SSH actuellement sélectionnée. Vérifiez les permissions du dossier distant ; l’onglet **Transferts** affiche l’erreur et permet de réessayer.

**RDP ne se connecte pas.** RDP est expérimental : l’auteur l’a testé depuis Fedora vers Windows (connexion et saisie OK), mais le presse-papiers est indisponible et la passerelle RDS n’est pas testée.
- Le helper RDP est inclus dans les paquets publiés ; dans un paquet que vous avez construit vous-même, il n’y est que si vous avez défini `MCFLYCONNECT_BUNDLE_EXPERIMENTAL_RDP=1` (voir le [README](../../../README.fr.md#installation)).
- Si McFlyConnect refuse le certificat, lisez l’empreinte dans le message d’erreur et collez-la dans **Certificat du serveur SHA-256**.
- Les champs de passerelle Bureau à distance ne concernent qu’une passerelle : laissez-les vides pour une connexion directe (voir [Protocoles](03-protocoles.md#rdp-expérimental)).

**Les programmes X11 ne s’ouvrent pas.** Démarrez d’abord votre serveur X local et vérifiez **Affichage X11 local (cible)** (voir [Protocoles](03-protocoles.md#redirection-x11)).

