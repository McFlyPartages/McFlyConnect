# Glossaire de traduction / Translation glossary

Règle / Rule : tout ce qui est visible est traduit, **sauf** les termes techniques qu’un technicien ou un administrateur doit connaître. / Everything visible is translated **except** technical terms every technician or administrator should know.

## Termes gardés tels quels / Kept as is

| Catégorie / Category | Termes / Terms |
| --- | --- |
| Protocoles et standards / Protocols and standards | SSH, SFTP, SCP, RDP, VNC, Telnet, X11, TLS, DNS, SOCKS5, TCP, UDP, ICMP, PTY, UTF-8, Windows-1252, WSL, CRLF / CR / LF |
| Algorithmes et empreintes / Algorithms and hashes | SHA-256, Argon2id, AES-256-GCM |
| Fichiers et commandes / Files and commands | `known_hosts`, `authorized_keys`, `ssh-keygen`, `portable.flag`, `.mcfpkg`, `vault:<référence>` |
| Termes techniques / Technical terms | keepalive, token, Port, macros, shell, helper (assistant natif) |
| Marque et langues / Brand and languages | McFlyConnect, English, Français (les langues gardent leur nom / languages keep their own name) |

## Choix de traduction / Translation choices

| English | Français | Remarque / Note |
| --- | --- | --- |
| Host | Hôte | |
| Username | Nom d’utilisateur | |
| Password | Mot de passe | |
| Folder | Section | une section regroupe des sessions / a section groups sessions |
| Tags | Étiquettes | |
| Notes | Notes | |
| Startup command | Commande de démarrage | |
| Startup directory | Répertoire de démarrage | |
| Authentication | Authentification | |
| Jump host | Hôte de rebond | |
| Known hosts file | Fichier known_hosts | le nom du fichier reste tel quel |
| Pinned SHA-256 fingerprint | Empreinte SHA-256 épinglée | |
| Gateway | Passerelle | RD Gateway / passerelle Bureau à distance |
| Domain | Domaine | |
| Quality | Qualité | |
| Width / Height | Largeur / Hauteur | |
| Method | Méthode | méthode d’authentification |
| Connect SSH | Se connecter en SSH | idem Telnet, RDP, VNC ; Serial : « Se connecter au port série » |
| Remote environment | Environnement distant | |
| Keepalive interval | Intervalle keepalive | |
| Snippets | Extraits | décidé / decided |
| Macros | Macros | |
| Vault | Coffre | coffre d’identifiants, coffre portable chiffré |
| Credential reference | Référence d’identifiant | nom d’une entrée du coffre, jamais le secret |
| Send text | Envoyer du texte | |
| Set… / Replace… | Définir… / Remplacer… | |
| N saved | N enregistré(s) | pluriel géré / plural handled |
| Package | Paquet | export/import `.mcfpkg` |
| Optional | facultatif | |
| Required | obligatoire | |
| Broadcast | Diffusion | saisie envoyée à plusieurs terminaux |
| Tunnel | Tunnel | |
| Transfer | Transfert | |
| Fingerprint | Empreinte | |

## Messages venant du côté natif / Native messages

Les messages d’erreur produits par le code Rust sont traduits côté interface (`apps/desktop/src/native-messages.ts`) quand leur texte est connu ; les autres restent en anglais (voir la PR) jusqu’à l’introduction de codes d’erreur. / Error messages produced by Rust are translated in the interface when their text is known; others stay in English until error codes are introduced.

## Ajouter un texte / Adding a text

1. `t("English text")` dans le code ; 2. `pnpm i18n:extract` ; 3. ajouter l’entrée dans `src/i18n/fr.ts` ; 4. `pnpm test:unit` (parité en/fr).
