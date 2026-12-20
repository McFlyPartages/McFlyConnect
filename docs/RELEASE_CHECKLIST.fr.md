# Check-list de validation de version

Lancer d'abord `cargo xtask release-check` (voir [Utilisation](#utilisation)) : il coche ce qui peut être automatisé et écrit
`target/release-check/report.md`. Tout ce qui est marqué **manuel** doit encore être fait par une personne avant une version.

Légende : **auto a-e** = couvert par un module de `release-check` (a socle, b protocoles, c données et sécurité, d paquet,
e interface) ; **manuel** = non automatisé ; **partiel** = la partie automatisée est précisée.

## 1. Installation et lancement
- [ ] Installation propre du RPM sur Fedora/RHEL : **manuel** (le module d inspecte le paquet et démarre le binaire extrait sous xvfb)
- [ ] Contenu du paquet, droits 0755/0644, licence et NOTICE : **auto d**
- [ ] L'application démarre avec des données neuves : **auto d/e** (xvfb)
- [ ] Fichiers de données en mode 600 : **auto c** (coffre ; autres fichiers de données : manuel)
- [ ] La mise à jour conserve les données ; les anciennes données s'ouvrent : **partiel** (c : anciennes phrases de passe courtes du coffre et anciens paquets ; vraie mise à jour : manuel)

