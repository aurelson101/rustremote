# MEMORY.md — Mémoire de projet partagée Claude Code / Codex

> **Source de vérité commune**, suivie dans Git et mise à jour après chaque tâche ou relais. Ce document est distinct de la mémoire automatique propre à chaque agent.
> **Interdit :** secrets, jetons, clés privées, identifiants d'accès, commandes contenant des mots de passe, IP sensibles, journaux bruts confidentiels.

## 1. État de référence

- **Mise à jour :** 2026-11-15 — 0.9.2 publiée/vérifiée ; preuve native Windows GTK4/ConPTY PASS, WIN-01 partiel, MSI/WinGet prioritaires.
- **Dernier agent :** Codex ; SSH Windows/Apple simulé relié à ConPTY/coffre, qualifié Server2022 x64 et Windows11 ARM64 avec émulation x64 ; alerte portal ancienne traitée.
- **Phase :** P1 — terminal/SFTP natifs, MVP encore incomplet.
- **État confirmé :** terminal SSH/série intégré VTE, SFTP natif ssh2/libssh2 ; RDP/VNC externes ; profils/import/export, dossiers et paramètres persistants.
- **Code existant :** package Rust/GTK4, ui/dialogs/profiles/store/simulation/icons ; scripts AppImage, GTK et laboratoires réseau/PTY.
- **Plateforme cible initiale :** Ubuntu Linux / GNOME. Debian ensuite.
- **Dernière vérification source :** 61 tests workspace PASS (2 ignorés explicitement), fmt/check/clippy PASS ; 12 tests prototype PASS. GUI profils/coffre Windows PASS, CI43731588185 sur source26702dc. AppImage0.9.2 conservée sans reconstruction dans cette étape. Voir les détails de reprise en fin de document.

## 2. Objectif immuable

Créer **RustRemote**, application de bureau Linux centrée sur des sessions SSH/terminal/SFTP, puis RDP, VNC, tunnels, coffre OS, macros, SSH bastion, X11 forwarding. Architecture modulaire en Rust, interface moderne anglaise par défaut et française configurable, inspirée de la maquette. Projet original et non fork de MobaXterm.

## 3. Décisions connues

| ID | Décision | Statut | Raison |
|---|---|---|---|
| D-001 | Nouveau projet Rust indépendant, pas un fork MobaXterm. | Validé | Licence propriétaire du programme d'origine. |
| D-002 | Ubuntu/GNOME prioritaire, Debian ensuite. | Choix de cadrage à confirmer | Environnement Linux visé. |
| D-003 | GTK4 direct pour le premier PoC ; Relm4 reste optionnel. | Validé par prototype | gtk4 0.10.3 (MIT), GTK système 4.22.4 ; limiter les dépendances. |
| D-004 | OpenSSH/VTE pour terminal, ssh2/libssh2 pour SFTP séparé. | Implémenté 0.4 | PTY natif et navigateur testés ; Russh reste option future. |
| D-005 | IronRDP pour future intégration RDP. | Candidat | Bibliothèques Rust modulaires RDP. |
| D-006 | Secrets dans trousseau OS ; pas de fichier credentials suivi. | Exigence | Éviter fuites et duplication de secrets. |
| D-007 | VKC Raritan traité comme intégration spécifique, pas assimilé à VNC. | À investiguer | Produits et protocoles variables. |
| D-008 | Un seul agent travaille en écriture à la fois. | Validé | Éviter les conflits et pertes de contexte. |

## 4. Travaux réalisés (faits vérifiés uniquement)

Le 2026-11-28, RustRemote 0.9.2 a été compilé pour Apple Silicon et installé
dans `~/Applications/RustRemote.app`. Ouverture par `open` et fenêtre 1400×820
confirmées sous macOS 27.2.1. Le paquet signé ad hoc utilise GTK4/VTE de Homebrew.
Contrôles réussis : `cargo fmt --all -- --check`, `cargo check --workspace --locked`,
`cargo clippy --workspace --all-targets --locked -- -D warnings`,
`cargo test --workspace --locked` (55 réussis, 2 ignorés par défaut),
`cargo build --release --locked --bins` et `codesign --verify --strict --deep`.
La fixture `scripts/test-ssh-sftp-local.py --gui <binaire> --rust-editor-only`
a aussi validé l’édition SFTP en boucle locale et le nettoyage après échec.
Debug macOS : deux SIGSEGV VTE 0.84.1 reproduits en laboratoire, dans `fdwalk`
au lancement et dans `set_pty(NULL)` à la déconnexion. Pile principale de 32 Mio
et déconnexion via `TIOCSIG` sur le PTY. Paquet local reconstruit, signé et ouvert.
Harnais GTK temporaire sur le code de production : SSH loopback par clé et askpass,
réponse UTF-8, déconnexion, profil « Serveur IA » hors réseau et douze ouvertures/
fermetures RDP simulées avec contrôle de l’activation du presse-papiers. Un
avertissement GDK de rendu lors des cycles rapides.
`libz-sys` mis à jour de 1.1.32 à 1.1.33. `cargo audit` termine avec cinq alertes
de maintenance et aucune vulnérabilité signalée. L’import SSH retire les chemins
locaux de clé, known_hosts et configuration OpenSSH des nouveaux profils. La langue
est lue depuis le même répertoire de configuration que les autres préférences.
Format, check, Clippy, 55 tests et rejeu GTK SSH/SFTP loopback/RDP simulé réussis.
Paquet macOS reconstruit, signature vérifiée et fenêtre ouverte après mise à jour.

Qualification macOS locale du 2026-11-28. Rejeu natif automatisé avec
`cargo build --locked --bins --features macos-gui-lab`, puis
`python3 scripts/test-ssh-sftp-local.py --gui target/debug/rustremote --macos-gui-lab`.
Avec `--macos-keychain-lab`, écriture, lecture et suppression d’une entrée isolée
vérifiées via le backend RustRemote. Le RDP macOS utilise FreeRDP SDL de Homebrew.
Lanceur testé avec FreeRDP 3.33.1 et IronRDP (révision
`814816c0dd61f7dd3a1833240368ffcd057b1acb`) sur 127.0.0.1. Fenêtre RDP ouverte
avec NLA et empreinte SHA-256, puis arrêt et récupération du client après
déconnexion. Empreinte incorrecte, certificat auto-signé non approuvé et mot de
passe incorrect refusés. Windows réel et redirections RDP restent à qualifier.

Logo RustRemote ajouté le 2026-11-28. Source ImageGen intégrée dans
`assets/icons/rustremote.png` (terminal vert menthe, fond bleu nuit, liseré cuivre).
La barre de titre GTK et l’icône macOS utilisent la même image.
`python3 scripts/build-macos-app.py` produit le paquet local signé ad hoc avec
`RustRemote.icns`. Installation et relance vérifiées, ainsi que la résolution de
l’icône par macOS. Format, check, Clippy et 55 tests réussis.

Référence de publication macOS Apple Silicon : `macos-v0.9.2-preview`.
Le README indique les dépendances Homebrew, la signature ad hoc et le périmètre
validé. Le ZIP contient le paquet, la licence et les notices, avec SHA-256 séparé.

Session Claude Code du 2026-11-28 (vérification multiplateforme). Sur macOS :
fmt, Clippy `-D warnings` et `cargo test --locked` réussis (54+1 tests, 2 ignorés).
Constat : le crate principal n’a aucun `cfg(windows)` et dépend de VTE sans
condition, donc il ne compile pas sous Windows ; seule `experiments/windows-probe`
le fait. Aucune CI Linux/macOS n’existait : les blocs `cfg(target_os = "linux")`
n’étaient jamais lintés depuis macOS. Ajout de `.github/workflows/ci.yml`
(push/PR) : Linux Ubuntu 24.04 avec fmt/Clippy/tests et test GTK de focus sous
Xvfb avec `G_DEBUG=fatal-warnings`, macOS 15 avec Homebrew, puis tests et
auto-test ConPTY de la sonde Windows. Actions épinglées par les mêmes SHA que
`windows-probe.yml`. YAML validé localement et filtre du test GTK vérifié.
**Workflow pas encore exécuté sur GitHub** (push non autorisé à ce stade) ;
aucun résultat Linux/Windows nouveau. Pas de cible croisée locale (Rust Homebrew
sans rustup).
Résultat CI GitHub : run 46124625437, macOS, Windows et Linux réussis, sauf le
test GTK de focus, interrompu par SIGTRAP (`G_DEBUG=fatal-warnings`) faute de bus
a11y sur le runner. Correctif CI `GTK_A11Y=none` + `GSK_RENDERER=cairo` : run
46125037027 entièrement vert, test de focus compris (1 réussi).

Ergonomie macOS (même session) : les raccourcis applicatifs passent de
`<Control>` à `<Primary>`. Sous Linux, c’est identique (Ctrl) ; sous macOS, c’est
Cmd, donc Ctrl+B (préfixe tmux), Ctrl+-/0 ne sont plus volés au shell distant.
Cmd+W ferme l’onglet sur macOS. Terminal : contrôleur macOS Cmd+C/V/A vers les
actions vérifiées `terminal.copy/paste/select-all`, avec la touche toujours
consommée pour ne pas fuir Meta+lettre vers le shell. Le labo GUI vérifie la
présence des trois déclencheurs sur le VTE réel. Rejeu
`test-ssh-sftp-local.py --gui target/debug/rustremote --macos-gui-lab`
(paramiko dans un venv temporaire hors dépôt) : success true, services arrêtés.
Fmt, Clippy (avec et sans `macos-gui-lab`) et 55 tests réussis. L’appui physique
sur Cmd+C/V n’a pas été injecté (contrôle structurel seulement).

Paquet macOS autonome (même session). `build-macos-app.py` embarque par défaut
59 dylibs non système dans `Contents/Frameworks`, réécrites en
`@executable_path`, signées ad hoc. Il ajoute les chargeurs gdk-pixbuf, le
modèle `loaders.cache.in`, `gschemas.compiled` et le thème hicolor.
`--homebrew-runtime` garde l’ancien mode. Défauts trouvés et corrigés :
copie nommée d’après le nom réel au lieu de la référence (libxcb absente),
garde contre une même bibliothèque copiée sous deux noms.
`LSMinimumSystemVersion` est calculé (27.2) : les bouteilles Homebrew visent macOS
27, donc le paquet ne cible pas les macOS antérieurs. `src/macos_bundle.rs` ne
s’active que dans un tel paquet et pointe XDG_DATA_DIRS, GSETTINGS_SCHEMA_DIR,
GIO_MODULE_DIR et GTK_PATH vers le paquet. Le cache des chargeurs va dans
`~/Library/Caches/com.rustremote.Preview`.
Preuve : sous `sandbox-exec` refusant toute lecture de `/opt/homebrew`, `--version`
réussit et l’interface démo tourne, avec 0 mapping `/opt/homebrew` (vmmap). Le
binaire cargo témoin échoue (dyld), ce qui valide le test. 88 Mio. Captures OK.
Défaut macOS préexistant : sans thème Adwaita (absent même avec Homebrew),
Port Forward, Tunnels et les icônes `utilities-terminal` s’affichaient en
icône manquante. Ajout de `forward.svg`/`tunnel.svg` et de `icons::themed()`,
qui associe les noms du thème aux SVG embarqués, avec test de présence dans le
gresource. Corrigé aussi : avertissement GTK ≥ 4.20 sur prefer-dark-theme, avec
`gtk-interface-color-scheme` cherché à l’exécution et repli sur GTK 4.8.
Apple/VNC sur client macOS : le chemin générique cherchait xtigervncviewer et
xterm, donc échec systématique. Désormais `ssh -f` avec BatchMode,
StrictHostKeyChecking=yes, ExitOnForwardFailure et `-L 127.0.0.1:port`, puis
`open vnc://compte@127.0.0.1:port` (Partage d’écran). Tunnel SSH vers le même
Mac toujours obligatoire, mot de passe macOS demandé par Partage d’écran.
Labo local sshd 127.0.0.1:22622 (clés jetables, `~/.ssh` intact) et faux RFB,
avec les arguments réels du code : hôte inconnu refusé sans invite (255), port
occupé refusé (255), bannière RFB via tunnel, tunnel vivant au-delà de
`sleep 20` tant que le client reste connecté, puis sortie 0. `ssh -f` ne rend la
main qu’une fois le port lié (5/5), sans sondage ni course. Partage d’écran
contre un vrai Mac distant non testé.
Contrôles : fmt, Clippy, 57+1 tests, rejeu `--macos-gui-lab` success true.
CI d4cab2c : échec Linux (Clippy, `screen_sharing` mort hors macOS), corrigé par
`cfg(any(target_os = "macos", test))`. CI e809ce5 verte (Linux, macOS, sonde
Windows). `cargo audit` : 5 alertes de maintenance, aucune vulnérabilité.
Paquet autonome non publié : aucune nouvelle release, `~/Applications` non remplacé.

Publication 0.9.3 macOS, autorisée par l’utilisateur le 2026-11-28. Version
passée à 0.9.3 (Cargo.toml/lock, paquet rustremote seul). Le script copie
maintenant les fichiers de licence des 46 formules Homebrew embarquées et écrit
`Contents/Resources/licenses/THIRD-PARTY.txt` (formule, version, SPDX, dylibs) ;
glib n’était pas détecté au départ (`LGPL-2.1-or-later.txt`), filtre élargi, plus
aucun manque. Le NOTICE décrit le paquet macOS.
ZIP `RustRemote-0.9.3-preview-macos-arm64.zip` (ditto) : app, LICENSE, NOTICE,
36 Mo. SHA-256 1aeffac09996fa9e13fad5fc828f4ff6a323aa3fa96062815a6ddfdee0d47add.
ZIP extrait : signature valide et démarrage sans `/opt/homebrew`. Tag
`macos-v0.9.3-preview`, pré-version GitHub. Non notarié : Gatekeeper demande
« Ouvrir quand même » (documenté).
Release retéléchargée depuis GitHub : SHA-256 OK. CI 9c9723a verte.
`~/Applications/RustRemote.app` remplacé par la 0.9.3 issue du ZIP publié
(demande utilisateur). Signature vérifiée, LaunchServices réenregistré, fenêtre
ouverte (capture), dialogue de profils non touché. Ancienne 0.9.2 conservée
temporairement dans le scratchpad de session, pas dans le dépôt.

| Date | Agent | Tâches | Fichiers | Vérification |
|---|---|---|---|---|
| 2026-11-07 | Préparation | Création du pack documentaire | README, instructions agents, docs, prompts, assets | Présence des fichiers et archive ZIP validées ; Rust non compilé |

## 5. Tâches à faire (ordre prioritaire)

- [x] **P0-01** Vérifier l'environnement Ubuntu et les prérequis Rust/GTK ; consigner versions/commandes.
- [x] **P0-02** Initialiser Git et le Cargo workspace minimal, avec licence choisie et `README` cohérent.
- [x] **P0-03** Créer une fenêtre GTK4/Relm4 native avec arborescence de sessions, onglets et panneau SFTP fictif ; lancer et vérifier.
- [x] **P0-04** Définir les structs `SessionProfile`, `SessionKind`, `SessionState` et modèles de stockage sans secrets ; tests.
- [x] **P1-01** Authentification SSH agent + contrôle d'empreinte d'hôte + ouverture PTY ; tests.
- [x] **P1-02** Terminal réellement interactif (séquences ANSI, resizing, copier/coller contrôlé) ; tests.
- [ ] **P1-03** SFTP asynchrone, progression/transferts, protections contre l'écrasement et les traversées de chemin.
- [ ] **P1-04** Sessions persistantes + import/export sans secrets + ergonomie et clavier.
- [ ] **P2-01** RDP via PoC IronRDP ; certificats validés.
- [ ] **P2-02** VNC via moteur évalué et documenté.
- [ ] **P2-03** Tunnels, bastion, X11, macros et exécutions multiples avec confirmations appropriées.
- [ ] **P3-01** Intégration VKC/KVM après identification du modèle Raritan et du protocole.
- [ ] **P3-02** Packaging .deb/AppImage, CI, SBOM, audits et tests de publication.

**Détail et critères :** voir `docs/ROADMAP.md` (statut synchronisé à chaque session).

## 6. Dernière session et preuves

### Codex — 2026-11-08, incrément non publié et audit des demandes (état courant)

- Demande finale : vérifier **toutes** les demandes avant nouvelle AppImage. Résultat :
  couverture partielle ; **aucune AppImage nouvelle créée**, version Cargo toujours
  0.4.1. Ne pas reconstruire sur l’ancien nom : incrémenter la version au packaging.
  Rapport : `docs/AUDIT-DEMANDES-2026-11-08.md` ; anciennes images conservées.
- Champs mot de passe dans les profils SSH/RDP, domaine AD/realm commun ; UPN et
  DOMAINE\utilisateur SSH validés. Stockage durable facultatif par `keyring 4.2.0`
  (Secret Service), références UUID seules dans JSON/age ; exports sans références,
  import neutralisé. Cache séparé par cible/utilisateur/domaine, purge au verrouillage.
- Pont `rustremote-askpass` indépendant, socket privé, UID/exécutable/PPid du pair
  vérifiés, secret hors argv/env/logs ; prompts sensibles explicites. SFTP vérifie
  known_hosts avant authentification par mot de passe. Secret de session libéré à la
  déconnexion, mémoire zeroize ; pas de promesse de purge absolue de GTK/OS.
- FreeRDP lancé directement avec mot de passe sur stdin, suivi par pidfd, déconnexion,
  fermeture à la sortie de RustRemote et code d’échec observable. Coffre et paramètres
  sont deux fenêtres différentes. Aucun contournement known_hosts ou TLS ajouté.
- Dossiers : bouton de barre latérale, création depuis l’éditeur, clic droit
  renommage/suppression uniquement à vide. Affichage : panneaux, barres, plein écran,
  zoom/fermeture d’onglet ; limites d’action sur l’onglet courant.
- SFTP : renommage sans écrasement, permissions 000–777, suppression explicite avec
  préanalyse bornée 128 entrées/8 niveaux ; annulation possible, suppression non atomique.
  Lots/multisélection et sélecteurs de fichiers/dossiers locaux ajoutés. Plafonds de
  transfert inchangés : 16 Mio/128 entrées/8 niveaux/30 s, édition UTF-8 1 Mio.
- Fichiers : Cargo.toml/lock ; src/{credentials,askpass_wire,ssh_auth,external}.rs ;
  src/bin/rustremote-askpass.rs ; src/{main,ui,profiles,store,terminal,sftp,sftp_ui,dialogs}.rs ;
  src/dialogs/{credentials,rdp,exchange,diagnostics}.rs ; scripts/build-appimage.sh ;
  scripts/{smoke-profiles,smoke-connected,test-ssh-sftp-local,test-rdp-local}.py ;
  documentation d’audit, architecture, sécurité, mémoire et roadmap.
- Vérifiés : parcours complet profils/chiffrement/import/export/simulations ; sortie
  démo, Linux/Windows/paramètres/outils ; SSH/SFTP par mot de passe temporaire puis
  coffre après redémarrage ; RDP profil+domaine+secret+certificat+pixels, déconnexion
  et arrêt du client à la fermeture de l’application. Les laboratoires détruisent
  leurs seules fixtures temporaires ; aucun trousseau personnel ni serveur réel utilisé.
- Erreurs corrigées : domaine omis de la clé du cache ; Déconnecter RDP inactif ;
  état Affichage calculé avant mappage via visibilité effective (utiliser propriété
  `visible`) ; événements de dossier capturés sur l’Expander. Tests : coordonnées
  AT-SPI SCREEN nulles sous Xvfb, utiliser WINDOW moins origine du frame ; noms de
  labels/contrôles identiques et nœuds obsolètes. Menu VTE capturé sur le parent avant
  les contrôleurs internes ; clic droit réel et téléchargement mixte fichier/dossier
  validés dans le dernier parcours complet.
- Dernier parcours complet : clic droit Copier/Coller, zoom, multi-sélection SFTP,
  clés/agent, sécurité et série PASS ; `docs/validation/2026-11-08.json`. Quatre bascules
  Affichage et gestion des dossiers par souris PASS. Le dernier test Wayland échoue
  au démarrage (« Protection des profils » reste ouvert), plein écran non atteint.
  Ne pas déclarer la prise en charge Wayland complète ni masquer cet échec.
- GitHub : utilisateur demande publication du projet complet dans le dépôt privé
  `aurelson101/rustremote` (initialement vide). Licence explicitement choisie : usage
  professionnel autorisé, revente interdite ; licence personnalisée dans LICENSE,
  tiers séparés dans NOTICE, métadonnées Cargo et packaging ajustés. README réécrit
  avec deux captures réelles de laboratoire dans docs/screenshots. Projet complet publié
  sur `main` : `604a029040ec5fa9d6d6d9aeb0300bd33cd2abe1`, visibilité privée conservée.
- Publication GitHub : 86 fichiers de projet, sans dist/target/.tools ni secret détecté,
  via le connecteur GitHub (CLI non authentifiée). Arbre Git distant identique à
  l’index local ; historique local synchronisé aux objets Git vérifiés par SHA,
  branche main et origin configurés. Aucun force-push ni changement de visibilité.
  Licence personnalisée d’usage professionnel, revente interdite ; README et captures
  réelles publiés. `cargo check --workspace` après métadonnées/licence : PASS.
- Incomplets : CLIPRDR réel texte/fichiers/dossiers RDP (Shadow 3.32 non compatible),
  AD/Windows/périphériques physiques, KDE et tests prolongés, progression/reprise et
  bastions SFTP ; tunnels autonomes/macros/Multi-Exec désactivés. Pas d’équivalence
  MobaXterm/FileZilla revendiquée. Audit des dépendances vulnérabilités non exécuté.

### Codex — 2026-11-08, 0.4.1 (historique)


- Défauts applicatifs : changement de chemin SFTP laissait l’ancienne sélection,
  susceptible d’ouvrir/télécharger sous le mauvais chemin ; lignes/sélection invalidées
  sur changement et rafraîchissement. Coller/Ouvrir SFTP/Déconnecter restaient actifs
  après fin de session : bindings input-enabled/sensitive + vérifications avant/après
  lecture asynchrone. État série n’annonce plus de sécurité SSH, mais une liaison locale
  non chiffrée. Aperçu du texte capturé ajouté à la confirmation de collage multiligne.
- Fichiers : src/sftp_ui.rs, src/terminal.rs, src/ui.rs (version À propos issue de Cargo,
  texte Outils corrigé), Cargo.toml/lock 0.4.1, scripts/build-appimage.sh,
  scripts/smoke-connected.py, README, docs/ROADMAP et VALIDATION-0.4.1.
- Le faux échec série recevait 536 octets : le test recopiait le texte du terminal en
  observant sa réponse et influençait son propre clipboard. La série est maintenant
  validée via termios du PTY privé, commandes reçues/réponses écrites et capture
  inspectée. Résultat : 29 octets, show version/show interfaces, deux réponses affichées.
  AT-SPI VTE reste parfois obsolète après bascule ; recours copie privée dans les seules
  phases SSH sans collage concurrent. Événements GLib traités et aperçu vérifié exactement.
- Construction : HTTP 504 sur runtime GitHub, même après retries. Cache explicite et
  SHA256 officiel 617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46
  ajouté. Cache initial récupéré du runtime de l’AppImage existante, digest MD5 retiré
  de sa copie extraite ; résultat identique au hash officiel vérifié. Original préservé.
- Vérifications finales : fmt/check/Clippy -D warnings et 23 tests PASS ; bash -n et
  py_compile PASS ; build et version/checksum/mode sans FUSE PASS. Parcours GUI complet
  de l’AppImage (sans exclusion série) code 0 : protections chemins SFTP, édition/copies,
  clé/agent, hôte modifié refusé, désactivation des contrôles, PTY/clipboard et série.
  Aucune infrastructure réelle, aucun équipement physique ni bureau personnel utilisé.
- Avertissement GTK focus-out durant automatisation des dialogues : non fatal, reste
  à qualifier ; pas de promesse zéro bug/fuite. RDP/Windows/KDE non rejoués à cette étape.
- Preuves : dist/validation-0.4.1-PtVjDW/summary.json et docs/VALIDATION-0.4.1.md.
- Prochain incrément : P1-03 progression/reprise et bastions SFTP ; avertissement avant
  abandon d’éditions, puis P1-04 ergonomie. RDP/VNC intégrés, coffre OS, macros et
  distribution signée restent ouverts. Ne pas refaire l’ancien contournement série
  par copie répétée du terminal. Aucun commit/push effectué.


### Codex — 2026-11-07, 0.4.0 (historique)

- Ajouts applicatifs : terminal.rs, clipboard.rs, sftp.rs, sftp_ui.rs, preferences.rs,
  dialogs/settings.rs ; adaptations ui/main/dialogs/profiles/store/simulation/diagnostics.
  Dépendances VTE 0.9.0, ssh2 0.9.7, base64 0.21.7 ; notices incluses dans AppImage.
- Terminal intégré OpenSSH et picocom, PTY/resize/ANSI/UTF-8, copier/coller borné,
  HUP par pidfd ; connexion SFTP distincte par navigateur, lié au cycle de vie du terminal.
  SFTP strict known_hosts avant auth, clé ou agent, refus d’hôte modifié ; aucun secret
  utilisateur copié. Clés protégées via agent + fichier public .pub uniquement.
- Navigateur : création de dossiers, éditeur UTF-8 1 Mio avec contrôle de conflit,
  transferts récursifs 16 Mio/128 entrées/8 niveaux/30 s sans écrasement implicite,
  annulation et refus des symlinks. Restent reprise/progression détaillée, aliases/
  ProxyJump/config OpenSSH dans SFTP et transport partagé (P1-03 PARTIAL).
- Accueil normal sans faux onglets ; sortie du mode démo vers magasin personnel avec
  avertissement de non-copie des exemples ; --offline reste contraignant. Paramètres
  non secrets atomiques 0600 : police, historique borné, fond et outils Ping/Traceroute.
- Erreurs corrigées : SIGSEGV natif VTE lors de set_pty(None), retiré au profit du
  cycle child-exited/HUP ; presse-papiers VTE parfois ancien, copie de sélection explicite ;
  barre du terminal trop large, statut placé sur sa ligne. Tests : AT-SPI isolé par runtime
  privé, terminal visible sélectionné, montage FUSE doc de test démonté avant nettoyage.
- Dépendances dev VTE/OpenSSL/libssh2 installées via authentification système locale.
  En-têtes de secours .tools/native-dev seulement si pkg-config système indisponible.
- Attention rétrocompatibilité : anciens profils lisibles en 0.4 ; après réenregistrement,
  nouveaux champs SSH non acceptés par 0.3. Sauvegarde privée avant mise à niveau recommandée.
- Vérification : 23 tests Rust, fmt/check/Clippy sans avertissement ; rapport précis et
  résultats GUI/laboratoires dans docs/VALIDATION-0.4.0.md. Aucune infrastructure réelle.
- Dernières finitions : panneau droit normal relié au SFTP réel ; listing fictif limité
  au laboratoire/hors ligne. Fenêtre de profil (dont RDP) : formulaire défilant, actions
  fixes/repliables, libellés longs repliables ; test réel 600×480/480×520/800×680 réussi.
  terminal.grab_focus à l’ouverture. Ajouts ciblés dialogs.rs/dialogs/rdp.rs/terminal.rs
  et smoke-profiles.py --responsive-only ; erreur Rust E0382 du label déplacé corrigée
  par clone de la référence pour le pied de fenêtre.
- Test AT-SPI : plusieurs lectures vides/anciennes du terminal après changement
  d’onglet ; capture d’échec montre le refus de clé SSH correctement affiché. Le script
  smoke-connected lit maintenant via les boutons de copie réels et le clipboard privé ;
  qualification accessibilité VTE encore nécessaire. Nettoyage privé doc/gvfs renforcé
  contre montage disparu entre vérification et démontage ; GIO_USE_VFS=local.
- Parcours Wayland complet et paramètres/démo : code 0 ; X11 fonctionnel complet,
  mais premier nettoyage du portail FUSE échoué (cause et correction dans rapport).
- Série intégrée après plusieurs onglets SSH : échange de commandes encore en échec
  dans le dernier parcours complet ; scénario isolé et client direct réussis. Cause non
  établie. Le script complet conserve ce contrôle ; mode ciblé explicite
  RUSTREMOTE_SSH_SFTP_ONLY=1 pour vérifier seulement SSH/SFTP.
- Résultat final : parcours SSH/SFTP ciblé de la dernière AppImage code 0, tous
  contrôles clé/agent/hôte/PTY/collage/transferts/édition/refus réussis ; services arrêtés.
  AppImage 39 725 560 octets, SHA256
  61661b6ca3cdcf66f646db7f9dd746a46cd74801ba7431bb4b81b26f4c25be27.
  Synthèse vérifiable : dist/validation-0.4.0-38n_04hi/summary.json ; documentation
  docs/VALIDATION-0.4.0.md. Aucun commit/push ni accès réel effectué.
- Prochaine tâche : isoler ce défaut série multi-onglets puis finaliser P1-03 (progression/reprise + bastions) ; moteurs RDP/VNC
  intégrés et trousseau OS restent à faire. Ne pas déclarer une parité complète MobaXterm.


### Codex — 2026-11-07, nouveau rejeu demandé « tout à 100 % »

- Rejeu local uniquement : Cargo fmt/check/Clippy -D warnings/tests réussis (20 tests),
  GTK X11/Wayland, SSH/SFTP, RDP, VNC par SSH, série PTY, ping/traceroute loopback réussis.
- Revue parallèle en lecture seule des tests ; un seul agent a écrit. Deux faiblesses
  renforcées dans scripts/test-rdp-local.py et smoke-profiles.py : cause exacte des refus
  RDP exigée, actions et menus VNC/série couverts, création sans chiffrement + permissions
  et réouverture sans phrase vérifiées. `--startup-only` permet le rejeu ciblé ;
  `--icon-capture` capture le profil RDP de contrôle sur X11.
- Défaut trouvé sur la capture : icône SSH pour profil RDP/plateforme inconnue. Correction
  minimale dans src/dialogs.rs, icône RDP par défaut ; Linux explicitement choisi conservé.
  AppImage reconstruite et test ciblé final X11 réussi, capture inspectée. Pas de nouvelle
  connexion à une infrastructure réelle ni modification de profils utilisateur.
- Nouveaux logs/captures/synthèse : dist/revalidation-0.3.0-_rzp_wzw/summary.json.
  Zéro traceback/panic/critique GTK dans les journaux finaux ; erreurs négatives et
  messages Shadow PEM/AUDIN identifiés, conservés. Le premier contrôle SHA lancé depuis
  la racine cherchait le fichier au mauvais endroit ; contrôle depuis dist ensuite réussi.
- Mesures courtes X11 : 178,09 Mio (+4,43), fd 17 (+0), threads 21 (-4) ; Wayland :
  163,98 Mio (+3,18), fd 98 (-12), threads 10 (-2) ; CPU repos 0 %/1 s. Pas de garantie
  d'absence de fuite sur longue durée. Checksum/version/mode sans FUSE réussis.
- SHA256 finale : c7cb23fff6611b923119603e8a315331e63ccda821345ac539b398a8e39c9514.
  Fichiers documentaires mis à jour : cette mémoire, ROADMAP et VALIDATION-0.3.0.
- Limites confirmées : scripts réseau = clients système, pas connexions UI réelles
  de bout en bout. Moteurs intégrés non livrés ; Windows/KDE, clipboard RDP et matériel
  physique non testés. Prochaine tâche P1-01 inchangée : moteur SSH/PTY intégré et suivi
  de connexion sur le laboratoire autorisé ; ne pas transformer ces tests en statut DONE.

### Codex — 2026-11-07, 0.3.0 : simulations, ressources et connexions VNC/série

- Travail local autorisé, aucun accès à ia.aurelson.com. L'utilisateur a explicitement
  autorisé RDP loopback isolé puis demandé SSH/SFTP, VNC et faux switch série.
- Fichiers applicatifs : profiles/store/dialogs/simulation/ui/style/main, nouveaux
  dialogs/{exchange,diagnostics,rdp,connections}.rs et icons.rs ; build.rs et SVG originaux
  assets/icons, assets/simulations/serveur-ia.json. Scripts smoke-profiles/capture-preview,
  test-{ssh-sftp,rdp,vnc-serial}-local.py, paquetage atomique et notices.
- Dossiers, import JSON versionné/prévisualisé, export consenti sans écrasement, anciennes
  données migrées, verrou interprocessus et une écriture active ; données utilisateur préservées.
- Laboratoire IA : édition, dossiers, copies récursives bidirectionnelles bornées, clipboard
  texte borné/annulable ; aucune commande réseau. `--demo` utilise des profils éphémères,
  `--offline` bloque clients/diagnostics et refuse la réutilisation d'une autre instance.
- Options RDP : tailles fixe/dynamique/smart, multi-écrans, audio/micro/imprimantes,
  clipboard texte/fichiers et pin SHA256. Paramètres matériels non testés sur Windows.
- VNC : TigerVNC externe avec tunnel SSH activé par défaut, passerelle/port/utilisateur
  validés, agent/config OpenSSH, host-key checking ; hors tunnel X509Vnc/CA système.
  Tunnel via mécanisme natif TigerVNC sleep 20, non suivi dans l'UI ; clipboard désactivé.
- Série : picocom configurable (périphérique/débit/bits/parité/arrêt/flux), icône switch,
  simulation Rust en lecture seule (show version/interfaces/running-config/help), pas de sudo.
- I/O/crypto hors GTK, widgets désactivés pendant sauvegarde ; limites 2 Mio import,
  1 Mio édition/copie, 128 entrées/8 niveaux ; clipboard 64 Kio/2 s ; diagnostics 20 s.
  Références faibles pour fenêtres/listes et destruction du contenu à la fermeture.
- Erreurs corrigées : classe CSS vide GTK ; actions GtkCheckButton inaccessibles remplacées
  par ToggleButton ; course save/connect ; déconnexion de fenêtres de simulation ; références
  fortes cycliques. Le test initial a lancé une fixture .invalid avant le blocage offline :
  ce cas est documenté, aucun accès réel IA. Le terminal Ptyxis est désormais standalone.
- Tests locaux réels : OpenSSH clé valide/mauvaise clé/changement d'hôte, UTF-8 et PTY/resize ;
  SFTP fichiers/dossiers bidirectionnels, édition/relecture, symlinks/traversal refusés ;
  RDP NLA/pin valide, mauvais pin/mot de passe refusés et bureau virtuel affiché ;
  VNC à travers tunnel SSH avec rendu, réponse RFB invalide refusée ; série PTY 115200 8N1
  bidirectionnelle et sortie propre. Tous les services sont arrêtés à la fin.
- Outils Ping/Traceroute testés sur 127.0.0.1 : 4/4 réponses et 1 saut ; simulation et
  blocage offline vérifiés via UI. Aucun outil lancé sur le serveur IA.
- Cargo fmt/check/Clippy -D warnings/tests : réussis, 20 tests. AppImage 0.3.0 compilée
  dans dist avec checksum. Capture et résultats JSON de tests dans dist (non suivis).
  Dernière image : checksum, --version et extraction sans FUSE réussis ; après la
  correction du libellé du gestionnaire série, test GUI ciblé de l'image finale réussi
  (démo éphémère, menus/onglets, VNC/série, ouverture/annulation de profil, capture).
  Journaux privés dans dist/validation et revue automatisée dans review.json :
  aucun traceback, panic Rust ou critique GTK dans les essais finaux conservés.
- X11 : parcours chiffré/profils/menus/import-export/lab/clipboard/VNC/série/switch réussi ;
  177,96 Mio RSS, +4,45 Mio après 10 dialogues+3 labos, CPU repos 0 %/1 s,
  17 fd (+0), 23 threads (-2).
  Mesures courtes, pas une garantie d'absence de fuite. Wayland : parcours complet réussi,
  menus et profils VNC/série/switch inclus ; 160,89 Mio RSS (+3,18), CPU repos 0 %/1 s,
  98 fd (-12), 10 threads (-2). Ne pas inventer une validation KDE.
- Logs : erreurs négatives attendues, Shadow PEM/AUDIN amont conservées dans résultat RDP ;
  recherche KDC fictif supprimée du test SAM (NTLM seulement, NLA maintenue), 0 ERROR du
  client RDP authentifié et 0 critique GTK dans le bureau virtuel. Portails/AT-SPI privés
  bavards ; lancer les suites graphiques séquentiellement (conflit a11y sinon).
- OSV 173 crates Linux : deux avis de non-maintenance transitifs d'age (basic-toml,
  proc-macro-error2), pas de preuve de deux failles exploitables ; pas d'audit natif global.
- Suite : P1-01 moteur SSH/PTY intégré et suivi de cycle de vie sur ce labo autorisé,
  puis SFTP réseau intégré. RDP Windows réel, KDE, périphériques audio/impression/multimon,
  port série physique, VNC natif, coffre OS, auto-lock, SQLite et tunnels généraux restent ouverts.

### Codex — 2026-11-07, 0.2.0 : profils, menus et apparence

- Fichiers : Cargo.toml/lock, src/main.rs/ui.rs/style.css, nouveaux profiles.rs/store.rs/dialogs.rs,
  scripts/build-appimage.sh/smoke-ui.py et nouveaux smoke-profiles.py/capture-preview.py,
  notices packaging/third-party, README, docs ARCHITECTURE/SECURITY/ROADMAP et cette mémoire.
- P0-04 livrée : modèles typés sans mots de passe ; validation des hôtes/ports/utilisateurs,
  sérialisation et refus des champs inconnus ; arguments séparés sans shell.
- Menus et barre SSH/RDP/Paramètres branchés ; formulaires création/édition, favoris,
  clé SSH choisie par sélecteur natif, agent ; options RDP domaine/résolution/clipboard/plein écran.
- JSON privé ou chiffré au premier lancement : age 0.11.5 (MIT ou Apache-2.0), SecretString,
  0700/0600, écritures atomiques, refus de symlinks, limite 2 Mio ; crypto/I/O hors thread GTK.
  Choix JSON/age minimal pour cette étape ; SQLite reste à faire. Verrouillage manuel disponible.
- Clients externes OpenSSH/FreeRDP via Ptyxis (xterm en fallback), confirmation de la cible,
  aucune clé/mot de passe en arguments, SSH host-key checking, RDP NLA et cert:deny.
  LD_LIBRARY_PATH AppImage retiré pour lancer les clients système.
- FreeRDP installé avec authentification système (freerdp3-x11 3.32.1) ; ses options ont été
  parsées avec /help sans connexion (code 0). Aucun serveur réel contacté/testé.
- Finition UI arrondie : panneaux/onglets/boutons/champs ; disposition trois panneaux conservée.
- Corrections/optimisations : actions de menu factices supprimées, recherche des profils réels,
  sauvegarde non refermable pendant l'écriture, annulation explicite de connexion, suppression
  d'une copie complète des profils pendant l'I/O, notices limitées aux dépendances Linux.
- cargo fmt --all -- --check, cargo check --workspace, cargo clippy --workspace --all-targets -- -D warnings,
  cargo test --workspace : réussis ; 8 tests (sérialisation/validation/injection/options sûres,
  permissions/no-clobber, chiffrement/altération/mauvais mot de passe, taille/format/symlinks).
- AppImage finale 0.2.0 reconstruite, checksum vérifié et version exécutée, y compris en mode APPIMAGE_EXTRACT_AND_RUN. `python3 scripts/smoke-profiles.py dist/RustRemote-0.2.0-preview-x86_64.AppImage --capture` : code 0.
- Test GUI isolé : validation d'un formulaire vide, sauvegarde SSH/RDP chiffrée, refus d'une mauvaise phrase, verrouillage/réouverture, options RDP conservées, annulation de connexion, gestionnaire/Paramètres/Outils/À propos, actions exportées, chemin Fichier → Nouveau profil et ouverture/fermeture d'onglet. Aucun client distant lancé ; aucun profil utilisateur modifié. Capture finale inspectée dans `dist/RustRemote-preview.png`.
- Défaut d'accessibilité GTK localisé et corrigé : titres de menu sans action et entrées GtkModelButton sans nom exporté. Menus rendus par MenuButton/Popover et boutons GTK nommés, actions existantes conservées. Les tentatives de pilotage clavier/souris ont été retirées du test ; pas de dépendance XTest ajoutée.
- Les délais du pilote AT-SPI sont maintenant bornés en temps réel ; avertissements de cache AT-SPI GNOME observés, sans échec du test final. Statut trompeur « aucune connexion active » retiré puisque les clients externes ne sont pas suivis.
- Vérification locale `ssh -G -F /dev/null ...` : host-key checking ask, agent forwarding no, local command no, clear all forwardings yes. FreeRDP /help accepte les options, sans réseau. Contrôle des connexions réelles toujours non effectué.
- Erreurs corrigées : ambiguïté Read/Write::by_ref ; Clippy if imbriqués ; notices manquantes dans
  certaines crates récupérées à leur commit amont (ou texte standard déclaré et README). Notices et
  provenance conservées dans packaging/third-party ; aucun contournement du contrôle de licences.
- Le test AT-SPI initial confondait labels et champs ; sélecteurs EditableText corrigés.
  gapplication list-actions exige un desktop installé : remplacé par org.gtk.Actions.DescribeAll.
- Limites : aucune équivalence complète MobaXterm ; terminaux intégrés toujours fictifs,
  VNC/SFTP/tunnels/macros/Multi-Exec/coffre de mots de passe non implémentés. Migration de chiffrement,
  auto-lock, sauvegardes et suivi des clients externes à faire. Avertissement AppStream inchangé.

### Codex — 2026-11-07, correction visuelle à la demande de l'utilisateur

- Le premier aperçu avait trop d'espacements et un aspect tableau de bord ; la priorité utilisateur est la disposition compacte de `assets/maquette-rustremote.png`.
- Fichiers modifiés : `src/ui.rs`, `src/style.css`, `scripts/smoke-ui.py`, `MEMORY.md`, `docs/ROADMAP.md`.
- Menus Fichier/Sessions/Outils/Affichage/Aide et barre d'outils à icônes ; dossiers dépliables/recherche à gauche, onglets et aperçu terminal noir au centre, listing SFTP fictif et onglets de transferts à droite. Barre de statut compacte, séparateurs redimensionnables, onglet actif bleu.
- Ouverture d'un aperçu par Nouvelle session, SSH, session d'exemple ou Ctrl+T ; fermeture d'onglet conservée, menus Fichier/Quitter et Ctrl+Q câblés. Boutons des fonctionnalités absentes désactivés. Aucun protocole, secret ou hôte réel ajouté.
- L'affichage terminal est un TextView non éditable avec couleurs et contenu de démonstration original, pas un PTY. Le listing SFTP est fictif, explicitement indiqué dans l'UI.
- `cargo fmt --all -- --check`, `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` : réussis ; 0 test unitaire.
- `./scripts/build-appimage.sh` : réussi ; AppImage remplacé au même chemin `dist/RustRemote-0.1.0-preview-x86_64.AppImage`. Checksum associé vérifié ; avertissement AppStream connu inchangé.
- Nouvelle AppImage lancée sous X11/Xwayland ; `python3 scripts/smoke-ui.py` réussi. Capture actualisée `dist/RustRemote-preview.png`, rendu inspecté.
- Tests UI adaptés : appel explicite `Atspi.Text.get_text` pour éviter un conflit d'API Python ; comptage relatif des onglets pour fonctionner avec plusieurs aperçus déjà ouverts. Les premiers essais du test ont échoué sur ces sélecteurs, pas sur la compilation ; essai final réussi.
- Prochaine étape fonctionnelle inchangée : P0-04. Ne pas remplacer cette disposition par une interface à cartes sans demande utilisateur.