## 2. Coffre
- [ ] Création : 12 caractères minimum : **auto c**
- [ ] Verrouillage / déverrouillage dans l'interface : **manuel**
- [ ] Mauvais mot de passe refusé : **auto c**
- [ ] Ajout d'un mot de passe / d'une clé, association `vault:`, suppression : **partiel** (b : une clé du coffre authentifie ; parcours dans l'interface : manuel)
- [ ] Trousseau système réel : **auto c** (gnome-keyring jetable dans une session D-Bus privée, écriture/lecture/suppression, vérifié avec `secret-tool` ; ignoré avec la raison si les outils manquent)
- [ ] Le coffre est le mode par défaut : le premier lancement propose de le créer (12 caractères, confirmation, « Plus tard » laisse l’application utilisable), le démarrage propose de le déverrouiller, le cadenas indique l’état : **partiel** (c : backend par défaut, erreurs coffre absent/verrouillé, création/déverrouillage ; dialogues : manuel)
- [ ] Verrouillage automatique par inactivité (5/15/30/60/jamais) : efface la clé et garde les sessions connectées : **partiel** (c : minuteur à horloge injectée ; vraie attente dans l’application : manuel)
- [ ] Migration trousseau vers coffre (noms seulement, copie vérifiée, suppression sur demande, ancien service) : **auto c** (faux trousseau et trousseau réel jetable)

## 3. Sessions et sections
- [ ] Créer / modifier / supprimer une session, icône : **manuel**
- [ ] Sections : créer, renommer, supprimer, glisser, replier, persistance ; noms invalides : **partiel** (tests unitaires du front en a ; gestes dans l'interface : manuel)

## 4. Protocoles
- [ ] SSH mot de passe, clé, clé du coffre, rebond : **auto b**
- [ ] SSH clé d'hôte inconnue puis modifiée refusée : **auto b**
- [ ] Transfert X11 (canal, vrai affichage Xvfb, refus du serveur, erreurs d'affichage local) : **auto b**
- [ ] SFTP/SCP envoi, téléchargement, renommage, liens symboliques jamais suivis : **auto b**
- [ ] VNC : **auto b** (fixture de protocole et vrai serveur x11vnc sous Xvfb : authentification, image, souris, clavier, avis de redimensionnement)
- [ ] Telnet, série (paire de pseudo-terminaux), terminal local : **auto b**
- [ ] RDP : **partiel** (b : fixture IronRDP en boucle locale) ; **vrai serveur Windows : testé par l’auteur depuis Fedora (connexion et saisie OK ; presse-papiers indisponible ; passerelle RDS non testée)** (RDP reste expérimental)
- [ ] Dialogues natifs de fichier : **manuel**

## 5. Snippets et macros
- [ ] Variables, jamais exécutés sans action, approbation des macros : **partiel** (c : snippets et macros voyagent dans les paquets ; tests du front en a ; comportement dans l'interface : manuel)

## 6. Paquet `.mcfpkg`
- [ ] Export (confirmation d'écrasement : manuel), mot de passe d'au moins 12 caractères : **auto c**
- [ ] Aller-retour des sessions, sections, snippets, macros, secrets : **auto c**
- [ ] Conflits garder / remplacer / tous : **auto c**
- [ ] Import sans coffre : créer le coffre et importer, ou importer sans les secrets (références listées, aucun secret écrit, un import échoué supprime le coffre créé) : **auto c** (logique) ; la fenêtre elle-même : **manuel**
- [ ] Mauvais mot de passe, fichier altéré, coffre verrouillé, paquet plus récent : **auto c**
- [ ] Import vide et anciens paquets : **partiel** (c : les anciens paquets se décodent ; import vide dans l'interface : manuel)

## 7. Interface
- [ ] Thèmes et langues, aucun texte « MOBA » résiduel : **partiel** (e : contrôle des textes sources et captures EN/FR, sombre/clair, deux tailles dans `target/release-check/` ; les regarder : manuel)
- [ ] Textes coupés, textes anglais en mode FR, redimensionnement, onglets multiples : **manuel**
- [ ] Scénario interactif (Réglages, français, thème clair, anglais, aucun texte « MOBA », erreurs console) : **auto e** (tauri-driver + WebKitWebDriver sous Xvfb ; les erreurs console ne sont collectées que depuis le début du scénario)
- [ ] Ressenti de l'interface : **manuel**

## 8. Sécurité
- [ ] `cargo audit` des 4 lockfiles, `cargo deny`, `pnpm audit --prod` : **auto a** (ignoré avec la raison si un outil ou le réseau manque)
- [ ] Aucun secret dans les fichiers de données, paquets ou sorties de débogage (valeurs sentinelles) : **auto c**
- [ ] Notification de mise à jour : seule requête réseau = un `GET` HTTPS vers `api.github.com` (numéro de version dans le User-Agent), au plus une fois par jour, aucune si le réglage est désactivé ; aucun téléchargement ni installation ; réponses invalides ou trop grandes, délais dépassés et redirections hors domaine refusés : **auto c** (faux serveur local ; comportement réel face à une release publiée : **manuel**)
- [ ] Fichiers en 600 : **auto c** (coffre, paquet) ; CSP de release : **manuel** (relire `tauri.release.conf.json`)

## 9. Distribution
- [ ] `SECURITY.md` et README à jour, version cohérente partout : **manuel**
- [ ] NOTICE et licence livrées : **auto d** (RPM)
- [ ] SHA-256 de chaque artefact publié : **manuel**
- [ ] Builds finaux exe/MSI, deb, rpm : **manuel** (seul le RPM est inspecté, module d)
- [ ] macOS et Windows : **manuel** (non testés par le projet)

## Utilisation
```sh
cargo xtask release-check                 # tout
cargo xtask release-check --modules a,c   # certains modules seulement
cargo xtask release-check --rpm chemin/McFlyConnect.rpm --app target/release/mcflyconnect
```
- Construire d'abord : `tools/build-rpm.sh` (RPM) et `cd apps/desktop && pnpm tauri build --no-bundle` (binaire pour les captures).
- Sortie console et `target/release-check/report.md` (réussi / échec / ignoré avec la raison de chaque « ignoré ») ; journaux par étape dans `target/release-check/logs/` ; captures dans `target/release-check/*.png`.
- Le code de sortie est non nul si un contrôle échoue. Les deux échecs déjà présents sur `main` (`terminal::tests::a_non_reading_pty_does_not_block_async_input_or_close`, `ssh::backpressure_tests::finite_session_operations_settle_before_transport_cleanup`) sont tolérés et listés dans le rapport.
- Les contrôles de protocoles et de données réutilisent les tests du workspace : un contrôle échoue si un test requis a disparu (renommé) ou échoue. Les tests qui s'ignorent d'eux-mêmes quand un outil manque (Xvfb, xauth) sont signalés « ignoré » ici quand l'outil est absent.
- Outils optionnels qui débloquent d'autres contrôles (sinon « ignoré » avec la liste de ce qui manque) : `Xvfb`, `x11vnc`, `xev`, `xdotool` (vrai VNC) ; `gnome-keyring-daemon`, `secret-tool`, `dbus-run-session` (vrai trousseau) ; `tauri-driver`, `WebKitWebDriver`, `xvfb-run`, `python3` (WebDriver) ; `cargo-audit`, `cargo-deny`.
- Seul le RDP contre un vrai Windows reste hors automatisation (testé à la main par l’auteur).