### Codex — 2026-11-07, AppImage demandé par l'utilisateur

- L'installation via `pkexec /usr/bin/apt-get install -y rustc cargo rustfmt rust-clippy pkg-config libgtk-4-dev` a réussi (code 0), authentification dans la fenêtre système, aucun secret dans les commandes.
- Versions exécutées : rustc 1.93.1, cargo 1.93.1, GTK4 4.22.4.
- Git initialisé localement, aucun commit/push ni dépôt distant.
- UI GTK4 directe (Relm4 non nécessaire pour ce premier prototype), crate gtk4 0.10.3 épinglée, notices MIT des bindings vérifiées par les métadonnées et fichiers téléchargés. GTK système sous LGPL ; notices natives incluses au paquetage.
- Fichiers créés : `.gitignore`, `Cargo.toml`, `Cargo.lock`, `src/{main.rs,ui.rs,style.css}`, `packaging/{rustremote.desktop,rustremote.svg}`, `scripts/{build-appimage.sh,smoke-ui.py}`. README et documents de reprise actualisés.
- Interface française sombre, trois panneaux redimensionnables, recherche dans les exemples et onglets ouvrables/fermables. Tous les protocoles et le coffre restent absents ; aucune connexion réseau de l'application.
- `cargo fmt --all -- --check`, `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` réussis. Ce dernier exécute 0 test unitaire ; test d'interface séparé prévu.
- Script de paquetage : appimagetool officiel, empreinte SHA256 vérifiée depuis l'API GitHub ; copie des dépendances ELF hors glibc avec notices de licence des paquets et crates. Cible de test : Ubuntu 26.04 x86_64 uniquement ; pas de promesse de portabilité générale, pas de release publique.
- Licence du code applicatif toujours à décider avant publication ; `publish = false`.
- AppImage créé : `dist/RustRemote-0.1.0-preview-x86_64.AppImage` (~23 Mo), exécutable. Empreinte dans le fichier `.sha256` associé, vérifiée avec `sha256sum --check`.
- `./scripts/build-appimage.sh` : code 0 après correction du mode de l'AppDir (mktemp crée 0700, corrigé en 0755) et utilisation d'une icône PNG (SVG source conservé). Premier essai rejeté par appimagetool sur permissions, aucun contournement activé.
- Lancement normal FUSE et `APPIMAGE_EXTRACT_AND_RUN=1 ... --version` : code 0, version 0.1.0.
- Lancement GUI depuis l'AppImage avec `GDK_BACKEND=x11` : fenêtre native affichée, test `python3 scripts/smoke-ui.py` réussi (trois panneaux, création/fermeture d'onglet, accueil). Capture `dist/RustRemote-preview.png` inspectée visuellement.
- Premier test UI : échec du sélecteur AT-SPI (bouton « Previous tab » au lieu de fermeture), corrigé en ciblant le label de l'onglet ; nouvelle exécution réussie. La capture Pillow du bureau Xwayland échouait ; capture ciblée de la fenêtre via XGetImage réussie.
- `bash -n scripts/build-appimage.sh` réussi. Sources applicatives, scripts et Cargo.lock ajoutés à l'index Git ; aucun commit.
- Avertissement restant : métadonnées AppStream absentes du paquet de test. P3-02 reste partielle (pas de .deb, CI, SBOM ou validation de distribution générale).
- Image PNG source ajoutée : `packaging/rustremote.png`. Les livrables et outils téléchargés sont ignorés par Git, le script permet leur reconstruction.
- Erreur de vérification corrigée : AT-SPI utilise `get_child_count()` (pas `child_count`).

### Historique — P0-01 terminée

- Fichiers modifiés : `MEMORY.md`, `docs/ROADMAP.md` uniquement.
- Maquette inspectée ; documentation d'architecture, produit et sécurité lue.
- `git status --short` : échec car aucun dépôt Git ; aucune modification existante écrasée.
- `uname -srmo`, `/etc/os-release` : Ubuntu 26.04.1 LTS, Linux 7.0.0-43-generic x86_64.
- `command -v`, `dpkg-query`, chemins standards : Rust/Cargo, Rustfmt, Clippy, pkg-config et GTK4-dev absents ; Git et compilateur C présents.
- `apt-cache policy` : candidats Rust/Cargo 1.93.1ubuntu1, pkg-config 2.5.1-4, GTK4 4.22.4+ds-0ubuntu0.1 (versions non installées).
- `apt-get --simulate install rustc cargo rustfmt rust-clippy pkg-config libgtk-4-dev` : code 0, résolution réussie ; aucune installation réelle.
- `sudo -n true` : authentification interactive requise. Installation à effectuer dans un terminal utilisateur ; aucun secret enregistré dans les fichiers ni transmis à une commande.
- Cargo fmt/check/clippy/test : non exécutés, outils et workspace absents.
- Décision : respecter le prérequis de la section 7 ; ne pas créer de squelette non testable avant installation. Aucune dépendance applicative ni licence choisie.

### Limites actuelles

Voir `docs/VALIDATION-0.5.0.md` : terminal SSH/série intégré et SFTP natif réels ;
RDP/VNC externes. SFTP borné (16 Mio, 128 entrées, profondeur 8, 30 s), reprise de
fichiers seulement, pas de file persistante. ProxyCommand personnalisé refusé.
Windows/AD, matériel physique, KDE et endurance non qualifiés. SQLite, IronRDP,
X11 forwarding et verrouillage automatique du coffre restent ouverts.

## 7. PROCHAINE ACTION EXACTE POUR LE NOUVEL AGENT

Partir de la 0.5.0 et de `docs/VALIDATION-0.5.0.md`, ne pas réécrire les moteurs
fonctionnels. Priorité SFTP suivante : file de transferts et limites configurables
avec budgets sûrs ; ensuite stockage SQLite/ergonomie P1-04. Réseau autorisé :
laboratoires locaux seulement ; aucun accès à ia.aurelson.com. La publication sur
GitHub et le remplacement des anciennes AppImages sont autorisés par l’utilisateur ;
conserver le dépôt privé et la licence autorisant l’usage professionnel sans revente.

## 8. Protocole de mise à jour (obligatoire)

À la fin **de chaque tranche** :
1. Remplacer « Dernier agent », date, phase et prochaine action exacte.
2. Mettre à jour tâches `[x]` **uniquement après vérification des critères** de `docs/ROADMAP.md`.
3. Décrire les fichiers touchés, les commandes de test réellement lancées et les résultats (réussite/échec/non lancé).
4. Enregistrer les décisions durables dans la table, en indiquant toute dépendance/licence retenue et sa justification.
5. En cas d'échec, écrire la cause et la commande de reproduction **sans données sensibles**.
6. Réduire les anciens détails à une synthèse utile ; conserver les décisions et blocages, pas les logs volumineux.
7. Ne jamais effacer le travail d'un autre agent ni inventer son historique. Faire un relais uniquement après sauvegarde cohérente des fichiers.

## Relais 0.5.0 — 2026-11-08

Codex : `sftp.rs`/`sftp_ui.rs` (progression, annulation, reprise vérifiée, sélecteurs
GTK), `ssh_route.rs` (HostName/ProxyJump strict), `tools.rs`, `dialogs/automation.rs`,
`terminal.rs`/`ui.rs` (tunnels, macros/Multi-Exec, contrôle privé après authentification),
version Cargo et harnais SSH/Wayland/CLIPRDR. Aucune dépendance applicative ajoutée.

Cargo fmt/check/Clippy -D warnings et tests réussis : 33 + 1 askpass. AppImage
0.5.0 construite et contrôlée par version/FUSE et extraction sans FUSE/SHA256.
SSH/SFTP de l’AppImage : vrais fichiers locaux/distants vérifiés, édition, conflit,
permissions, dossiers, lots, reprise/annulation, clés/agent, bastion/alias et refus
bastion inconnu réussis. Mot de passe/coffre après redémarrage et série PTY native
réussis sur l’image ; RDP profil/domaine/certificat/pixels/arrêt et Wayland natif
avec plein écran réussis. CLIPRDR GNOME/FreeRDP : texte et fichiers/dossiers dans
les deux sens, 10 cas réels, chemins FUSE et octets comparés.

Erreurs rencontrées : portail GTK FileChooser absent (dialogue GTK substitué),
cache AT-SPI Wayland obsolète (pompage événements/actions visibles), relais bastion
du laboratoire coupé après 5 s/8 Kio (budget adapté). Parcours combiné terminé en
échec de harnais après les étapes SFTP réussies : mauvais repérage/choix GTK
DropDown de tunnel ; conservé comme échec, rejeux ciblés séparés. Ne pas présenter
le premier parcours combiné comme intégralement réussi. Voir validation 0.5.0.

Rejeu ciblé des tunnels sur AppImage réussi après ouverture accessible du menu puis
sélection clavier vérifiée : trois modes avec écho bidirectionnel et ports fermés
à la déconnexion. Résultats dans `docs/validation/0.5.0.json`. Les tests du harnais
peuvent être limités par RUSTREMOTE_TUNNELS_ONLY / RUSTREMOTE_SERIAL_ONLY /
RUSTREMOTE_AUTOMATION_ONLY ; timeout global porté à 600 s pour le parcours enrichi.

Publication finale : sources poussées, commit applicatif
`4e64054bcd2119ddea5be7a458c5be50939987b7`, préversion GitHub `v0.5.0` publiée avec
AppImage + SHA256 : https://github.com/aurelson101/rustremote/releases/tag/v0.5.0 .
Le fichier retéléchargé de GitHub est identique (SHA256 `03151f5520f30a29f9d52b8d120ebe291ddbee0d69337108feb9609acef80570`).
Anciennes images locales 0.1.0 à 0.4.1 et leurs checksums supprimés après vérification
de la nouvelle ; aucune ancienne release/AppImage GitHub n’existait. Outil de build
`.tools/appimagetool` conservé. Dépôt toujours privé. Création de release initialement
refusée avec SHA court, corrigée en utilisant le SHA complet ; aucun token exposé.
Le dernier harnais avec focus explicite du dialogue a également passé les trois
modes de tunnel sur l’AppImage. Les changements après le commit applicatif sont
uniquement les traces de publication/validation dans la documentation.

## Incrément 0.6.0 — développé le 2026-11-09, publié le 2026-11-10

Anglais par défaut, français dans Paramètres après redémarrage (`i18n.rs`, catalogue
`assets/locales/en.tsv`, préférences migrées par défaut en anglais). Traduction des
contrôles et messages, jamais du contenu terminal/éditeur ni des noms utilisateur.
Les panneaux créés après démarrage et les expandeurs sont traités explicitement.

SFTP : vue locale/distante, multisélection, boutons toujours accessibles, double-clic,
DND local vers distant, menus contextuels, éditeur avec bouton Enregistrer visible,
rafraîchissement après mutation. Listing local borné 2048 entrées, un seul worker
avec coalescence des rafraîchissements. Budget protocole 16 Mio/128/8/30 s inchangé.
Progression préservée pendant le rafraîchissement automatique après un transfert.

Dossiers logiques hiérarchiques : `session_tree.rs`, `dialogs/tree.rs`, `exchange.rs`.
Chemins de 8 niveaux, déplacement atomique du sous-arbre et des connexions, refus
cycles/collisions. DND GTK et clic droit Déplacer ; zone racine distincte afin que
le conteneur parent ne vole pas les dépôts. Aucun déplacement de fichiers système.
Affichage : déplier/replier, rechercher, concentration/restauration. Outils : infos
système, empreinte de clé publique et ouverture du dossier des profils.

Distribution : build dans Debian 12 amd64 épinglé + Rust 1.93.0 vérifié SHA256,
`packaging/portable-build.lock.json` et `scripts/build-portable-appimage.py`.
Rootless unshare/fakeroot, APT uniquement dans `.tools/portable`, aucun sudo ni
service Docker. Prérequis hôte : Cargo, Python 3.11+, user namespaces. GTK ≥4.8,
VTE ≥0.70 ; menu contextuel GTK existant conservé, appel VTE ≥0.78 superflu retiré.
Bibliothèques graphiques/C++/Wayland de l’hôte conservées pour éviter les conflits
avec Mesa récent. Chargeur SVG et modules IBus/Fcitx compatibles embarqués ; chemins
GTK/GIO retirés lors du lancement des clients système. FreeRDP `xfreerdp` accepté
si une sonde bornée confirme la version 3, sinon refus avant connexion.

39 tests Rust et check/Clippy réussis. AppImage construite et démarrage X11 dans
Debian 12 réussi, ABI glibc minimale 2.36 auditée. Parcours anglais sur l’AppImage :
dossiers/DND/clic droit, outils, transferts SFTP fichiers+dossiers dans les deux
sens et édition réelle, préférence française après redémarrage PASS. Captures
anglaises inspectées et copiées dans docs/screenshots (cinq vues, laboratoire uniquement).
Les modules IBus/Fcitx compatibles éliminent les symboles indéfinis du parcours.
Wayland/plein écran/restauration et RDP local NLA depuis le profil (domaine,
mot de passe, certificat, pixels, déconnexion/reconnexion/arrêt) réussis sur l’image.
Le harnais compte explicitement le critical GTK connu et refuse les autres ; il
ne prétend pas avoir des logs sans erreurs. Focus GTK 4.8 toujours à corriger.

Erreurs de harnais résolues : GTK4.8 sans SHOWING (VISIBLE + géométrie), actions
sur parent du label, lecture Text avec longueur explicite, focus FreeRDP masquant
le popover (réactiver la fenêtre privée). clear_cache sur chaque nœud AT-SPI causait
un crash du harnais dans Debian ; retiré puis démarrage rejoué. Pour la capture
SFTP attendre les lignes distantes après refresh, car le statut conserve le résultat
du lot (il ne revient pas systématiquement à « Listing authentifié »).

Rejeu final après complément du catalogue : Debian 12 startup, Ubuntu X11 anglais/FR
avec SFTP/DND, RDP NLA et Wayland/plein écran tous PASS sur le même artefact.
SHA256 et limites conservés dans docs/validation/0.6.0.json.

Publication du 2026-11-10 : sources et cinq captures anglaises sur main, tag v0.6.0
sur 86615985090071be9a0d44227d5cb6f342d361b2, préversion publiée dans le dépôt privé
https://github.com/aurelson101/rustremote/releases/tag/v0.6.0 . AppImage, SHA256,
ABI.json et build-packages.txt retéléchargés et comparés aux quatre fichiers locaux.
SHA256 AppImage : 3009d663af6bc29e93fb6009adf485fa43804f35ff2908ca4466d5cc8cb8a428.
v0.5.0 reste le retour arrière ; aucun tag historique effacé. Le commit de relais
suivant ne change que les statuts de publication dans la documentation.

Prochaine tâche prioritaire : P1-04 reste PARTIAL (SQLite), mais corriger d’abord les
diagnostics de focus GTK 4.8 avec un test ciblé de fermeture/réouverture avant tout
nouveau changement fonctionnel. Qualifier ensuite KDE/Xfce/Cinnamon dans des bureaux
complets et étudier des builds distincts pour ARM/musl/glibc<2.36 si demandés.
Aucune qualification universelle Linux, Windows/AD ou d’endurance n’est acquise.

## Incrément 0.7.0 — 2026-11-14

Reprise propre sur main 34ba1f1, aucune modification préexistante. Inspection du
comportement Apple actuel de MGRemote (README/code), aucun code MGRemote importé.
TigerVNC installé 1.15 propose DH/type30. Plateforme MacOs, preset Apple, SVG original,
validation du compte <64 octets et tunnel SSH obligatoire vers le même Mac. Destination
VNC loopback vue du Mac ; StrictHostKeyChecking=ask, pas de repli VncAuth/None.
TigerVNC demande lui-même compte/mot de passe ; pas de stockage VNC ni d’injection
sur la ligne de commande. Authentification SRP/haute performance non intégrée.

Fichiers : profiles.rs, dialogs.rs/connections.rs, ui.rs, icône/manifest/catalogue ;
sftp_ui.rs/local.rs pour recherche, affichage cachés et tri. Changer le filtre vide
la sélection des deux panneaux ; appliquer un filtre lors d’un rafraîchissement ne
doit pas vider la sélection de l’autre panneau (corrigé avant le build final).

Test indépendant scripts/test-apple-local.py : client TigerVNC réel, simulateur RFB
Apple003.889/type30, identifiants éphémères, bureau X11 privé et framebuffer. Mauvais
mot de passe, downgrade sansARD et clé trop longue refusés. Le transport de ce seul
simulateur est loopback ; le tunnel SSH est rejoué séparément via le labo VNC existant.
Mac physique/VM macOS non testé ; ne pas présenter ces résultats comme un Mac certifié.
TigerVNC peut quitter avec code0 après refus : test fondé sur refus protocole et non
sur code de sortie. XAUTHORITY privé requis également pour les appels Xlib/PIL.

42 tests Rust et fmt/check/Clippy réussis. Premier harnais GUI sur GTK hôte arrêté
au bouton Move (sélecteur/focus) ; le parcours de l’AppImage GTK4.8 réussit, y compris
Apple, SFTP et français après redémarrage. Warnings/criticals de focus GTK4.8 toujours
présents et documentés, pas de promesse zéro bug. Build portable Debian12/ABI2.36
conservé. Dernier rejeu final AppImage SSH/SFTP/Apple et Wayland PASS ; captures Apple/SFTP inspectées et versionnées, résultats dans docs/validation/0.7.0.json. Publication effectuée et vérifiée ci-dessous.

GitHub constaté PUBLIC le 2026-11-14 via gh repo view (contrairement à la visibilité
privée historique) ; aucun changement de visibilité effectué. Préserver ce réglage.

Publication 0.7.0 effectuée le 2026-11-14 : tag sur
`a132fbb72e2f8df8fe4a42b30815cef1a1e3f7f5`, préversion disponible :
https://github.com/aurelson101/rustremote/releases/tag/v0.7.0 . Quatre assets
AppImage/SHA256/ABI/versions de paquets retéléchargés puis comparés aux locaux.
SHA256 : 683bc554341cbd1ead6b2989a6752123f000441546710895e8b907a3f5f3c6a5.
Dépôt public conservé, anciennes releases préservées. Le commit suivant n’actualise
que les documents de publication et le lien officiel Apple du README.

Prochaine tâche : qualifier un Mac réel de bout en bout (tunnel/compte/écran et SFTP
APFS) uniquement avec autorisation de sa cible ; sinon poursuivre les laboratoires.
Corriger ensuite les diagnostics de focus GTK et examiner le sélecteur Move sous
GTK natif de l’hôte. P1-04/SQLite et P2-02 moteur intégré restent ouverts. Ne pas
annoncer de parité ARD haute performance ni de stockage du mot de passe VNC.

## Incrément 0.8.0 — 2026-11-14

Reprise propre sur e43af17. Demande : Apple dans le clic droit des dossiers et
outil de découverte Windows/Apple/Linux avec ajout de connexions/dossiers/comptes.
`exchange.rs` ajoute Apple (preset4) et VNC au menu existant. L’éditeur conserve
le dossier demandé ; passerelle Apple laissée vide reprend host/user du formulaire.
`editor_prefilled` réutilise le même chemin de validation/coffre/persistance pour les
résultats réseau, sans connexion automatique.

Nouveaux `discovery.rs` et `dialogs/discovery.rs`, action/menu Outils. Simulation
par défaut ; scan réel explicitement autorisé, RFC1918/loopback IPv4 /24 max,
ports22/3389/5900/445, huit workers, 30s + fin I/O courte, annulable. Lecture RFB
limitée pour type30, sans choisir d’authentification. OS indicatif : ne pas assimiler
SSH à Linux ou SMB/RDP à une preuve Windows. IPv6/public/link-local refusés. Aucun
réseau réel scanné pendant le développement : sockets factices loopback en tests.

45 tests Rust et fmt/check/Clippy réussis ; AppImage 0.8 construite, ABI glibc 2.36 et
startup Debian 12 passés. Harnais GUI étendu pour menu Apple de dossier, contrôles
scope/consentement et création de trois profils depuis les résultats simulés avec
comptes et dossiers existants/nouveaux. Les CheckButton GTK4.8 n’offrent pas toujours
une action AT-SPI cliquable ; test corrigé par clic physique dans le Xvfb privé.
Mode RUSTREMOTE_DISCOVERY_ONLY=1 pour rejeu ciblé, le parent rapporte discovery_gui
au lieu d’affirmer que le terminal GUI a été testé dans ce mode.

Parcours ciblé et complet de l’artefact final PASS ; bouton dynamique traduit après
revue de capture, simulation reste hors ligne après bascule du contrôle. Capture
inspectée, README/rapport à jour. Publication vérifiée ci-dessous.
Ne pas scanner un réseau réel pour qualifier le produit sans cible autorisée.

Publication 0.8.0 effectuée le 2026-11-14 : tag sur
`7b6492f390b18f1832841abcfec20826c622065e`, release
https://github.com/aurelson101/rustremote/releases/tag/v0.8.0 . Les quatre assets
AppImage/SHA256/ABI/versions de paquets ont été retéléchargés et comparés aux locaux.
SHA256 : 6499c7effff769a214bb832a551fb8b1345d277c902d6c24d5cfa5894c34bede.
Dépôt public conservé, anciennes releases préservées. Le commit de relais suivant
ne change que les statuts de publication des documents.

Prochaine tâche : qualifier une plage LAN explicitement autorisée si demandée ;
sinon poursuivre les labs. Identification OS exhaustive/IPv6 et diagnostics de focus
GTK restent ouverts. Les ports n’identifient pas un OS de façon certaine. Ne pas
retirer la simulation des profils créés depuis les équipements fictifs.

## Correctif 0.8.1 — 2026-11-14

Demande de vérification bugs/failles/améliorations, limitée à la nouvelle découverte.
Reprise propre sur c37547d. Défauts confirmés par inspection/tests : limite huit
workers seulement par fenêtre (scans cumulables), résultat final indifférencié
terminé/annulé/timeout, lignes conservées après changement de cible/mode.

`discovery.rs` : permis global AtomicBool/Drop, refus du scan concurrent, rapport
typé Complete/Cancelled/TimedOut/Simulated, hôtes traités/total et résultats partiels.
`dialogs/discovery.rs` : invalidation des lignes et consentement, annulation de job
obsolète, compteur de génération pour ignorer sa réponse tardive ; champ IPv4 limité
à 64 caractères. Catalogue anglais et harnais GUI actualisés pour cette politique.

49 tests Rust et fmt/check/Clippy réussis, dont refus concurrence/libération permis,
expiration avant réseau, réponse RFB lente/incomplète et compteurs excessifs.
AppImage 0.8.1 portable construite et startup Debian 12 PASS. Rejeu GUI ciblé discovery et
Wayland PASS ; contrôles SSH/SFTP protocolaires du parent PASS. Aucun scan LAN réel ni autre connexion serveur.

À vérifier ensuite : diagnostics focus GTK4.8 encore ouverts, file SFTP persistante
et limites configurables ; noms DNS/mDNS optionnels et IPv6 avec scopes explicites.
Ne pas annoncer ces suggestions comme déjà implémentées, ni un audit global de
sécurité ou d’absence de fuite mémoire. Publication vérifiée ci-dessous ; preuves dans VALIDATION-0.8.1.md.

Publication 0.8.1 vérifiée le 2026-11-14 : tag sur
`ed08e9e420a75d13ad30bd31e0f422d06d87ca9d`,
https://github.com/aurelson101/rustremote/releases/tag/v0.8.1 . Les quatre assets
ont été retéléchargés et comparés aux locaux ; SHA256 AppImage :
d0d5f763874f2093c9646284edd060122da5328bb317c25ea54105239f71146c.
Les anciennes releases sont préservées ; aucun changement de visibilité du dépôt.
Le commit de relais suivant ne modifie que les documents de publication.
Prochaine priorité proposée : reproduire/corriger le focus GTK, puis file SFTP.

## Reprise 0.9.0 — 2026-11-14

Demande : blocage/navigation souris SFTP puis points « à poursuivre ». Dépôt propre
au départ 00ea399. Changements : sftp_ui/local/queue, backend sftp, Store, nouveau
transfers.rs, preferences/settings, terminal, discovery/UI, RdpForm, catalogue EN,
harnais connecté et README. Pas de connexion réelle au serveur IA ni scan LAN.

Cause souris : ListBoxRow::activate est un signal clavier ; écoute maintenant de
ListBox::row-activated et geste clic simple dossier (Ctrl/Shift préservés), ouverture
différée hors callback GTK. List canonicalisé via realpath. File max256, écritures
atomiques hors UI, flock, reprise explicite après réouverture, Running récupéré en
Interrupted, chiffrement age identique au magasin actif sans identifiants dans la
file. Nom de sidecar SHA256 du nom du profil. Renommage/changement chiffrement des
profils ne migre pas les anciennes files ; documenté. Limites bornées en paramètres.

54 tests applicatifs +1 askpass, fmt/check/Clippy passent. Premier lab GUI arrêté sur
une assertion de sélection devenue fausse après nouveaux clics ; test rectifié par
sélection explicite préalable. Rejeu GUI anglais PASS : cinq entrées/sorties souris
par panneau, uploads/downloads récursifs multiples, DND, édition, fermeture/réouverture
et démarrage explicite de file persistante. Le test GUI des réglages a trouvé les SpinButton non validés avant sauvegarde :
update() ajouté aux six champs numériques. Rejeu final anglais avec
G_DEBUG=fatal-criticals PASS, dont limites enregistrées32/256/12/60 et langue
française après redémarrage. Fenêtre SFTP défilante pour la file dépliée.

GDB GTK4.8 : gtk_root_get_focus venait de RdpForm::new qui appelait set_current_page
avant GtkRoot. Déplacement au premier map ; startup sous G_DEBUG=fatal-criticals
PASS. Un GtkText focus-out nonfatal reste reproductible sous fatal-warnings : trace
sur blink_cb, sans frame applicative ; ne pas annoncer tous les diagnostics éliminés.
DNS/mDNS : /usr/bin/getent hosts, NSS hôte, timeout800ms/nom,32hôtes, budget30s,
annulation, sortie1Kio et nom ASCII validé, affichage seulement. Test localhost et
IPv6 loopback PASS ; pas de qualification mDNS réel/AD/macOS/LAN/mémoire longue.

Build portable final et startup Debian12 PASS. Contrôles Cargo et55tests PASS.
Preuves : VALIDATION-0.9.0.md et validation/0.9.0.json. Publication0.9.0 effectuée sur `ed643426f7f86f701ff4bc1c52d6fea73ece8f27`.
https://github.com/aurelson101/rustremote/releases/tag/v0.9.0 ; quatre assets retéléchargés et identiques aux locaux, SHA256
AppImage : `ecc4576883aca2613acd70584a494e3d068659cf920d8d15de2cb7894121bcd8`. Anciennes releases préservées.
Rejeu Wayland final avec G_DEBUG=fatal-criticals PASS (startup/plein écran).
Le commit de relais suivant ne change que les statuts de publication.
À poursuivre après livraison : diagnostic GtkText focus-out nonfatal et qualification
mDNS/LAN/matériels sur cibles précisément autorisées ; migration des anciennes
files lors de renommage/changement de chiffrement, reprise récursive partielle.

## Confidentialité et licence — 2026-11-14

Demande explicite : politique sans collecte automatique, licence compatible avec
la condition OSI de SignPath, publication GitHub. Dépôt propre au départ a80d3d9.
Ajouts/modifications : PRIVACY.md bilingue, LICENSE texte standard GPLv3 intégral,
NOTICE et README grant GPL-3.0-only pour le matériau original, Cargo.toml SPDX.
La revente est désormais permise sous conditions GPL ; source correspondante et
libertés des destinataires doivent être préservées. Anciens tags/binaires inchangés,
licences tierces conservées. Aucun changement de code applicatif ni nouvelle image.

Politique : aucune télémétrie/analytics/publicité/crash upload vers le mainteneur ;
traitement local, secrets dans trousseau selon choix, transferts/diagnostics/DNS/mDNS
vers destinations demandées, plateformes tierces et demandes support volontaires
explicitement distingués. Contact public fourni par l'utilisateur. Pas de promesse
mensongère d'absence de toute donnée traitée ou de toute connexion réseau.

README inclut une politique de signature au statut non inscrit/non signé, avec
prérequis provenance/MFA/validation manuelle. Aucune admission SignPath revendiquée ;
version Windows publiée et admissibilité découverte réseau restent à examiner.
Vérification : GPL copiée à l'identique depuis /usr/share/common-licenses/GPL-3 ;
Cargo metadata GPL-3.0-only, fmt/check/Clippy -D warnings et55tests PASS.
Prochaine tâche : candidature SignPath à compléter avec URL PRIVACY.md après push ;
portage/CI Windows et examen SignPath restent ouverts. Aucun formulaire soumis ici.

## Rapport local et release 0.9.1 — 2026-11-14

Demande : rapport HTML SignPath non publié, vérifications bugs/améliorations,
nouvelle release puis suppression des anciennes. Dépôt propre au départ1250357.
Rapport autonome dans dist, ignoré par Git et absent de l'AppImage : 19 champs,
copie avec gestion d'échec et impression. Brave headless isolé : affichage bureau/
mobile, logique copie succès/refus (clipboard simulé), impression et absence de
ressources distantes PASS. Aucun formulaire soumis. Coordonnées uniquement dans
le rapport local, pas de fichier de candidature personnel ajouté au dépôt.

0.9.1 : À propos ajoute GPL/copyright/non-garantie/confidentialité avec anglais ;
packager et builder isolé embarquent PRIVACY.md avec LICENSE/NOTICE. Premier build
échoué car PRIVACY absent de la liste de copie isolée ; correction et rebuild PASS.
Octets des trois notices et manifeste SPDX vérifiés après extraction. 55tests,
fmt/check/Clippy et syntaxe scripts PASS. Rejeu GUI anglais avec criticals GTK
bloquants PASS : About, SSH/SFTP, transferts multiples/dossiers/DND/édition,
navigation souris, file persistante, limites et langue. Warning GtkText connu reste.
Pas de nouvelle qualification LAN, Windows/macOS, périphériques ou endurance.

Six releases GitHub v0.5.0 à v0.9.0 sauvegardées avec métadonnées, tous les assets,
SHA256 et vérification des sidecars. Archive dans dist/release-backups, hors Git.
Publication0.9.1 effectuée et quatre assets retéléchargés/comparés ; source
`db99bb1ba943b3f244f8c31c3aafebd706d8254f`. Six anciennes releases supprimées après vérification des sauvegardes
et des IDs/métadonnées inchangés ; six tags Git conservés avec mêmes cibles. Archive
locale complète22assets et métadonnées, plus17anciens artefacts locaux déplacés ;
rapport HTML et nouvelle AppImage préservés. SHA256 nouvelle image : `e2642a459140ad0326117f50aee5d6b85e767834008fa085145abd101b18a29b`.
https://github.com/aurelson101/rustremote/releases/tag/v0.9.1
Le commit suivant ne modifie que les statuts de livraison. Prochaine tâche :
qualification GtkText focus-out/mDNS/matériels selon autorisation, portage Windows
et admission SignPath restent ouverts. Aucun formulaire SignPath envoyé.

## Focus GTK et feuille de route Windows — 2026-11-15

Demande : corriger l'avertissement GTK, puis hiérarchiser le portage Windows.
Dépôt propre au départ961f470. Reproduction minimale sous les libs GTK4.8.3 extraites
de l'AppImage0.9.1 : champ actif dans panneau set_sensitive(false), callback de
clignotement sans focus-out ; G_DEBUG=fatal-warnings =>exit133. Libérer le focus
avant désactivation =>exit0. Ni filtre des warnings ni curseur désactivé.

Nouveau helper dialogs::set_input_sensitive : vérifie que le focus appartient au
sous-arbre à désactiver, puis le libère avant changement de sensibilité. Appliqué
aux profils, paramètres, mot de passe, import, découverte, SFTP, moniteurs RDP et
passerelle VNC. Focus hors panneau préservé. Test GTK dédié ignoré par défaut car
nécessite affichage ; exécuté explicitement sous Xvfb/bus privés et GTK4.8 avec
fatal-warnings : PASS.55tests normaux et fmt/check/Clippy PASS. Build portable et
startup0.9.2 PASS ; image locale, pas de publication0.9.2 ni modification de0.9.1.

Premier GUI anglais avec G_DEBUG global fatal-warnings PASS sans GtkText applicatif,
mais portails du lab interrompus par leurs propres warnings. Harnais rectifié :
RUSTREMOTE_GTK_FATAL_WARNINGS=1 rend les warnings fatals uniquement dans RustRemote.
Rejeu final de ce mode PASS : aucun GtkText ni warning/critical GTK RustRemote.
Ne pas affirmer que les services externes du labo sont sans warning.

Roadmap Windows dans docs/ROADMAP.md : GTK4+ConPTY prouvés d'abord, frontières OS/CI,
stockage/ACL/coffre, SSH/SFTP, RDP mstsc, ergonomie/UI Automation/DPI, ZIP puis MSIX,
Store/signature, VNC/Apple/série ensuite. Tous les lots Windows TODO, aucun binaire
Windows, aucun pipeline ou compte Store prétendu actif. Références Microsoft/GTK
vérifiées. Ne pas créer dix crates ni remplacer l'interface Linux avant le PoC.

Fichiers : dialogs.rs et sous-modules settings/exchange/discovery/rdp/connections,
sftp_ui.rs, test smoke-connected, Cargo version/lock0.9.2, ROADMAP et validation0.9.2.
Le rapport HTML personnel reste local et les backups/releases existants inchangés.
Résultats consignés dans VALIDATION-0.9.2.md et validation/0.9.2.json.
Prochaine tâche : WIN-01, preuve GTK4/ConPTY sur Windows dédié ; le portage n'est pas
implémenté. Modifications locales non committées/non poussées dans cette étape.
Pas d'infrastructure réelle contactée.

## Publication 0.9.2 et démarrage Windows — 2026-11-15

Utilisateur autorise la publication GitHub du correctif et le début du portage,
avec MSI/WinGet prioritaires, puis MSIX/signature. « Linux en MSI » interprété comme
Windows en MSI (Linux conserve l'AppImage). Les changements GTK précédents sont
connus, testés et autorisés pour publication ; le rapport HTML reste hors Git.
Publication0.9.2 en préparation ; début Windows isolé du binaire Linux existant.

Premier incrément Windows : experiments/windows-probe (GTK4 séparé, API ConPTY
Windows natives, cmd.exe système AutoRun désactivé, commandes internes fixes,
entrée/sortie UTF-8, resize,10s max enfant, transcript mémoire64KiB non journalisé).
Main GTK reste réactif via worker/canal. Compilation et Clippy du frontend sur
Linux PASS ; aucune preuve Windows à ce stade. Workflow natif manuel en préparation,
MSYS2 UCRT64, actions épinglées, permissions lecture. Linux principal inchangé par
ce package indépendant. WIN-01 reste IN PROGRESS, pas de renderer terminal ANSI ni
profil Windows intégré. Pas de MSI de démonstration présenté comme produit fini.

Première CI Windows43691391385 : SDK/GTK installés et compilés, mais erreur E0283
d'inférence Result dans la closure de test ConPTY (code non compilé sous Linux).
Type Result<(),String> explicité ; nouveau run nécessaire. Le runner GUI utilise
Cairo pour ne pas dépendre d'un GPU. L'artefact de faisabilité distribue seulement
les rapports, pas d'exécutable produit sans runtime/notices ni de faux MSI.

CI43692050108 : compilation Windows PASS ; test ConPTY sort avec marqueur absent.
Le processus enfant avait terminé, mais la console était fermée immédiatement avant
la fin du rendu asynchrone ConHost. Attente bornée par canal (2s après exit, sans
sleep arbitraire) du marqueur vu par le reader avant ClosePseudoConsole, suivant
le besoin de rattrapage documenté par l'exemple Microsoft. Nouveau rejeu requis ;
ne pas annoncer ConPTY validé avant succès. Diagnostics d'échec limités à tailles/
présence ASCII/validité UTF-8, sans transcript ni secret journalisé.

CI43692887565 : compilation PASS, mais attente du flush seule insuffisante :
194octets de contrôle et aucun préfixe de réponse ; bannière CMD envoyée au parent.
Cause identifiée dans microsoft/terminal discussion15814 : Windows copie parfois
les flux standard redirigés du parent dans le child ConPTY, même bInheritHandles=false.
STARTF_USESTDHANDLES avec les trois handles standard nuls force les handles ConPTY.
Correctif ajouté ; l'attente bornée de flush reste utile mais n'était pas la cause
principale du marqueur absent. Rejeu requis, ne pas déclarer la preuve validée encore.

## Résultat de livraison et preuve Windows — 2026-11-15

Release0.9.2 publiée sur845238f3fbe12cd8d05cdb37e7d1d75faa3b675d : AppImage, SHA256,
ABI et build-packages retéléchargés et identiques aux locaux.0.9.1 préservée.
https://github.com/aurelson101/rustremote/releases/tag/v0.9.2

Quatrième CI43693375903 sur57f93fafd44b6349f85157dc4e470e5cf011d5e7 PASS après les
correctifs. Rapport téléchargé : CONPTY_OK entrée/sortie UTF-8, resize100x30,
exit0,546octets,45ms sur ce seul test (pas un benchmark). GUI_SMOKE_OK. Environnement
natif x86_64-pc-windows-gnu, Rust1.100.0/MSYS2, GTK4.24.1. Aucun transcript ni secret
journalisé. L'attente de flush ne suffisait pas : le correctif décisif était d'éviter
la copie des stdio parent redirigés ; le test tee protège ce cas de régression.
Artefact diagnostic uniquement, sans exe/MSI/MSIX et sans revendication Windows fini.

WIN-01 PARTIAL. Prochaine tâche concrète : choisir/prouver le rendu ANSI interactif
et brancher clavier/resize GUI sur ConPTY avant d'adapter les profils/stockage/coffre
et SSH/SFTP/RDP. Ordre utilisateur : MVP Windows → MSI → WinGet → MSIX/signature.
Ne pas soumettre un manifeste WinGet avant un MSI réel, public, hashé et qualifié.
Pas d'infrastructure réelle ni de dépôt communautaire contacté par l'application.
Le workflow est manuel et borné25min, permissions lecture et actions épinglées.
Annotation CI : upload-artifact v4 Node20 est exécuté via Node24 ; passage à une
version native Node24 à prévoir lors de maintenance (pas un échec de ce run).
Le rapport HTML SignPath reste local, exclu de Git ; politiques de publication
et licenceGPL inchangées. Preuves : docs/validation/windows-probe.json.


## 2026-11-15 — revue ciblée Linux et Windows (suite)

Départ propre sur 830221f. Corrigé src/sftp.rs : la sauvegarde atomique de
l’éditeur remplaçait un fichier exécutable par un temporaire 0600. Le temporaire
reprend maintenant les permissions ordinaires du fichier (0777), avant rename ;
échec fermé si mode absent ou chmod refusé, nettoyage si chmod échoue. Les bits
privilégiés ne sont pas rétablis. ACL, propriétaire et attributs étendus ne sont
pas préservés par ce mécanisme : limite à traiter séparément.

experiments/windows-probe/src/{conpty,main,probe_output}.rs : validation UTF-8
stricte et sortie bornée ; auparavant from_utf8_lossy pouvait accepter un marqueur
correct malgré d’autres octets invalides. Test local valide/malformé/marqueur
absent/dépassement PASS ; aucun nouveau test natif Windows réalisé dans cette étape.

scripts/smoke-connected.py : assertion conservation 0755 après édition distante.
Premier labo GUI natif échoué avant SFTP : clic générique Close a fermé la fenêtre
principale sur le GTK installé. Corrigé le scope du helper click (y compris sa
recherche de bouton visible) et ciblé le dialogue About RustRemote.

Vérifications : cargo fmt/check/clippy(-D warnings)/test workspace PASS : 54 tests
principaux +1 askpass, 1 test GTK explicitement ignoré sans display. Prototype :
fmt/test/clippy offline PASS (1 test). Aucune publication/commit/push ni modification
de release ; aucune connexion réelle, seuls services loopback de laboratoire.
Priorités dans ROADMAP : Windows ANSI/clavier/resize/arrêt puis frontière OS,
stockage sécurisé et MSI ; Linux endurance, files concurrentes, migration des
files lors de changement de profil et qualification des bureaux restent ouvertes.

Résultat du rejeu GUI natif : échec avant le scénario SFTP, action « Move » introuvable
après sélection du dossier. L’application reste active ; le premier problème Close
est dépassé. Automatisation DropDown/AT-SPI du GTK hôte à qualifier, pas de cause
applicative affirmée. La conservation 0755 est compilée et couverte par une assertion
ajoutée, mais cette assertion n’a PAS été atteinte : validation runtime encore TODO.
Le laboratoire protocolaire loopback passe : OpenSSH UTF-8/PTY/resize, mauvaises clés
et clés hôte modifiées refusées, SFTP fichiers/dossiers bidirectionnels et édition,
traversal/liens refusés. Ce contrôle utilise OpenSSH/Paramiko, pas l’éditeur Rust.
Journal local : /tmp/rustremote-review-lab.log ; résultat protocolaire dist/ssh-sftp-local-result.json.
Prochaine action Linux : corriger/qualifier l’automatisation native « Move » ou rejouer
sur le runtime portable, puis atteindre l’assertion permissions SFTP. Ne pas déclarer
une nouvelle release validée sur la base de ce rejeu incomplet.


## 2026-11-15 — WIN-01 : preuve de rendu ANSI GTK

Changements antérieurs conservés (SFTP, pilote GUI et validation ConPTY) ; aucun
commit/push/release dans cette étape. Prototype indépendant complété :
- src/terminal.rs : vt1000.18.1, capture ANSI vers cellules puis markup Pango
  échappé ; styles/couleurs ANSI256/RGB, curseur, UTF-8/caractères larges.
- src/main.rs : aperçu déterministe sans shell, zone sombre sélectionnable avec
  défilement ; résultat du test worker affiché dans le même écran. Smoke vérifie
  écran mappé/non vide et texte rendu (aucun ESC brut).
- src/conpty.rs : retourne rapport+écran, exige le marqueur dans l’écran ANSI
  interprété en plus du contrôle du flux brut. Pas de transcription dans les logs.
- Cargo.toml/lock : ajout vt100=0.18.1 et quatre dépendances transitives ; licences
  MIT ou MIT/Apache-2.0 compatibles. Requête OSV ciblée des5versions : aucune
  vulnérabilité connue retournée, sans garantie générale de sécurité.
- .github/workflows/windows-probe.yml : tests ANSI avant ConPTY/smoke natifs ;
  README du prototype et ROADMAP actualisés.

Limites explicites : grille60×160,64Kio d’entrée, zéro scrollback, aucune action
OSC/URL/presse-papiers. Il s’agit de snapshots après terminaison, pas de terminal
interactif. Pas de clavier ConPTY ni resize GUI synchronisé, ni qualification
polices/IME/DPI native Windows. Le reste de l’application n’est pas encore porté.

Vérifications Linux : prototype fmt/test/clippy(-D warnings) PASS,4tests (3ANSI +
1validation flux), build PASS. Smoke GTK Xvfb : ANSI_GUI_OK et GUI_SMOKE_OK.
Workspace Linux fmt/check/clippy/test PASS :54+1tests,1GTK ignoré sans display.
Une erreur de compilation initiale venait de l’API vt1000.18 (dimensions NonZeroU16),
corrigée avant les tests. Aucun test natif Windows de cet incrément : workflow
préparé mais non lancé, pas de revendication MSI ou release Windows fonctionnelle.
Prochaine tâche : transport ConPTY persistant, clavier/resize/fermeture puis preuve
native avant les adaptations stockage/protocoles. Les modifications Linux et les
limites du dernier rejeu SFTP restent inchangées.

Capture finale inspectée : dist/windows-ansi-preview.png (locale, ignorée Git),
écran ANSI lisible, couleurs/UTF-8/curseur, bouton accessible. Application maintenue
active avec G_DEBUG=fatal-warnings, capture sur X11 isolé. Premier essai de capture
noir puis timeout : backend non forcé ; corrigé la procédure avec GDK_BACKEND=x11
pour empêcher le choix Wayland hérité. Smoke rejoué après changement CSS sur X11 :
ANSI_GUI_OK + GUI_SMOKE_OK. Les avertissements de services portal à la fermeture
et DRI3 logiciel concernent le laboratoire ; aucun avertissement GTK applicatif
observé dans le journal de capture. Pas de test natif Windows dans ce résultat.


## 2026-11-15 — demande de port complet Windows11 / Server2022

Travail en cours WIN-01 : live.rs/live_ui.rs/terminal_keys.rs ajoutés au prototype.
Session ConPTY persistante, IM commit, touches ANSI, resize selon mesures Pango,
copie et collage confirmé borné et lié à l’identité de session (pas de collage
retardé vers une autre connexion), déconnexion hors GTK. ConPTY sous Job Object
kill-on-close, enfant créé suspendu puis assigné avant ResumeThread. Reader actif
pendant ClosePseudoConsole pour Server2022 ; writer séparé pour ne pas bloquer le
signal d’arrêt quand le pipe d’entrée est saturé. OSC fixe (vt100 std désactivé),
écran coalescé sans transcripts en queue, runs Pango groupés pour réduire CPU/RAM.
7tests prototype PASS, Clippy PASS ; root fmt/check/clippy/test PASS (55+1ignoré).
CI ciblée windows-2022 avec --self-test-live et --smoke-live-ui ajoutée. Native en
attente au moment de cette note. Windows11 nécessite une VM dédiée (question envoyée).
Cible serveur avec Desktop Experience, pas Server Core. Aucun protocole complet,
coffre Windows ou MSI livré à ce stade. Modifications Linux précédentes conservées.


WIN-01 natif PASS sur branche windows/server2022-interactive, commit a29f8f1,
run43698455015. Rapports téléchargés et lus dans dist/windows-probe-validation/
43698455015 : Windows10.0.20348.5870 (Server2022), Rust1.100.0/MSYS2, GTK4.24.1.
Build,7tests, ConPTY simple, flux live/UTF-8/resize/exit0/annulation, GUI IM commit
→ConPTY→affichage→resize→disconnect PASS. Ce n’est pas une VM Windows11, aucun
protocole distant testé. L’utilisateur ne dispose pas de Windows11, demande des
simulations, README/GitHub/captures et suppression des anciennes releases.
Ajouts de contrôle en cours : collage via clic droit/CtrlShiftV, refus des contrôles
collés, réponse différée liée à la session, test OSC long (8tests locaux), état
« stopped » vérifié explicitement dans smoke GUI. Captures GTK de la seule fenêtre
avec create_new, sans capturer le bureau ; premier smoke/capture Linux PASS.
Sauvegarde v0.9.1 et vérification de la v0.9.2 préservée : dist/release-backups/
2026-11-15-before-retiring-0.9.1/manifest.json,5entrées hashées ; pas encore supprimé
à cette note. Les tags historiques seront conservés. Nouveau rejeu natif à suivre
avant publication des captures et du README.


Second rejeu natif run43699123993 sur5cca68a4c72f29096dfac0c514811591e043fd68 PASS :
8tests et tous les parcours ConPTY/GUI, y compris état stopped strict et captures.
Rapports téléchargés dist/windows-probe-validation/43699123993 ; deux PNG natifs
copiés et inspectés visuellement dans docs/screenshots/windows-server2022-{preview,
terminal}.png, hashes dans docs/validation/windows-probe.json. Capture GTK de cette
seule fenêtre, sans le bureau du runner, marqueur fixe et aucun serveur réel.
Simulations GTK Linux refaites avec paramètres de police1.25 et2 : smoke/capture
PASS (dist/windows-layout-lab/result.json). Ces paramètres ne prouvent pas le DPI
physique effectif ni Windows11 ; aucune certification Windows11 revendiquée.
README anglais actualisé avec état réel et captures natives ; l’ancien titre
«Windows/RDP settings» précisait mal l’OS : renommé «RDP settings (Linux client)».

Release v0.9.1 supprimée sur GitHub après sauvegarde/hash vérifiés. Les3anciens
artefacts locaux0.9.1 archivés dans dist/release-backups/2026-11-15-before-retiring-
0.9.1/local-artifacts/. v0.9.2 conservée ; pas de nouvelle release/MSI prétendue.
Preuves de nettoyage cleanup-result.json et manifest.json dans ce même backup.
Les tags historiques sont conservés, aucun force-push ni suppression source.

Reste du portage complet : WIN-02/03 frontière OS/profils/stockage ACL/coffre,
WIN-04 SSH/SFTP natifs, WIN-05 mstsc/redirections, UI complète et MSI/WinGet.
WIN-01 reste PARTIAL pour Windows11 et qualification IME/polices/plein écran/endurance.
Les deux modifications Linux antérieures src/sftp.rs et scripts/smoke-connected.py
restent locales non committées, pour ne pas publier une validation GUI non atteinte.

Publication finale : branche Windows et main poussées sans force ; contenu code/
README/captures publié dans45785b7 (code natif validé5cca68a). Vérification GitHub
par SHA de blob pour README et les2captures : identique au local ; main distante
égale au HEAD local après push. v0.9.2 : même ID et mêmes noms/tailles/digests des
4assets avant/après nettoyage ; tag v0.9.1 toujours présent. Aucune nouvelle release
ou paquet Windows créé. Les adaptations WIN-02/03/04/05/07 restent réellement TODO.


## 2026-11-15 — campagne15 vérifications /10 améliorations en cours

Départ ae39b92, modifications SFTP/pilote GUI antérieures conservées. Cinq cibles
Linux : permissions d’édition, nettoyage des temporaires en échec, sérialisation
métadonnées de file, sélection GTK limitée au dialogue, compteur réel du listing.
Cinq Windows : refus resize après arrêt, lecture des modes sans cloner l’écran,
exclusion entre diagnostic et session live, erreurs clipboard visibles, boutons
adaptatifs/scroll vertical. Tests locaux Rust/Clippy passent ; rejeu Linux bloque
encore sur Move, instrumentation nécessaire avant de revendiquer sa correction.
Rejeu Windows Server2022 préparé sur branche debug/linux-windows-15, avec contrôle
natif d’une fenêtre étroite et boutons dans les limites de la fenêtre. Ne pas
confondre ces essais avec une qualification Windows11 ni un port complet.


Campagne debug15 : Windows natif a79985eb385dead5af1706dc5d816d125b31674f,
run43700777708 PASS. Huit tests et ConPTY CLI/GUI ; nouvelle fenêtre540px et contrôle
exclusion diagnostic/live, restauration après arrêt vérifiés. Rapports téléchargés
dans dist/windows-probe-validation/43700777708/. Windows11 toujours non disponible.

Linux :55tests automatiques PASS,2ignorés (focus GTK et nouveau test SFTP réseau).
Les2ignorés exécutés explicitement : focus sous fatal-warnings PASS ; fixture
`python3 scripts/test-ssh-sftp-local.py --gui target/debug/rustremote --rust-editor-only`
PASS, vraie Connection Rust :0755 préservé, échec write injecté, original intact,
aucun temporaire distant résiduel. Profil/assertion uniquement127.0.0.1, racine
server-data temporaire. Nouvelle injection dans Handle de la fixture locale.

Dix améliorations et15points vérifiés listés dans docs/VALIDATION-DEBUG15-2026-11-15.md.
L1permissions, L2temporaire en échec, L3admission mutation file max1, L4sélecteur
GTK scope/action native/éléments visibles, L5compteur accessible+contraste ;
W1resize après arrêt, W2modes sans cloner écran, W3exclusion diagnostic/live,
W4erreurs clipboard visibles, W5FlowBox/scroll et fenêtre étroite.

IMPORTANT : pas de résultat GUI Linux complet. Rejeu atteint CRUD/dossiers/DND,
SSH, compteur et envoi graphique SFTP puis bloque sur clic physique dossier.
Hypothèses de coordonnées/ombres/SCREEN/gestes capture non confirmées, essais
retirés ; SCREEN a même renvoyé des coordonnées0,0 sur l’hôte. Garde les gestes
produit existants. Sélecteur Move résolu via action AT-SPI au lieu du clic physique.
Flag SSH/SFTP désormais appliqué à l’étape de découverte aussi ; menu contextuel
Apple non requalifié dans cette campagne. Ne pas masquer l’échec du rejeu complet
par le PASS backend. Aucun défaut de protocole observé ; cause du clic pas établie.
Journaux /tmp/rustremote-debug15-{linux-tests,probe-tests,focus,editor,gui}.log.
Les fichiers *-block.log conservent certains échecs de diagnostic.
Pas de preuve d’absence de fuite mémoire, pas de périphériques/AD ni KDE qualifiés.
Pas de nouvelle release/AppImage, pas de serveur réel contacté. Étape suivante :
isoler le clic SFTP natif avec géométrie fiable/GTK portable, puis finir WIN-02/03.


RÉSULTAT FINAL DU REJEU GUI SSH/SFTP : PASS (résout le blocage décrit ci-dessus).
Commande : GDK_BACKEND=x11 GTK_THEME=Adwaita RUSTREMOTE_TEST_SFTP_POINTER_OFFSET=40
RUSTREMOTE_GTK_FATAL_WARNINGS=1 RUSTREMOTE_ENGLISH_GUI=1 RUSTREMOTE_SSH_SFTP_ONLY=1
python3 scripts/test-ssh-sftp-local.py --gui target/debug/rustremote.
Calage40px limité au pilote Xvfb, mesuré par comparaison à la capture, défaut0,
borne±128 ; aucun offset/contournement dans le produit. Gestes capture expérimentaux
retirés. Le helper privilégie les éléments SHOWING et conserve le nœud dont l'action
est valide ; l'ancienne seconde sélection pouvait remplacer le bouton par un label
avec action copy seule, d'où StopIteration sur l'expander des limites SFTP.

Log final /tmp/rustremote-debug15-gui-calibrated.log : success true pour CRUD/DND,
menus Affichage, outil système/empreinte, SFTP compteur accessible, upload/download
multiples, navigation single-click répétée5fois locale/distante sans gel, filtre,
DND fichier, édition/0755, file persistée puis reprise manuelle, échec injecté sans
altération original ni temporaire, limites sauvegardées et français après restart.
Fixture success/services_stopped true ; aucune commande shell serveur (réponses
simulées, protocole réel). Menu de découverte Apple volontairement hors scope.

Nouveau test Rust de collision exclusive ajouté puis rejoué : PASS, ne supprime
ni ne remplace le fichier existant. Focus GTK explicite PASS aussi. Rapport final
15contrôles/10améliorations actualisé ; il décrit les limites Windows11/protocoles,
ACL/xattrs/propriétaire, erreurs clipboard non injectées et endurance non qualifiée.
Pas de nouvelle AppImage/release. Prochaine tâche : migration des files de profil
et frontière OS/stockage Windows WIN-02/03, puis SSH/SFTP natifs Windows.


## Port Windows — profils natifs, en cours (2026-11-15)
Extraction des modèles et dossiers dans crates/core, réexportés sans réécriture
pour Linux. Import/export bornés, export sans références de secrets. Validation
des chemins natifs avant utilisation. Nouveau stockage Windows : LocalAppData,
ACL utilisateur/SYSTEM, verrou exclusif, remplacement avec sauvegarde, DPAPI
facultatif. Credential Manager lié au compte/hôte/domaine/config SSH.
Tests Linux workspace et modèles portables PASS ; nouveaux appels Win32 encore
à compiler et qualifier par CI Server2022 et Windows11 ARM (x64 émulé).
Aucun MSI ni protocole Windows complet revendiqué. Branche dédiée de validation.

CI b9ad193 run43726514421 : Server2022 build, 6 modèles, 8 tests prototype,
WINDOWS_STORAGE_OK et WINDOWS_CREDENTIALS_OK PASS, ConPTY/live CLI PASS.
Smoke GTK initial PASS ; smoke live FAIL timeout phase2 (resize). Ajout diagnostics
non sensibles dimensions/capture et conservation artefacts même à l’échec.
Windows11 ARM encore en cours ; ne pas déclarer qualification complète.
Linux après extraction : fmt/check/clippy PASS ; 60 tests PASS,2ignored ;
rejeu GUI SSH/SFTP intégral PASS /tmp/rustremote-windows-core-linux-gui.log.
Test ciblé supplémentaire de liaison des secrets aux paramètres SSH PASS.

Second passage b1db964 run43727041286 : Server2022 entièrement PASS,7 modèles,
8 tests prototype, stockage/coffre/ConPTY, smoke initial et live GUI. Capture
locale dist/windows-probe-validation/43727041286/windows-2022/terminal-live.png
vérifiée visuellement (540px, boutons visibles, texte UTF8 réel). Échec resize
intermittent précédent non expliqué : instrumentation conservée, pas de fix inventé.
Premier run Windows11ARM : stockage/coffre/CLI/smoke initial PASS, même timeout
resize phase2 ; second passage encore en cours. Ajout intégration coffre/profil
persisté plain+DPAPI et preuve OS/architecture ; thème sombre GTK4.20+ sans appel
déprécié, fallback GTK ancien. Smoke local GTK fatal-warnings PASS pour ce thème.

Diagnostic Windows11ARM b1db964 : échec reproduit, fenêtre760x600 et grille14x84
inchangées après set_default_size(540,680). Capture terminal-failure.png conservée
sous dist/windows-probe-validation/43727041286/windows-11-arm/. Ce n’est pas une
preuve de blocage ConPTY. Pilote remplacé par SetWindowPos sur le HWND portant le
titre du prototype et appartenant au PID courant, dimensions client mesurées,
bornes et propriété vérifiées. Attend encore réellement grille et largeur540px ;
aucun contournement des assertions. Code réservé au smoke, aucune autre fenêtre.

## Résultat final WIN-02/03 backend — 2026-11-15
Source10de7c6576414ee826eff3705feedfeed48dc668, run43728388282 SUCCESS :
https://github.com/aurelson101/rustremote/actions/runs/43728388282
Server2022 Datacenter10.0.20348 X64 ET Windows11 Enterprise10.0.26200 ARM64
(binaire GNU x64 émulé) : 7 tests modèles,8 tests prototype, CLI ConPTY/live,
WINDOWS_STORAGE_OK, WINDOWS_CREDENTIALS_OK avec persistance profil plain/DPAPI,
GUI_SMOKE_OK et GUI_LIVE_OK PASS. Pas de Gtk-WARNING du thème dans ces logs.
Captures propres fenêtres inspectées visuellement ; artefacts téléchargés dans
 dist/windows-probe-validation/43728388282/{windows-2022,windows-11-arm}/.
Resize natif résout le blocage du pilote observé avec la taille par défaut GTK ;
aucune assertion supprimée. Une seule réussite de cette version par OS : ce n’est
pas une qualification d’endurance ni un correctif GTK prouvé en amont.
Run43727799897 annulé volontairement pour remplacer le pilote sans gaspiller CI.
Branche windows/native-profile-storage publiée ; aucune release/MSI créée.
WIN-02/03 restent PARTIAL : bibliothèque et backends testés mais pas encore reliés
à un gestionnaire de profils Windows. Prochaine tâche : GUI Windows de création,
modification, dossiers et import/export avec sauvegarde hors thread GTK, puis
SSH/askpass/agent/known_hosts, SFTP portable, mstsc et MSI. Ne pas annoncer ces
protocoles Windows livrés, ni Windows11 x64 matériel/AD/clipboard RDP qualifiés.

Vérifications finales Linux après dernier test commun : fmt/check/clippy PASS ;
cargo test --workspace PASS (61 réussis,2 ignorés explicitement). Log final
/tmp/rustremote-windows-core-final-tests.log. Rejeu GUI SSH/SFTP PASS indiqué
ci-dessus ; aucun serveur réel ni équipement contacté.

## Intégration Windows profils — en cours (2026-11-15)
Ajout profile_service.rs : mutations transactionnelles, nouvelle référence de coffre
avant sauvegarde, rollback si échec, nettoyage ancien secret après commit, référence
invalidée après changement identité/config SSH. Erreur de nettoyage distincte de
l’échec de sauvegarde. Import2Mio retire les références ; export exclusif sans secrets.
Ajout profile_ui.rs : onglets connexions/profil/dossiers, création/modification SSH
et RDP avec domaine, fichiers SSH sélectionnables, mot de passe/coffre, favoris,
création de sous-dossiers, renommage/déplacement et suppression vide, import/export,
DPAPI opt-in. I/O sur worker, opération unique, focus libéré avant désactivation,
fermeture refusée pendant une écriture, fenêtre unique réutilisée.
Tests locaux :4 tests service PASS, Clippy prototype tous targets PASS ; GUI sous
Xvfb avec fatal-warnings PASS (backend simulé Linux, pas de prétention DPAPI Linux).
Parcours : création2protocoles, modification, rétention puis invalidation des creds,
dossiers descendants, refus import doublons, import renommé/export, cleanup. Capture
profil listée et inspectée. Échecs du pilote corrigés : doublons attendus par merge,
snapshot après changement onglet attend désormais un nouveau frame GTK.
Workflow natif étendu avec --smoke-profiles-ui, laboratoire temporaire Windows réel
ACL/DPAPI/Credential Manager, sans profil utilisateur ni serveur réel. Pas encore
rejoué nativement pour cet incrément ; SSH/SFTP/RDP transport et MSI restent ouverts.

CI GUI profils source0340f22 run43730847748 : Server2022 PASS,7 modèles,
12 tests prototype/service, ConPTY et GUI profils avec vrai coffre/DPAPI. Captures
listes/formulaire téléchargées dans dist/windows-probe-validation/43730847748/windows-2022/.
Formulaire inspecté : footer Enregistrer déplacé hors défilement ; port/mot de
passe placés avant les options SSH, champs chemins étendus. Assertion GUI ajoutée
sur bouton Enregistrer visible dans la fenêtre, validation locale fatal-warnings
PASS. Test final refuse aussi une alerte de nettoyage du coffre. Nouvelle variante
à requalifier Windows ; ARM64 du premier passage encore en cours.

## Intégration GUI profils Windows validée — 2026-11-15
Source26702dc, CI43731588185 SUCCESS :
https://github.com/aurelson101/rustremote/actions/runs/43731588185
Server2022 x64 et Windows11 Enterprise ARM64 (binaire x64 émulé) :7 tests communs,
12 tests prototype/service, stockage/coffre, ConPTY et GUI classiques PASS ; nouveau
--smoke-profiles-ui avec G_DEBUG=fatal-warnings PASS sur les deux OS. Captures
profiles.png et profiles-form.png téléchargées sous dist/windows-probe-validation/
43731588185/{windows-2022,windows-11-arm}/ et inspectées : mot de passe/port/domaine
visibles, bouton Save connection fixé hors défilement. Aucune donnée personnelle
capturée, aucun profil utilisateur ni serveur réel modifié. Les références de test
sont créées dans le coffre Windows puis retirées par la transaction/le laboratoire.

Tests Linux :fmt/check/clippy workspace PASS ;61tests PASS,2ignored. Prototype :
Clippy tous targets PASS,12tests PASS. GUI locale avec backend simulé et avertissements
GTK applicatifs bloquants PASS. Logs /tmp/rustremote-profiles-{linux-workspace,probe-tests}.log
et /tmp/rustremote-windows-profile-final-gui.log. Les dialogues natifs de sélection
de fichiers et le clic physique Windows ne sont pas pilotés ; le parcours injecte
les actions GTK et teste les mêmes fonctions import/export sur fichiers de labo.

Fichiers :profile_ui.rs,profile_service.rs,main.rs du prototype,workflow Windows,
README prototype,ROADMAP et MEMORY. Pas de nouvelle dépendance. Transaction garde
l’ancien secret si sauvegarde échoue ; si nettoyage échoue après commit, sauvegarde
confirmée avec alerte (test injecté). Dossiers logiques seulement, pas de suppression
d’objets distants. Pas de MSI/release/connexion distante Windows prétendu livré.

Prochaine tâche :WIN-04, relier ces profils au terminal SSH Windows via ConPTY,
known_hosts strict/agent/askpass Windows, puis port SFTP. Distinguer chemins distants
POSIX des chemins Windows : inclure naïvement src/sftp.rs serait incorrect (join
Windows, renameat2, O_NOFOLLOW et ssh_route Unix). RDP mstsc et MSI ensuite.
Branche windows/native-profile-storage publiée ; sources Linux fonctionnelles conservées.

## Nettoyage des tags Linux — 2026-11-15
Demande explicite utilisateur : sept tags GitHub v0.5.0,v0.6.0,v0.7.0,
v0.8.0,v0.8.1,v0.9.0,v0.9.1 supprimés atomiquement avec contrôle des SHA.
Quatre anciens tags locaux supprimés ; v0.9.2 présent localement et sur GitHub.
Une seule release existait déjà : v0.9.2, conservée avec ses quatre assets et
métadonnées inchangés (comparaison exacte API avant/après). Aucun code modifié.
Sauvegarde Git bundle complète vérifiée + manifest/result dans
dist/release-backups/20261115T163930Z-retired-linux-tags/.
Vérifications Git/API réussies ; aucun test Cargo requis pour cette opération.
Prochaine tâche Windows inchangée : SSH/SFTP natifs, puis RDP et MSI.

## WIN-04 SSH Windows et Apple — en cours (2026-11-16)
Bouton Connect selected relié aux profils SSH (MacOs inclus) et à ConPTY existant.
Transport local conservé. SSH sans shell intermédiaire, argv Windows quotés,
known_hosts strict, forwardings/ProxyCommand/LocalCommand désactivés, pas de
Match exec via config implicite (-F none ; config personnalisée refusée explicitement).
Askpass Windows : profil/référence seuls dans environnement privé du processus,
secret lu dans Credential Manager et transmis sur stdout du helper OpenSSH ;
refus de confirmation d’hôte/agent et des prompts non prévus. Clé protégée : secret
traité comme passphrase, sans fallback password vers le serveur. Aucun secret argv.
Client officiel OpenSSH10.4p1-Preview épinglé/hash vérifié en laboratoire CI,
sinon client système ; runtime pas redistribué dans les artefacts de diagnostic.
Deux tests de politique/quoting (Apple inclus) PASS ;14tests prototype PASS,
Clippy Linux prototype PASS. Fixture Paramiko locale vérifiée : vrai protocole,
password, UTF8, PTY et resize, sans compte/shell système ni serveur réel.
Natif Windows encore à compiler/exécuter. Nouveau labo CI mot de passe et clé
chiffrée Unicode/espaces, refus mauvais secret et clé d’hôte inconnue/modifiée.
Apple désigne ici un profil SSH simulé : ne pas prétendre un Mac/ARD réel qualifié.
SFTP, RDP mstsc, VNC/Apple graphique et MSI restent ouverts.

## Ancienne alerte GNOME Portal — 2026-11-16
Rapports SIGABRT datés15nov08:24:05/10, antérieurs au démarrage actuel. Portails
réels actifs depuis06:34, FileChooser.version4 et ScreenCast.version5 répondent.
Aucun nouveau crash observé. Cause historique non établie ; corrélation temporelle
avec ancien laboratoire D-Bus/Xvfb, pas de preuve d’une panne GNOME actuelle.
Deux rapports existants archivés réversiblement hors dépôt sous
~/.local/state/rustremote-diagnostics/2026-11-16-portal-reports-wqrrdejt/,
dossier0700/fichiers0600. Aucun contenu de rapport/environnement/core publié.
Ni sudo, ni paquet modifié, ni GNOME redémarré, ni signalements désactivés.

scripts/smoke-connected.py : configuration portail GTK dans le XDG_CONFIG_HOME
éphémère uniquement, XDG_CURRENT_DESKTOP=RustRemoteLab, environnement d’activation
D-Bus synchronisé. G_DEBUG vide pour les services de laboratoire ; warnings de
l’application restent bloquants via RUSTREMOTE_GTK_FATAL_WARNINGS. Refus d’un
répertoire de config non temporaire. Configuration personnelle inchangée.
Rejeu GUI SSH/SFTP complet PASS, success/services_stopped true dans
/tmp/rustremote-portal-isolation-validation.log ; aucun nouveau rapport portal.
Windows SSH toujours en debug : client natif quitte255 sans sortie ; préflight
BatchMode lui aussi silencieux avec environnement minimal. Ne pas annoncer corrigé.
Prochaine tâche : identifier l’initialisation native OpenSSH puis finaliser WIN-04.

WIN-04 cause de démarrage trouvée : préflight43817036780 client-startup.json
(binaire officiel10.4, avant MSYS2). -V : environnement complet exit0 ; minimal
exit255 sans stdout/stderr ; ajout PROGRAMDATA+ALLUSERSPROFILE exit0 ; ajout des
seuls USERNAME/USERDOMAIN reste255. Restauration de ces2variables infrastructure
non secrètes dans le lanceur. Pas de suppression de STARTF_USESTDHANDLES, ni de
modification du contrôle known_hosts pour masquer l’échec. Labo natif à rejouer.

## WIN-04 SSH Windows/Apple — preuve finale 2026-11-16
Source6de7344, run43822234477 SUCCESS :
https://github.com/aurelson101/rustremote/actions/runs/43822234477
Server2022 x64 et Windows11 ARM64 (binaire x64 émulé) :7tests core,14tests prototype,
stockage/coffre, ConPTY local et GUI existantes PASS. SSH loopback réel PASS pour
password du coffre via askpass, clé RSA chiffrée dans chemin Unicode/espaces,
UTF8/PTY/window-change et annulation ; mauvais mot de passe refusé. Hôte inconnu
et clé modifiée : zéro tentative d’authentification sur le serveur de laboratoire.
Paramiko5.1.0, aucun compte système ni shell réel. Profile MacOs simulé, pas de Mac
physique ni ARD/VNC qualifié. Artefacts téléchargés dans
 dist/windows-probe-validation/43822234477/{windows-2022,windows-11-arm}/.

Bugs identifiés/corrigés : environnement minimal omettait PROGRAMDATA et
ALLUSERSPROFILE ; OpenSSH quittait255 sans sortie même sur -V. Comparaison full/
minimal/programdata prouvée dans client-startup.json run43817036780, puis correction
sans copie de secrets d’environnement. Sur Win11, icacls conservait une ACE explicite
OWNER RIGHTS ajoutée par MSYS2 ; DACL de la clé générée entièrement remplacée et
vérifiée. PowerShell absent du PATH MSYS2 puis ancien PS lent sous ARM : usage du
chemin absolu de PowerShell natif fourni par le runner. Ne jamais appliquer cette
routine automatiquement aux clés utilisateur ; elle concerne uniquement la fixture.
Run43816732378 échoué sur dossier diagnostic déplacé trop tôt, mkdir corrigé.
Runs intermédiaires annulés quand remplacés ; aucun échec final masqué.

Lanceur : ssh_launch.rs (argv/quotage/politique), win_ssh.rs (environnement/askpass/
labo), conpty.rs/live.rs/live_ui.rs et bouton Connect selected dans profile_ui.rs.
Nouveau preset New Apple SSH explicite ; modèle MacOs conservé. Aucun secret argv/
environnement/log ; environnement contient seulement métadonnées/référence coffre.
UserKnownHosts strict, -F none, pas de ProxyCommand/LocalCommand/forwardings.
Config personnalisée refusée clairement ; clé sélectionnée interdit fallback password
pour ne pas envoyer une passphrase au serveur. Agent non qualifié. Fenêtres distantes
bornées à16. Authentification et I/O hors GTK ; job privé tue seulement sa descendance.

Linux :61 tests PASS,2ignored ; fmt/check/clippy PASS ; prototype14tests et Clippy
PASS. Rejeu SSH/SFTP GUI privé après isolation du portail GTK PASS (journal cité
ci-dessus). La qualification SSH Windows est CLI/transport ; connexion GUI câblée
mais souris physique, sélecteurs Windows, onboarding d’empreinte, agent, clavier/DPI
et endurance restent ouverts. Client CI officiel OpenSSH10.4 vérifié par SHA256,
non redistribué dans les artefacts. Pas de MSI ni nouvelle AppImage/release.

Prochaine tâche : SFTP Windows avec chemins POSIX distants distincts des chemins
locaux/UNC et anti-reparse ; puis mstsc, Apple/VNC avec tunnel et MSI. WIN-04 reste
PARTIAL. Ne pas annoncer le portage Windows complet.

## WIN-04 SFTP partagé — en cours 2026-11-16
Backend src/sftp.rs réutilisé dans le prototype Windows ; frontière locale
sftp_platform.rs (publication sans écrasement, fichiers privés Windows, refus
reparse/device/ADS), transport direct win_route.rs et lecture mémoire des clés
chiffrées avec validation ACL sans modifier les clés utilisateur. Laboratoire
natif sftp_lab.rs et serveur Paramiko confiné sftp-lab-server.py ; aucun serveur
réel. Fixture Python SSH/SFTP locale PASS ; Linux fmt/check/clippy et61tests PASS
(2ignored), Clippy prototype PASS. CI Windows à lancer : port non encore qualifié,
interface SFTP Windows et MSI encore ouverts.

## WIN-04 SFTP — transport natif et correction édition 2026-11-16
Commits682e1b9/26a0f35/50f36ee : backend partagé + navigateur worker dédié, deux
panneaux, navigation clic simple, upload/download dossiers/fichiers, édition,
mkdir/rename/delete confirmé, annulation, files/buffers bornés. Aucun I/O réseau
sur GTK ; fermeture sans join. Profile UI ouvre SFTP et boutons passent en FlowBox.

Cause réelle trouvée : ssh2::Sftp::rename émet SSH_FXP_RENAME v3, pas l’extension
POSIX ; l’ancien simulateur autorisait à tort le remplacement standard. Commit
0f8fdb0 ajoute sftp_replace.rs : canal SFTP séparé dans la session authentifiée,
version3 + posix-rename v1 exigées, framing64KiB, request-id/status validés, erreurs
serveur expurgées. Pas de fallback unlink-original. Fixture annonce explicitement
son extension et refuse rename standard sur destination existante ; test
permissions0755 + échec d’écriture et GUI Linux complète PASS. Le contrôle de
conflit reste best-effort (pas de verrou transactionnel distant).

Run43830077411/source70b7ba6 : tous les scénarios SFTP CLI PASS sur Server2022
(password, clé chiffrée Unicode, mauvais password, hôte inconnu/modifié avec zéro
auth). Rapport local dist/windows-probe-validation/43830077411/windows-2022/.
GUI upload/download binaire, édition + suppression terminent ; run FAIL seulement
Empty GTK snapshot. Gtk-CRITICAL Windows IME vu run43829485661 : corrigé en
retirant le focus du dialogue avant enregistrement/fermeture (aucune désactivation
d’IME ni des warnings). Run43830077411 avec fatal-warnings n’a plus ce critical.
083742f avait une variable capture_frame manquante, immédiatement corrigée
cf0ce0d après Clippy ; run obsolète43850660606 annulé.

Run43850695265 sourcecf0ce0d Server2022 en cours pour garde frame_clock avant
capture. Les runs précédents échoués ne sont pas des qualifications globales.
43829485661 annulé pendant ARM, remplacé après correction ; Win11 ARM SFTP à
rejouer ensuite. Linux fmt/check/clippy +63tests PASS/2ignored ; prototype21PASS/
1ignored +Clippy ; éditeur réseau ignored rejoué PASS. GUI Linux complète PASS
/tmp/rustremote-sftp-posix-edit-linux-regression.log ; prototype GUI Linux PASS
/tmp/rustremote-windows-sftp-gui-linux.log. Premier lancement manuel de ce dernier
avait oublié l’isolation des portails et timeout ; replays avec HOME/XDG/D-Bus
privés et portail GTK, warnings applicatifs bloquants. Ne pas copier G_DEBUG
fatal-warnings dans les services activés D-Bus.

CI pkg-config libssh2 MSYS2 pour éviter static ssl absent ; aucune redistribution
runtime. Alertes de sécurité libssh2 système à revoir/mettre à jour avant MSI.
Restent : qualification graphique Windows finale/ARM, SFTP GUI limites/reprise/
queue/drag-and-drop, mstsc, Apple VNC/tunnel, MSI. Aucun binaire Windows publié.

Complément : déconnexion SFTP rend l’annulation définitive pour le navigateur,
désactive les contrôles et réveille le worker au repos ; elle ne peut plus être
réinitialisée par une nouvelle action. Quota global16workers, y compris connexions
en cours de fermeture/résolution DNS, libéré par RAII ; aucune attente join GTK.
Snapshot attend désormais une frame peinte (même méthode que profile_ui).

Reprise finale : source194dc84 poussée ; qualification finale demandée sur les
deux runners : https://github.com/aurelson101/rustremote/actions/runs/43851363955
État vérifié : queued, aucun job alloué. Ne pas annoncer le résultat futur.
Le runcf0ce0d43850695265 était également queued ; tentative d’annulation renvoie
« completed » mais lectures API restent queued (état distant incohérent).
Prototype GUI Linux source194dc84 PASS après stop définitif/quota16workers et
capture d’une frame, log/tmp/rustremote-windows-sftp-gui-linux.log.
Avant MSI : attendre/inspecter43851363955, télécharger artefacts et confirmer
SFTP GUI fatal-warnings +captures ; Server2022 transport seul déjà prouvé, puis
implémenter mstsc, Apple/VNC et intégrer le produit. Aucun commit de release/tag.

## WIN-05 — incrément RDP mstsc (2026-11-16)
rdp.rs construit une configuration strictement validée, refuse simulation/pin
SHA256 non applicable et clipboard texte seul (mstsc ne garantit pas cette
séparation). UTF16 BOM/ACL actuelle privée, exécutable GetSystemDirectoryW/mstsc,
aucun shell/password argv/env/fichier, aucun credential TERMSRV écrasé. Secret
profil PAS réutilisé automatiquement : prompt Windows explicite. Worker garde
le fichier jusqu’à fermeture du contrôleur (mstsc peut broker vers autreprocess),
annulation avant lancement et kill seulement du processus possédé. Il faut
fermer le client natif pour déconnecter une session brokerisée ; ne pas prétendre
contrôle de toutes les sessions mstsc. Aucun serveur contacté par l’agent.

rdp_ui.rs ajoute options persistées (taille/auto/scaling/fullscreen/multimon/IDs/
audio/micro/printers/clipboard), contrôles dans scroll et boutons fixes, focus
retiré avant sauvegarde/fermeture. Bouton RDP options dans profile_ui et Connect
selected dispatch RDP/SSH. Test GUI profil phases50/51 modifie moniteurs0,1/audio/
imprimantes/clipboard puis vérifie modèle et export/import. PASS sous Xvfb/D-Bus/
HOME/XDG privés +portalGTK, journal/tmp/rustremote-rdp-options-ui.log. Deux tests
rdp::tests PASS, prototype23PASS/1ignored, root63PASS/2ignored, fmt/check/clippy
PASS. Pas de test de session Windows, clipboard, AD, son/impression/multimon réel.

CI --self-test-rdp vérifie client système présent et fichier privé UTF16/ACL/
cleanup SANS lancer mstsc ni réseau. Source précédente194dc84 run43851363955
toujours queued sansjobs lors de reprise. Aucun résultat natif inventé.
Référence paramètres : https://learn.microsoft.com/en-us/azure/virtual-desktop/rdp-properties
Prochaine étape : qualification native SFTP/RDP config, puis intégration sûre
du password RDP et labo RDP ; Apple/VNC/tunnel et MSI ensuite, pas de paquet
non fonctionnel à publier pour masquer les limites.

## Preuve native finale SSH/SFTP/RDP-config — bcfcff1
Run43852937335 SUCCESS sur Server2022 x64 ET Windows11 ARM64 (binaire x64 émulé) :
https://github.com/aurelson101/rustremote/actions/runs/43852937335
7tests core +21tests prototype, stockage/coffre/ConPTY/SSH PASS ;5scénarios SFTP
CLI PASS +GUI navigation locale/distante, upload/download dossiers Unicode et
fichier binaire, édition/sauvegarde, suppression confirmée et déconnexion
définitive PASS avec fatal-warnings. Snapshot valide après frame_clock ; plus
de critical IME ni Empty GTK snapshot. Configuration RDP client système présent,
ACL/UTF16/privateFile/cleanup PASS sans réseau ; options RDP GUI persistées via
phases50/51 puis import/export PASS. AUCUNE session RDP, clipboard RDP ou Mac
physique qualifiés par ces tests. Ne pas confondre ce périmètre avec MVP achevé.
Artefacts téléchargés dans dist/windows-probe-validation/43852937335/
{windows-2022,windows-11-arm}, JSON résultat vérifié pour SSH/SFTP/GUI et PNG
Server2022 inspecté. Prochaine étape RDP : credential depuis profil et labo de
session isolé, puis Apple/VNC/tunnel Windows et packaging/runtime/MSI.

## WIN-05 mot de passe du profil — préparation en cours
rdp.rs lit le secret via Credential Manager avec scope existant (compte/domaine/
hôte/port). UTF16LE protégé DPAPI current-user, password51 hex dans fichier .rdp
éphémère privé seulement ; aucune écriture TERMSRV ni mot de passe argv/env/log.
Sans référence : prompt natif ; référence manquante/mauvais scope : refus explicite.
Nettoyage normal par TempDir ; crash peut laisser un fichier chiffré/ACL privée,
ce n’est pas une garantie d’effacement physique. Politiques Windows peuvent
forcer un prompt. WinStorage::crypt devient pub(crate), réutilisation du DPAPI
existant sans nouveau crypto ni dépendance.
CLI --self-test-rdp étendu : coffre réel pour secret aléatoire Unicode/emoji,
ACL, absence du plaintext UTF16 dans fichier, DPAPI roundtrip/tamper, mauvais
compte/domaine/port et référence manquante, cleanup ; aucun processus RDP ni
réseau. Clippy prototype Linux PASS ; qualification Windows à lancer.

Qualification supplémentaire préparée : mstsc /edit charge le fichier privé avec
password51, contrôle Win32 limité au PID lancé et aux contrôles de nom d’hôte
(non password), messages bornés ; aucun texte natif capturé/loggé. Garde socket
127.0.0.1 refuse toute tentative de connexion pendant ce test. Processus possédé
fermé par RAII. Valide le format/chargement natif, PAS l’authentification RDP.

Preuve DPAPI password source106120e : run43859093575 SUCCESS Server2022 x64 +
Win11 ARM64/x64 émulé ; tous scénarios coffre/protection/tamper/Unicode/scope/
absenceplaintext/ACL/cleanup PASS, régressions SSH/SFTP/GUI PASS. Artefact
Server2022 téléchargé dist/windows-probe-validation/43859093575/windows-2022/.
Run43859823574 source83ec74e en attente pour mstsc /edit natif, garde127.0.0.1,
validation champordinateur parmessagesWin32 bornés (pas de clavier simulé/secret
saisi/texte loggé). Le contrôleur affiche désormais hôte/port/compte/domaine
avant Launch. Root63tests/2ignored et prototype23tests/1ignored PASS,
fmt/check/clippy PASS côtéLinux. Ne pas annoncer une session RDP/authentification
réussie tant que seul le fichier et son éditeur sont testés.

## Qualification native /edit et nouveau labo NLA
Sourceeb42642 : Server2022 run43860943978 SUCCESS ; Win11ARM/x64émulé
run43861826692 SUCCESS. mstsc /edit charge le fichier chiffré, contrôle du bon
champ ordinateur/PID et zéro tentative TCP sur garde loopback. Ce n’est toujours
pas un login RDP. Artefact Server2022 dans dist/windows-probe-validation/
43860943978/windows-2022/.

En cours : scripts/test-rdp-nla-local.py +rdp::nla_lab, compte fictif fixe
RRTEST/rr-lab, IPv4loopback et état privé borné, production launcher utilisé avec
secret du coffre. Simulateur X224/TLS1.2/CredSSPv6/NTLMv2 seulement, aucun bureau
ni compte système Windows. pyspnego0.12.4 MIT, wheel SHA256 épinglé téléchargé
dans TemporaryDirectory (pas de dépendance runtime applicative). Validation
purement locale Python PASS : compte +passwordUnicode transmis, aucune mutation
du trousseau/certstore de ce poste Linux.

Test natif autorisé uniquement sur runner GitHubWindows éphémère : public CA de
test unique ajouté au Root CurrentUser, aucun certificat machine modifié, suppression
exacte par empreinte contrôlée en finally, conservation des autres certs. Clé TLS
et hash NTLM fictifs dans dossier privé ; aucun token ou password loggé. Aucun
OS account/TermService/firewall modifié. Certificat expirant2h, runner jetable ;
ne pas exécuter ce mode sur un poste personnel. pyspnego n’assure pas le framing
TCP des flights TLS : pré-handshake OpenSSL BIO existant par records bornés,
pas d’attente arbitraire ni crypto maison ; test fixture reproduit PASS.
Erreur initiale Python TypeError(cipherNone) avec records isolés dans step, corrigée
par ce pré-handshake ; SyntaxError concatPS corrigée avant commit. Résultat
natif NLA à obtenir, ne pas qualifier password mstsc réel par seuleDPAPI.

Labo NLA run43866535989 échoué AVANT exécution : inférence du type Result de la
fermeture pollState ambiguë sous cfgWindows (pas vue parClippy Linux). Annotation
Result<(),String> ajoutée. Aucun certificat ajouté dans ce run (build échoué).
Avertissement Rust1.100 fetch_update déprécié : quota SFTP maintenant en boucle
compare_exchange_weak, compatible Rust local et Windows, même limite16.
Journal NLA enrichi en phases/exitcode et compteurs seulement ; aucun texte de
fenêtre ni token/password. Fixture Python TLS/CredSSP toujours PASS après patch.

NLA run43867807402 : buildWindows corrigé PASS ; arrêt au bootstrap pyspnego
qui exige sspilib sur Windows même si le serveur force NTLM pur. Dépendance
MSYS2 signée python-sspilib ajoutée au runner uniquement, version dans le rapport
environment. Aucune autorité de test ajoutée dans cet échec (import avantmain).
Le test ne constitue pas encore une preuve de login.

NLA run43868647701 : dépendance/compilation PASS ; TimeoutExpired pendant setup
Windows avantcréation du peer (pas encore d’authentification). Import .NET du
Root CurrentUser potentiellement interactif : remplacement par certutil -user
-f sur certificat fixture uniquement, précheck absence +empreinte et postcheck
exact. Aucun passage au LocalMachine, aucune politique affaiblie. Phases setup
loggées pour attribuer tout nouvel échec, sortie certutil capturée non publiée.

NLA run43870682362 : phase trust-add confirmée en timeout, avant peer/auth.
certutil CurrentUser déclenche aussi confirmation protégée. Le labo vérifie
maintenant la fenêtre du seul PID certutil lancé, sujet fixture exact +empreinte
SHA1 complète, avant action IDYES ; aucun prompt RDP/credential accepté. Refus si
identité non reconnue, aucune capture ni texte de fenêtre publié. Même garde
GITHUB_ACTIONS et compteCI jetable, CurrentUser seulement. Timeout reste bloquant.

NLA run43871943860 : setup certificat franchi (confirmation exacte fixture),
nettoyage du Root vérifié sans erreur. Échec authentification réel : client natif
exit0 après gardeaccept25s, aucune connexion TCP tentée. Ne pas annoncer que le
password51 fonctionne : codec/éditeur seuls étaient validés. Ajout diagnostic
UIA en lecture seule sur les seuls enfants mstsc du client laboratoire : flags
fenêtre/connect/password/error, pas de valeur éditable ni texte publié ; lecture
numérique de DisablePasswordSaving, sans modifier de politique.

Reprise : run43874095141 (c2503ee) FAIL avantTCP ; native_ui owned_client_count1,
ui_flags1, DisablePasswordSaving null. run43874979151 (496f066) reproduit : aucune
Static native, Button id0 uniquement. Aucun diagnostic ne prouve encore la cause ;
ne pas annoncer le passwordRDP fonctionnel. SyntaxWarning échappementPS corrigé
par rawstring. Extension diagnostic aux seuls popups liés aux fenêtres mstsc
possédées (GetLastActivePopup), aucun clic/texte/valeur de credential publié.
Timeout actor : kill+communicate sur le seul processus créé avant unwind, évite
Popen.__exit__ bloquant et permet finally de retirer le Root fixture.
Workflow : étape NLA continue-on-error avec id, puis garde finale always/outcome
failure =>exit1 ; SSH/SFTP/GUI restent exécutables sans masquer le défautRDP.
Python -Werror py_compile et diff --check PASS ; fixture TLS/CredSSP locale PASS
après ces changements (compte/password égalité, pas de certstore modifié).
Sourcecc974eb/run43875877350 Server2022 lancé pour qualifier cette garde et les
diagnostics. README/prototype/ROADMAP précisent l’échec connu. Aucun MSI/release.

Résultat43875877350/cc974eb : garde finale FAIL comme attendu (NLA timeout avant
TCP, mêmes flags ; suivi popup n’identifie aucun dialogue supplémentaire).
Toutes les autres étapes natives PASS : build/tests, stockage/coffre, RDP config
+mstsc /edit, ConPTY, SSH password/clé chiffrée/refus mauvaispassword/host inconnu
ou changé, SFTPCLI transferts/édition atomique/permissions, SFTPGUI navigation/
transfert/édition/delete, GTK startup/terminal/profils. Ne pas confondre conclusion
success de l’étape continue-on-error avec son outcome failure : garde finale
teste bien outcome et rend le workflow rouge. Root fixture nettoyé sans erreur.
Rapport local dist/windows-probe-validation/43875877350/windows-2022 ; logs
/tmp/rustremote-rdp-nla-eighth.log. Pas de rejouage Win11ARM de cette branche
en échec ; précédentes preuves restent listées plus haut.
Prochaine tâche WIN-05 : identifier pourquoi mstsc reste avant TCP (contexte
interactif/broker ou méthode d’auth native à établir), puis obtenir une vraie
preuve CredSSP avant qualification bureau/clipboard et MSI. Aucune cause non
observée déclarée corrigée, aucune politique Windows ni entrée TERMSRV modifiée.

## Reprise 2026-11-17 — avertissement initial mstsc
État initial propre, HEAD b7e2919 (diagnostic déjà en cours run44024683589).
Ce run puis44025566273/dda56b8 : avantTCP, fenêtre #32770 visible et shell RDP
caché. UIA flag64 = texte « RDP files » trouvé, contrairement aux précédents
tests qui ne regardaient que Text/Window et ignoraient les cases à cocher.
Microsoft documente depuis avril2026 un consentement initial puis une confirmation
du fichier avant connexion : https://learn.microsoft.com/en-us/windows-server/remote/remote-desktop-services/remotepc/understanding-security-warnings
Ne pas confondre ces dialogues avec un échec du password/CredSSP ; l’auth n’était
pas encore atteinte. Contrôleur UI clarifié : destination/partages à vérifier,
lancement ne signifie pas connexion/auth réussie.
Helper CI uniquement : ouvrir les fichiers RDP sur le compte jetable via titre+
label exact+case unique+OK ; puis seulement fichier du lab avec adresse127.0.0.1:
port exact, publisher inconnu attendu, aucune redirection cochée. Pas d’alerte TLS
ni de saisie d’identifiants automatisée, pas de politique modifiée, aucun TERMSRV.
run44026216672/5ac919a : aucun consentement trouvé (intro0/file0) ; sécurité
failclosed et garde finale rouge conservées. Correspondance accessibilité séparée
label/case + normalisation espaces/mnémoniques dans fbfbba1 ; run44026758091 lancé.
Tests locaux de cette reprise : fmt racine+prototype, check/clippy -Dwarnings
racine+prototype PASS ; workspace63 PASS/2ignored ; prototype23 PASS/1ignored.
Python -Werror py_compile PASS ; contrôle positifTLS/CredSSP local PASS après
ajout du helper (aucun certstore local modifié). État natif final à consigner.

Qualification complémentaire : run44028028814 captureintro PASS ; image inspectée
dans dist/windows-probe-validation/44028028814/windows-2022/rdp-intro.png : dialogue
normal, pas de défaut de rendu. run44028901395 a révélé une erreur du diagnostic
(.NET UIA2 n’expose pas LegacyIAccessiblePattern) : appel retiré dansf0d0a73.
run44029715778/f0d0a73 : traces d’accessibilité du seul intro connu ; OK est un
ControlType.Pane, AutomationId CommandButton_1, enabled=true, Invoke=false.
272787c utilise TDM_CLICK_BUTTON (WM_USER+102), message Win32 documenté, après
garde titre+label+caseOn+id exact ; run44030528233 confirme intro_confirmed1.
Le fichier atteint ensuite l’avertissement d’éditeur classique (Unknown publisher,
Connect présent), toujours sans TCP. Ne pas déclarer le password en échec : pas
encore de tentative réseau. Support legacy limité aux champs Publisher/Remote
computer, destination locale connue, aucune ressource cochée ; accès à une valeur
uniquement si ValuePattern.IsReadOnly et hors champ password, jamais journalisée.
Ne pas affirmer que le port est masqué : les noms de contrôles seuls n’exposaient
pas l’adresse ; sa représentation reste à établir. Fichier privé/modèle du lab
portent le port éphémère exact. Source068271f en qualification run44032363121.
45fc19c préserve PNG+trace intro même si l’action échoue ; test local isolé PASS
(mockPowerShell en échec, erreur propagée, preuves conservées, aucune API Windows).
Import initial du mock sans pyspnego échoué ; --fetch-deps du fixture résout sans
installation Python système. Tout nouvel état natif doit référencer son run/source.

Résultat final reprise : run44034020953/source824886b. Les deux consentements
PASS (intro1/file1). RDP negotiation true, handshake TLS terminé (phasecredssp),
puis ConnectionResetError ; credssp_complete/account_match/password_match false.
Ne pas conclure que le mot de passe est faux ou que la politique certificat
est validée : la cause du reset n’est pas établie. Le blocage AVANT TCP est levé.
Correction NativeConnect : GetWindowTextW exige CharSet.Unicode pour StringBuilder,
sinon libellé lu enANSI et refus du bouton. Les TaskDialog Pane sansInvoke utilisent
TDM_CLICK_BUTTON après guards exacts ; legacyConnect BM_CLICK sur IDOK au libellé
Connect vérifié. Clics postés pour ne pas attendre un callback modal. Erreurs
PowerShell : type+FullyQualifiedErrorId uniquement, pas de message/stack/secret.
Sourcefd8e401 avait introduit API LegacyIAccessible absente du wrapper.NET ;
retirée enf0d0a73 après échec run44028901395, preuvepréservée via45fc19c.
Tous les autres tests natifs de44034020953 PASS :28 unitaires (core7+probe21),
stockage/coffre, RDPconfig+éditeur, ConPTY, SSH/SFTP CLI+GUI, GTK et profils.
Garde finale échoue correctement sur outcome NLA malgré continue-on-error.
Artefacts : dist/windows-probe-validation/44034020953/windows-2022 ; journal
/tmp/rustremote-rdp-unicode-button.log. Capture intro inspectée dans artefacts
44028028814 ; trace des Pane sansInvoke dans44029715778, aucun champcredential.
README/prototype/SECURITY/ROADMAP alignés. Aucun MSI, release ou tag nouveau,
aucun rejouage Win11ARM de cette série. Prochaine tâche : compter/localiser les
échanges CredSSP et la validation serveur au point du reset, sans contourner
certificat/NLA, puis qualifier bureau/clipboard. Contrôle positif pyspnego local
réussi ; il ne prouve pas l’interopérabilité mstsc ni une session Windows réelle.

## Reprise CredSSP — 2026-11-17
Départ propre e6c97b9. Lecture ciblée des docs. Aucune entrée mémoire externe
CredSSP trouvée. Aucun serveur réel contacté, aucun secret ni compte système créé.
scripts/test-rdp-nla-local.py : compteurs TLS/records/réponses, étape/version
CredSSP, état NTLM/MIC, SpnegoError type+NTSTATUS seulement (CredSSP peut emballer
l’erreur en TSRequest au lieu de la propager immédiatement). Tout token et
message brut reste exclu. Dernière preuve mstsc : NTLM complete true, stage
Public key exchange, version6, MIC absent, puis ConnectionResetError.
Événements RDP lus pour PID mstsc exact+heure de lancement seulement. Champs
numériques filtrés EventData/UserData ; normalisation « Error Code » nécessaire.
Code226=2147500037 (E_FAIL), pas une cause plus précise. Aucune erreur de mot de
passe démontrée ; aucun formatter domaine/username modifié arbitrairement.

Contrôle ajouté --verify-sspi-fixture : Windows NTLM SSPI sortant, credentials
fictifs explicites, serveur NTLM pur, TLS+CredSSP framing Python. Pas de KDC, de
nouveau compte, ni de CA ajoutée dans ce mode. PASS Server2022 dès4659730/
run44039147485 puis7b9a47c/44042855654, avec égalité compte/password délégués.
Ce n’est PAS le CredSSP natif complet de mstsc, qui reste en échec. Workflow
continue ce contrôle et NLA pour les autres tests, garde finale rouge si l’un
échoue. Fichier modifié aussi : .github/workflows/windows-probe.yml.

Défaut réel du certificat fixture : X509Chain Windows révocation Online signalait
RevocationStatusUnknown (run44040846572). CRL signée locale ajoutée ; file://
ne suffisait pas (OfflineRevocation run44041953990). Endpoint HTTP127.0.0.1:
port éphémère, chemin unique /ca.crl, 32 succès max, timeout3s, worker unique,
arrêt viaExitStack avant nettoyage temp. Clé privée /server.pem refusée404.
run44042855654/7b9a47c : CRL récupérée1fois, X509Chain user+machine valid true,
statuses vides ; aucun ajout LocalMachine ni NoCheck. Reset mstsc persiste.
Lecture X509 diagnostique, aucune politique modifiée. Annulation précoce du run
44040758952 avant buildutile pour corriger sortieJSON (OidCollection.Add renvoie
un index, masqué par[void]) ; remplacé par44040846572.

Contrôle TLS Python : SSLContext client strict, override wrap_bio pour fournir
127.0.0.1 omis par pyspnego, vérification IP SAN activée. Test positif PASS,
test mauvais nom avec CA correcte rejeté SSLCertVerificationError. OpenSSL
verify -crl_check PASS sur CRL signée, récupération HTTP==DER et refus clé privée
PASS, endpoint arrêté. Python -Werror py_compile et diffcheck PASS. fmt/check/
clippy -Dwarnings workspace PASS, cargo test workspace63 PASS/2ignored (journal
/tmp/rustremote-credssp-workspace-tests.log). Application Rust inchangée.
README, README prototype, SECURITY et ROADMAP décrivent ces preuves/limites.
Win11ARM source7b9a47c lancé run44044779746 ; résultat final à ajouter. Aucun
MSI/release/tag ni qualification bureau/clipboard. Prochaine piste : moteur
CredSSP mstsc au pubKey exchange, validation SSL du nom/politiques de délégation
en lecture seule, sans bypass cryptographique ni réécriture de profils fonctionnels.

## Reprise Windows 11 ARM — 2026-11-21

- Le run 44044779746 a validé le contrôle NTLM SSPI, la chaîne X509 et les tests SSH, SFTP et GTK. Le test mstsc a échoué avant TCP sur la lecture immédiate du consentement. Le rapport est dans `dist/windows-probe-validation/44044779746/windows-11-arm`.
- Le commit `81aa374` demande le changement de la case une fois, puis vérifie son état et le bouton OK lors des lectures suivantes du dialogue identifié. Le délai de 12 secondes et les contrôles du dialogue restent en place. Nouveau run Windows 11 ARM 44889538009.
- `py_compile -Werror`, contrôle CredSSP Python sur boucle locale et `git diff --check` réussis. Formatage, compilation, Clippy et tests du workspace passent, avec 63 tests réussis et 2 ignorés.
- Le run 44889538009 confirme le passage des deux dialogues sous Windows 11 ARM (prototype x64 émulé). TLS 1.2, X509 avec révocation et NTLM réussissent. `mstsc` réinitialise la connexion à l’échange de clé publique CredSSP v6, avec `E_FAIL`, comme sur Server 2022. Le contrôle NTLM SSPI délègue le compte fictif. Rapports dans `dist/windows-probe-validation/44889538009/windows-11-arm`. Reprendre au niveau de l’interopérabilité du moteur CredSSP de `mstsc` avec le simulateur, avec les deux plateformes désormais comparables.

## Qualification avant MSI

Le commit `3172a89` remonte un code de sortie mstsc non nul au contrôleur Windows. La CI Server 2022 vérifie ce changement dans le run 44891011783. Le laboratoire FreeRDP Shadow sur Xvfb a validé NLA, le rejet du mauvais mot de passe et du mauvais certificat, et les pixels du bureau. Le laboratoire CLIPRDR GNOME/FreeRDP vérifie maintenant les fichiers même si le texte échoue. Il confirme le texte serveur vers client et quatre cas fichiers/dossiers client vers serveur. Il échoue sur le texte Unicode client vers serveur et sur le premier fichier serveur vers client. Les essais de représentation MIME et JSON n’ont pas corrigé l’écart et ont été retirés. Résultats locaux dans `dist/rdp-clipboard-result.json`. Formatage, cargo check, Clippy, 63 tests Rust et compilation Python réussis. Aucun MSI dans les releases GitHub. Restent la négociation CredSSP avec mstsc et la qualification Windows du bureau et du presse-papiers.

Le run Server 2022 44891011783 confirme que le contrôle SSPI réussit et que `mstsc` réinitialise toujours la connexion au stade de la clé publique CredSSP. Le processus renvoie 0 dans ce cas. Le test CLIPRDR Linux couvre maintenant les huit cas de fichiers même après un échec de transfert. Avec FreeRDP 3.32.2, les quatre cas FreeRDP vers GNOME réussissent et les quatre cas inverses échouent sur FileGroupDescriptorW. Le texte Unicode FreeRDP vers GNOME reste altéré. Les expériences Gdk.FileList et xclip UTF8_STRING reproduisent les écarts et ont été retirées. `py_compile`, `git diff --check` réussis et laboratoire CLIPRDR exécuté avec échec attendu du seuil global. Aucun MSI publié.

Le laboratoire CLIPRDR accepte `--client /chemin/xfreerdp3` pour comparer les binaires sans changer l’installation. Il contrôle la version et la prise de possession initiale du presse-papiers. Validation avec `/usr/bin/xfreerdp3` 3.32.2, `py_compile` et `git diff --check`. Les quatre transferts inverses et les accents reproduisent les échecs. Un saut de ligne final dans le format GNOME a été essayé puis retiré après reproduction. Piste de code confirmée dans le GNOME 50.2 amont qui convertit le texte entrant en `text/plain`, dont le comportement a changé dans WinPR au commit c6144f2. La correction et les transferts inverses demandent une comparaison avec une pile de test mise à jour. Aucun MSI publié.

Le run 44893353352 (`31a9c36`) teste la négociation CredSSP HYBRID_EX quand elle est offerte. Le simulateur reste en boucle locale et ne répond positivement à l’autorisation anticipée qu’après vérification du compte et du secret fictifs. Le contrôle Python et le contrôle Windows SSPI réussissent, y compris le résultat d’autorisation chiffré. mstsc sélectionne HYBRID_EX, mais réinitialise toujours la connexion à l’échange de clé publique. La négociation HYBRID simple n’était donc pas l’explication suffisante. Formatage, cargo check, Clippy et 63 tests Rust réussis, avec 2 ignorés. Aucun MSI publié. Rapport dans `dist/windows-probe-validation/44893353352/windows-2022`.

Premier MSI Windows Preview x64 0.1.0 construit et testé sur Server 2022 (`55ffe47`, run 44894110535). WiX installe, démarre le programme avec PATH Windows seul et désinstalle. SHA-256 vérifié après téléchargement dans `dist/windows-msi/44894110535`. Le même run valide SSH par mot de passe et clé chiffrée ainsi que le refus de mauvais mot de passe et des hôtes inconnus ou modifiés. RDP atteint NTLM puis échoue à Public key exchange. MSI non signé disponible comme artefact CI. Publication en release retenue tant que la demande de validation RDP reste ouverte. Le MSI ne crée pas encore de raccourci.

## Client FreeRDP Windows

Le commit `41e5646` ajoute le choix FreeRDP dans la fenêtre Windows RDP. Les paramètres de la ligne de commande proviennent du même constructeur que sur Linux. Le moteur prend le mot de passe du profil dans Credential Manager et le reçoit sur stdin. La sélection est explicite, avec NLA et refus de certificat ou empreinte configurée. Le MSI est construit avec `wfreerdp.exe` et ses DLL transitives, sans inclure d’exécutable serveur. Le test Windows vérifie le chargement du client installé via `/version`. Il ne valide pas une session RDP complète. Run 44895936220. Un essai préliminaire hors commit du client Linux contre le simulateur Python échouait à NTLM et a été retiré en recentrant le travail. Les 63 tests Rust passent après relance, 2 ignorés. Le test de verrouillage des profils a échoué au premier passage et n’a pas reproduit le défaut seul ni dans la suite complète. Format, check et Clippy réussis, dont Clippy du prototype sous Linux.
Le run 44895936220 réussit la construction, l’installation, le chargement de `wfreerdp.exe /version` sans PATH MSYS2, le démarrage GTK et la désinstallation sur Server 2022. La CI reste rouge sur le contrôle de connexion mstsc. Le nouveau client FreeRDP n’a pas encore de preuve de connexion de bout en bout sous Windows. MSI de test dans `dist/windows-msi/44895936220`, aucune release publiée.

## Comparaison CredSSP avec IronRDP

La CI 44901777184 associe chaque lanceur Windows au même exemple IronRDP 0.17.0 verrouillé et lui demande une activation RDP. La préparation vérifie le SHA-256 de l’archive, injecte les identifiants fictifs par stdin et impose 127.0.0.1:0 avec NLA. Ce code appartient au laboratoire CI et n’est pas dans le MSI. Le test `mstsc` conserve la validation de la chaîne X509 et le test `wfreerdp` vérifie une épingle SHA-256 sans modifier le trousseau. Les secrets et traces TLS sont exclus des rapports.

Contrôle local de référence avec l’exemple IronRDP 0.16.0 en dossier temporaire, FreeRDP 3.32.2 et Xvfb privé : activation avec mot de passe accentué, échec avec mauvais mot de passe, échec avec mauvaise empreinte. La 0.17.0 demande une version de Rust supérieure à celle du poste. CMake et deux bibliothèques nécessaires ont été extraits localement de paquets Ubuntu hors système pour compiler la 0.16.0. Aucune installation ni service système. Les 63 tests du workspace et les contrôles de format, compilation, Clippy et syntaxe Python passent. Le lanceur Windows FreeRDP refuse désormais plus de 511 octets sur stdin, limite issue du code FreeRDP 3.33.1, au lieu de risquer une troncature.

## Décision client RDP Windows — 2026-11-21

Run 44903122623 (`8f86b9d`) : MSI construit et vérifié ; FreeRDP contre le pair IronRDP isolé active le bureau (PASS, sortie 0). mstsc échoue contre le simulateur Python et contre IronRDP au même point (échange de clé publique CredSSP v6, E_FAIL 2147500037) : le défaut est propre à mstsc/CI, pas au simulateur. Décision : FreeRDP devient le client Windows par défaut quand `wfreerdp.exe` est présent ; mstsc reste une option décochée, documentée comme en échec CredSSP. Format, Clippy workspace et prototype, 63 tests OK (2 ignorés). Réglages locaux Claude du dépôt passés en acceptation totale sur demande de l'utilisateur (fichier ignoré par Git). Aucune release publiée.

Run 44907749261 (`FreeRDP par défaut`) : Server 2022 annulé après 25 min, bloqué à l'étape MSI (`Start-Process -Wait` sans limite, premier blocage observé ; le run précédent passait). Win11 ARM : « Empty GTK snapshot » au test GTK interactif (aucun lien avec RDP). Test MSI borné à 120 s par processus (300 s pour msiexec) avec arrêt forcé. Aucun correctif mstsc trouvé : cert, CRL, EKU et SAN du fixture sont corrects, le même échec se produit avec deux pairs indépendants ; contournement = FreeRDP par défaut.

Run 44911189479 (Server 2022 et Win11 ARM) : MSI reconstruit, installé, FreeRDP `/version` et démarrage OK, désinstallé ; SHA-256 vérifié dans `dist/windows-msi/44911189479`. Le blocage MSI et l'échec ARM du run précédent n'ont pas reproduit (transitoires). Seule la porte finale RDP reste rouge (mstsc, CredSSP). Aucune release publiée.

## Windows : FreeRDP seul client exposé — 2026-11-21

Décision : mstsc n'est plus proposé quand `wfreerdp.exe` est livré (case masquée, repli mstsc seulement si le binaire manque). Le code mstsc et ses auto-tests restent, non exposés. La CI ne bloque plus que sur le contrôle SSPI et le client FreeRDP contre IronRDP ; les tests mstsc/CredSSP restent en diagnostic non bloquant (défaut connu). MSI : raccourci menu Démarrer ajouté (clé HKCU, ICE38/43/57 corrigés), vérifié à l'installation et à la désinstallation. Run 44923312238 entièrement vert (Server 2022 et Win11 ARM) ; MSI et SHA-256 vérifiés dans `dist/windows-msi/44923312238`. Anciens artefacts CI supprimés sauf ce run. Release v0.9.2 (AppImage Linux, seule release, aucun tag MSI) conservée en attente de confirmation. Aucune release MSI publiée.

## MSI 0.1.1 : options silencieuses, mise à jour, désinstallation propre — 2026-11-21

Run 44934183084 (Server 2022 et Win11 ARM) entièrement vert. MSI `RustRemote-Windows-Preview-0.1.1-x64.msi`, SHA-256 vérifié (`dist/windows-msi/44934183084`). Options : `INSTALLFOLDER`, `DESKTOPSHORTCUT=1`, `ADDTOPATH=1` ; désinstallation `REMOVEUSERDATA=1` (appel de `--purge-user-data` : identifiants du coffre `com.rustremote.credentials:*` + `%LOCALAPPDATA%\RustRemote`, jamais lors d'une mise à jour ; défaut = données conservées car irréversible). Le test CI construit 0.1.0 puis 0.1.1, vérifie options, mise à jour sur place (une seule entrée Programmes, version 0.1.1, donnée utilisateur conservée), puis l'absence de dossier, raccourcis, clé HKCU, entrée Programmes et modification du PATH après désinstallation. Défauts corrigés en route : sortie des commandes WiX polluant le chemin MSI (1619), PATH avec antislash final, « Empty GTK snapshot » sur ARM (capture réessayée jusqu'à 30 ticks). Non signé. Pré-release GitHub `windows-v0.1.1-preview` publiée sur demande de l'utilisateur ; v0.9.2 intacte. Parité GUI Windows/Linux et nouvelles captures : NON faits (la GUI Windows est un ensemble de fenêtres, pas la fenêtre principale Linux ; refonte à planifier).

## Version 0.9.4 unique pour Linux, macOS et Windows — 2026-12-12/13

Demande : vérifier, améliorer, déboguer et aligner les versions des trois paquets. Décisions utilisateur : 0.9.4 partout, branche `windows/native-profile-storage` fusionnée dans main, push + CI **sans release**.
- Fusion (`f54a3f6`) : 3 conflits résolus (`src/sftp.rs`, `src/profiles.rs`, ROADMAP). Adaptateurs `linux-adapters` ouverts à `unix`, publication SFTP macOS via `renamex_np(RENAME_EXCL)`. Import SSH : chemins locaux de clé/known_hosts/config effacés.
- Prototype Windows : le nettoyage du coffre tente chaque suppression obsolète même après un échec (test de mutation vérifié). Ajout de `--version`. 4 lints clippy `cfg(windows)` corrigés, invisibles jusque-là.
- Versions : 3 manifestes à 0.9.4, `rust-version = 1.93`. `scripts/package-version.py --check` contrôle la concordance et la correspondance MSI (refus de pré-version, zéros initiaux, >255.255.65535).
- Dépendances : `age` 0.13 (compatibilité 0.11↔0.13 vérifiée dans les deux sens), serde_json 1.0.157, curve25519-dalek 5.1.0, libz-sys 1.1.33 (prototype). `cargo audit` : 0 vulnérabilité sur les deux verrous. Restent 4 avertissements « non maintenu » (basic-toml, zbus_names, zvariant, zvariant_derive).
- Licences : `scripts/crate-licenses.py` copie les licences de toutes les crates tierces par cible dans les 3 paquets (252 Linux, 207 macOS, 92 Windows) et échoue si une licence manque.
- CI : nouveau workflow `Packages` (push `release/**` ou manuel), avec AppImage, ZIP macOS et MSI testé en mise à jour depuis le 0.1.1 publié (SHA-256 épinglé). `ci.yml` ajoute l'audit RustSec et le clippy Windows du prototype.
- Défauts trouvés par la CI et corrigés : chroot AppImage sur runner vierge (`chown root:staff` → EINVAL dans le namespace, correction `FAKEROOTDONTTRYCHOWN=1`). `cargo clippy` sous MSYS2 prenait le proxy rustup MSVC dans `$CARGO_HOME/bin` (appel direct de `cargo-clippy`). `.sha256` du MSI en CRLF refusé par `shasum -c`. Attentes sans borne dans le test MSI (téléchargement, `--version`) et délai propre de 10 min sur l'étape. Deux blocages MSI de 25 min sans log n'ont pas été reproduits ensuite. Test de verrou flock instable sur macOS CI (relance tolérée 1 s, cause supposée : descripteur hérité par un fils d'un test parallèle, non prouvée).
- Résultats : CI 49067528875 et Packages 49067530032 verts sur `bb0a989` (Linux, macOS, Windows Server 2022 + 11 ARM, audit). Artefacts du run 49052657050 téléchargés, SHA-256 vérifiés : AppImage 36,9 Mo, ZIP macOS 37,3 Mo (signature ad hoc valide, Info.plist 0.9.4, **minimum macOS 15.0** au lieu de 27.2 en build local), MSI 63,5 Mo (`cab675ad…10bf`). Local : fmt et clippy OK, tests app 42 (2 ignorés), askpass 1, core 23, prototype 24 (1 ignoré).
- Non fait / connu : aucune release ni tag. L'exe Windows est en sous-système console (fenêtre console probable). Une mise à jour MSI sans options peut retirer raccourci bureau/PATH choisis auparavant. Le MSI 0.1.1 publié contenait un build debug sans licences de crates. Le macOS 0.9.3 publié n'avait pas les licences de crates.
- Publication (2026-12-13, demande explicite de l'utilisateur) : 3 pré-releases GitHub sur `6d3fe96` (README mis à jour vers 0.9.4) depuis le run Packages 49086704658 vert. `linux-v0.9.4-preview` (AppImage `a81709ff…c092` + .sha256 + ABI.json), `macos-v0.9.4-preview` (ZIP `4ea891c2…6740`, signature et version 0.9.4 vérifiées après téléchargement), `windows-v0.9.4-preview` (MSI `8e73e888…9057`). Les empreintes GitHub des fichiers publiés correspondent aux SHA-256 locaux. Anciennes releases conservées.

## Version 0.9.5 — 2026-12-14

- SFTP partagé : rejet des tailles incohérentes en envoi et réception, refus des téléchargements dépassant le budget restant avant ouverture, compteurs bornés. Test de régression sur les transferts successifs et les tailles inconnues ou modifiées.
- Windows : sous-système graphique en release. MSI : reprise des options bureau et PATH du même compte, sauf choix explicite. Le test d’upgrade reconstruit un MSI 0.9.4 avec la charge actuelle et contrôle les options après mise à jour. Il ne dépend plus de la publication 0.1.1.
- Sur macOS arm64 : `python3 scripts/package-version.py --check`, `cargo fmt --all -- --check`, `cargo check --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` réussis (67 réussites, 2 ignorés). Formatage, clippy et tests du manifeste experiments/windows-probe réussis (25 réussites, 1 ignoré). `cargo audit` sur les deux verrous : aucune vulnérabilité signalée, 4 avertissements de maintenance sur le principal.
- Distribution prévue via CI et Packages sur le même commit, tags `linux-v0.9.5-preview`, `macos-v0.9.5-preview`, `windows-v0.9.5-preview`. Conserver les anciens tags lors du retrait des anciennes releases.

### Publication et contrôle complémentaire Windows — 2026-12-14

- Commit `4999243` publié sous les trois tags 0.9.5 ci-dessus. CI 49228043777 et Packages 49228042130 réussis. Empreintes des sept fichiers publiés vérifiées. Sept anciennes releases retirées après sauvegarde temporaire, tags conservés.
- CI 49231196903 réussie sur `c5d2b01`. Pour reproduire le test, lancer `windows-probe.yml` avec `target=windows-11-arm` et `arm_msi_sha256` égal à l’empreinte vérifiée du MSI de la version courante. L’entrée est facultative, sans dépendance de la CI normale à une release.
- Run 49231196202 réussi. MSI 0.9.5 x64 vérifié et installé sur Windows 11 ARM64. FreeRDP a activé un bureau contre IronRDP local, certificat épinglé, sans ajout de CA. Contrôle SSPI réussi. Diagnostic mstsc en échec CredSSP sur Windows 11 ARM64 et Server 2022 (run Packages), non bloquant. Aucun hôte de production testé.

### Windows RDP 0.9.6 de test — 2026-12-14

- Choix utilisateur : tester le MSI sur GitHub, conserver les publications 0.9.5. Branche `test/windows-rdp-0.9.6`, code `0b5bc47`. Le MSI x64 non signé porte le SHA-256 `d597f31eaa4aaf641f7604e5479c6c6c932a78e211f6ab7ba10202c0b1bf4b53`.
- FreeRDP fourni : choix automatique, coffre Windows ou saisie non enregistrée, confirmation des partages fichiers, imprimantes et microphone. Le choix du presse-papiers distingue désactivé, texte seul et fichiers. Le recours à mstsc exige un clic explicite si FreeRDP manque et refuse les profils avec empreinte ou texte seul.
- Vérification locale : `python3 scripts/package-version.py --check`, `cargo fmt --all -- --check`, `cargo check --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` et formatage, lint et tests du manifeste Windows réussis. Total 93 tests réussis, 3 ignorés.
- `gh workflow run windows-probe.yml` sur ce commit avec `target=windows-2022` (49236909248) puis `target=windows-11-arm`, `arm_msi_run=49236909248` et `arm_msi_sha256` ci-dessus (49239072738). MSI installé, mis à jour depuis une version 0.9.5 simulée et désinstallé sur Server 2022. Même MSI vérifié et installé sur ARM64 en émulation x64. FreeRDP sur les fichiers préparés du MSI puis sur la version installée ARM64 : activation IronRDP locale avec coffre et avec secret de session, sans ajout de CA. Pas de test humain du dialogue de saisie.
- Diagnostics isolés mstsc : NTLM aboutit puis erreur 226, HRESULT 0x80004005 à l’échange de clé publique CredSSP. Credential Guard inactif sur Server 2022 et actif sur Windows 11 ARM64. Le contrôle SSPI passe. Cause exacte indéterminée. Aucune stratégie Windows modifiée.

### Import .rdp et DMG de test — 2026-12-14

- Commit `4f977c9` sur `test/windows-rdp-0.9.6`. Import .rdp direct UTF-8 ou UTF-16 avec BOM, cible et compte à confirmer. Sans reprise des secrets ni des redirections. Passerelle et RemoteApp refusées. Format privé JSON inchangé. Sur macOS le retour 143 de FreeRDP SDL indique un échec TLS. Un ancien processus ne remplace plus le statut d’une session relancée ou déconnectée.
- `cargo fmt --all -- --check`, `cargo check --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` et formatage, lint et tests du manifeste Windows réussis. Total 96 tests réussis, 3 ignorés. Scénario d’interface dans scripts/smoke-profiles.py mis à jour et syntaxe vérifiée, parcours graphique non exécuté.
- `gh workflow run packages.yml --ref test/windows-rdp-0.9.6 -f macos_only=true` réussi (49243703872). DMG monté en lecture seule. `hdiutil verify`, `shasum -a 256 -c`, signature ad hoc `codesign --verify --deep --strict`, lien Applications, licences et `--version` vérifiés. Minimum 15.0. SHA-256 `cf6bf55af492016ef7e4fa4c53ceeda9b481066eeb5347e9e7f15f11c7b0fd6a`. Disque éjecté. Aucun remplacement local, aucune nouvelle release.

### Diagnostic FreeRDP 0.9.6 — 2026-12-14

- RustRemote distingue les codes SDL macOS DNS (140) et TLS (143), et affiche NLA/CredSSP lorsque FreeRDP émet un diagnostic NLA reconnu. Sortie brute lue par blocs bornés et non conservée. Aucun changement de politique NLA ou de certificat. Cause sur FRAZSRVDC04 à qualifier.
- Format, check, clippy workspace et tests réussis (71 réussis, 2 ignorés). DMG local dans dist/diagnostic-rdp, Apple Silicon et macOS 27.2 minimum. SHA-256, montage en lecture seule, signature et version du binaire vérifiés.

### Mot de passe RDP — 2026-12-14

- La confirmation RDP masque le champ si le profil référence un secret du trousseau ou contient un secret en mémoire. Si le trousseau confirme que l’entrée est absente, la saisie réapparaît. Le bouton « Enregistrer dans le profil » utilise la transaction existante du coffre et du magasin. Une erreur de lecture du coffre reste visible.
- Format, check, clippy workspace et tests réussis (71 réussis, 2 ignorés). DMG local dans dist/trousseau-rdp, Apple Silicon et macOS 27.2 minimum. SHA-256, montage en lecture seule, signature et version du binaire vérifiés. Parcours graphique et serveur distant non testés.

### Journal de diagnostic RDP — 2026-12-14

- Application en cours observée dans le volume du premier DMG 0.9.6, antérieur au correctif de saisie. Magasin utilisateur chiffré. Le nom complet FRAZSRVDC04.deftagroup.com se résout en 10.1.1.4 via les deux DNS. Aucune session réelle lancée.
- Éditeur RDP précochant l’enregistrement au trousseau, vérification après écriture, journal privé borné `rdp-diagnostic.log` dans le dossier du profil. Événements prédéfinis et codes de sortie uniquement. Vérifications Cargo réussies, 71 tests réussis, deux ignorés. DMG Apple Silicon dans dist/rdp-journal, minimum 27.2, SHA-256, montage, signature et version vérifiés. Cause de la connexion réelle en attente d’une reproduction avec ce DMG.

### Confirmation RDP mémorisée — 2026-12-14

- Consentement explicite depuis la confirmation RDP, persistant dans les préférences locales. Empreinte liée au profil, à la référence du coffre et aux arguments FreeRDP. Les paramètres peuvent effacer les consentements mémorisés. Les contrôles TLS/NLA et hors ligne restent actifs.
- Format, check, clippy et 72 tests réussis, deux ignorés. Test de persistance et d’invalidation lors d’un changement des options. DMG Apple Silicon dans dist/rdp-confirmation, minimum 27.2, SHA-256, montage en lecture seule et signature vérifiés. Parcours graphique non exécuté.

### RustRemote 0.9.7 — 2026-12-14

- Menu de commandes RDP macOS/Linux, options Windows. Les trois clients configurent presse-papiers, imprimantes, affichage et dossier choisi. Le dossier local est exclu des imports et exports, vérifié avant lancement et affiché à la confirmation. mstsc refuse un dossier configuré. Le journal exclut identifiants, secrets et traces brutes. TLS/NLA stricts, SSLKEYLOGFILE retiré du client Unix.
- Format, check et clippy workspace et manifeste Windows réussis. 99 tests réussis, trois ignorés. Test de validation des options et retrait des dossiers dans les échanges. L’envoi réel à une imprimante et le transfert RDP de dossiers sur chaque système restent à qualifier. Les résultats des workflows sont liés dans les releases.

### Visibilité des transferts RDP — 2026-12-14

- Sur macOS/Linux, le menu Transferts RDP et la barre d’état remontent les états CLIPRDR prédéfinis de FreeRDP. Le panneau peut ouvrir et surveiller la racine du dossier partagé. Une demande de transfert n’est pas assimilée à une copie terminée. Aucun contenu du presse-papiers ni chemin journalisé.
- Format, check et clippy workspace et 74 tests réussis, deux ignorés. DMG de test local Apple Silicon dans dist/rdp-transferts, macOS 27.2 minimal, SHA-256, montage, signature et version vérifiés. Échanges réels et intégration Windows à qualifier.

### Affichage RDP et archives d’applications — 2026-12-14

- Affichage RDP avec sélection de l’ID retourné par FreeRDP sous macOS/Linux, ou réglage de l’ID dans les options Windows, choix d’un seul écran en plein écran, mise à l’échelle stable et reprise transport facultative bornée à trois tentatives. Affichage SSH intégré contrôlable par plein écran sur le moniteur choisi. VNC et Partage d’écran externes restent sous contrôle du système. Code 145 SDL présenté comme annulation client.
- Glisser un .app dans Transferts RDP sous macOS crée un ZIP local via ditto à l’emplacement choisi, sans écrasement. Format, check et clippy et 101 tests locaux réussis, trois ignorés. DMG Apple Silicon dans dist/rdp-affichage, macOS 27.2 minimal, SHA-256, montage, signature et version vérifiés. Comportement des fenêtres et coupures sur serveur réel à qualifier.

### RustRemote 0.9.8 — 2026-12-14

- Stabilisation du suivi CLIPRDR avec parseur partagé, retour visible sur Windows, modes d’affichage FreeRDP, sélection d’écran, reprise bornée et ZIP macOS issus des incréments précédents. Évite la troncature des mots de passe RDP UTF-8 en validant la limite de FreeRDP sur les trois systèmes. Écarte les variables de journalisation externe et ne publie que des événements prédéfinis.
- Commandes de vérification : cargo fmt/check/clippy/test workspace et format/clippy/test du manifeste Windows, plus cargo audit sur les deux verrous. Les contrôles natifs et les empreintes des trois paquets sont associés aux notes de préversion. Une session réelle et ses périphériques ne sont pas déclarés validés.

### RustRemote 0.9.9 — 2026-12-14

- Copie mesurée vers et depuis le dossier local RDP. Même interface et moteur sur Windows, macOS et Linux. Copie par blocs de 256 Kio, contrôle du fichier source, annulation, erreurs, nouvel essai. Publication atomique avec les primitives SFTP locales, sans écrasement et après synchronisation. Les octets affichés concernent la copie locale, jamais un transfert FreeRDP externe.
- Format, check, clippy et 104 tests locaux réussis, trois ignorés. Test dans les deux sens, collision sans écrasement, annulation, rejet d’une source hors du partage. La demande prévoit le retrait des anciennes releases et des tags après vérification des nouveaux paquets, avec sauvegarde préalable. Résultats natifs liés aux notes GitHub.
