# Appel Studio 1.2.1

L’[audit de la phase 0](docs/AUDIT.md) détaille le schéma JSON, le parcours d’une capture, les risques et les critères de validation de la migration envisagée.

L’application Windows x64 est livrée sous la forme d’un exécutable Rust. Le découpage reste interne au même paquet Cargo. Le fichier Cargo.lock fixe les versions des dépendances.

## Où intervenir

| Dossier | Responsabilité |
| --- | --- |
| src/main.rs | Démarrage, état partagé Studio, création des réunions et génération des aperçus |
| src/application | Routage des commandes, opérations sur les tâches, lancement et suivi des traitements |
| src/domain/data | Modèles dans data.rs, règles des tâches, versions des briefs, recherche, exports, migration et stockage dans des modules distincts |
| src/presentation | Dessin GDI, palette de couleurs, navigation et un module par écran dans ui |
| src/platform | Fenêtres Win32, événements clavier et souris, menus, dialogues et intégration au système |
| src/media | Capture micro et son système, vidéo, lecture et montage |
| src/services | Gestion des moteurs, transcription Whisper et requêtes au modèle local |

## Bureau et notes de réunion

- `application/desktop.rs` gère les onglets, leur historique en mémoire, les commandes de réunion et les extraits fournis au moteur de questions. `application/jobs.rs` conserve la référence de la page qui a lancé la capture jusqu’à la fin du traitement.
- `domain/data/documents.rs` distingue la page de blocs et la page de réunion par le champ optionnel `session`. Les enregistrements sont liés par identifiant. Le texte de transcription reste dans la réunion.
- La suppression définitive depuis la corbeille réindexe les parents et place les enfants directs dans la corbeille. La transaction SQLite réécrit les positions modifiées et retire les lignes excédentaires. En cas d’échec, la liste initiale est rétablie en mémoire. Les onglets et l’historique sont réindexés après validation.
- `presentation/ui/desktop.rs`, `sidebar.rs` et `session.rs` définissent le cadre, la navigation et la zone de réunion. `platform/host/frame.rs` assure le déplacement, le redimensionnement et les commandes Windows. `platform/host/inline.rs` place le champ de saisie natif sur le texte sélectionné.
- Le mode `--preview` utilise un dossier temporaire distinct des données utilisateur. Les rendus `Bureau-*.png` vérifient les deux thèmes et plusieurs tailles de fenêtre.

## Chemin d’une opération

Un écran associe un identifiant de commande à une zone interactive. La fenêtre Windows place la commande dans une file. Studio::act la traite sur le fil de l’interface. Les traitements longs lancés par Studio::job communiquent par canal avec Studio::tick. Studio::finish applique les résultats au modèle et enregistre les changements.

Les écrans partagent encore Studio. Les modules Rust permettent de localiser les changements, sans imposer une isolation complète des dépendances. Les modèles Action et Brief sont définis dans services/ai.rs et Clip dans media/edit.rs.

## Pages et édition directe

- `src/domain/data/documents.rs` définit les pages, les types de blocs, les modèles et les relations parent-enfant. Une page garde sa position dans `Store.pages` pendant toute sa vie. Les pages dans la corbeille restent dans le fichier. Leurs descendants sont masqués tant que le parent reste archivé.
- `src/application/documents.rs` traite les créations de pages, les modèles, le déplacement de blocs, les favoris et la restauration. Les pages stockent les identifiants des réunions liées. Une nouvelle insertion dans la bibliothèque ne décale aucun lien.
- `src/platform/host/inline.rs` place un champ Windows natif sur la zone de saisie calculée par le rendu. Les notifications de changement synchronisent le modèle. Le minuteur enregistre les saisies après 650 ms d’inactivité et la sortie du champ déclenche une sauvegarde immédiate des changements restants.
- `src/presentation/ui/documents.rs` affiche les pages, les résultats de recherche et la corbeille. Les couleurs des deux thèmes se trouvent dans `src/presentation/paint.rs` et `src/presentation/paint/theme.rs`. Les pictogrammes vectoriels utilisent une grille commune dans `src/presentation/paint/icons.rs`.

Le scénario de test dans `host/inline.rs` utilise une fenêtre masquée et un dossier temporaire. Il contrôle la saisie, le découpage des blocs, leur déplacement, la recherche et la conservation d’un lien de réunion sans utiliser de périphérique de capture.

## Planification et rappels

Le modèle `Plan` de `domain/data/planning.rs` regroupe priorité, catégorie, début, fin, rappel ponctuel et deux champs de notes. `Store.notebook` accueille les notes générales. `Meeting.plans` conserve chaque fiche sous la même clé normalisée que son statut. L’édition manuelle du titre ou du responsable déplace les deux entrées. Au chargement, les anciens statuts Urgent sont convertis en priorité. Les actions issues d’un brief régénéré ne retrouvent leur fiche que si la clé reste identique.

`application/planning.rs` pilote les commandes et interroge les rappels toutes les dix secondes via la boucle Windows. L’heure est locale. Les tâches terminées et les rappels déjà signalés sont exclus. L’application sauvegarde l’état avant d’ouvrir la fenêtre de rappel sur un fil séparé. Un rappel passé pendant la fermeture est traité au lancement suivant. Le calendrier utilise le même prédicat d’appartenance à un jour pour le compteur et le détail.

## Capture Windows

`media/capture.rs` ouvre indépendamment les sources WASAPI sélectionnées lors du diagnostic, sans démarrer de flux. Le test manuel vérifie aussi le chemin d’écriture avec un WAV de silence dans un dossier temporaire. La liste des sources est construite après le diagnostic. Le dialogue de `platform/host/dialog.rs` conserve les avertissements et place le focus initial sur Annuler. Les menus de `platform/host/menu.rs` délèguent la navigation à Windows et dessinent chaque ligne avec le thème de Studio. Après confirmation, le traitement démarre les flux, crée le WAV puis signale le démarrage à l’interface. `application/jobs.rs` sauvegarde la réunion avant de lancer la transcription si les moteurs audio sont présents. Le montage vidéo est isolé dans `media/capture/screen.rs`.

## Données et compatibilité

Voir les étapes de migration ci-dessous. Les nouveaux champs persistants doivent avoir une valeur par défaut.

## Vérification sur Windows

Installer Rust stable MSVC, les composants rustfmt et clippy, Visual Studio Build Tools avec C++ et le SDK Windows. Exécuter `./scripts/verify.ps1` depuis PowerShell. Les tests et les aperçus utilisent des données fictives. Examiner les PNG produits et vérifier séparément les périphériques, les moteurs et la prise en charge des différents DPI sur le poste cible.

### Phase 1 — Bibliothèque SQLite

database.rs stocke des lignes JSON par réunion, page et métadonnées dans SQLite WAL v1 avec empreintes SHA-256 et FTS5. archive.rs reconstruit un instantané et vérifie les fichiers restaurés. 42 tests réussis dont 500 réunions et corruption simulée. La normalisation complète, les mesures de latence et le chiffrement restent ouverts.

### Phase 2 — Pistes et file de transcription

Le mode audio `ma` utilise la détection automatique avec un contexte darija et français. Les fenêtres visent une coupure de faible énergie entre 11 et 17 secondes, avec une marge de 1,5 seconde de chaque côté et une fin pouvant atteindre 19 secondes. Le réglage `ary` indique l’arabe à Whisper avec du vocabulaire marocain.

Avant l’inférence, les copies PCM temporaires sont ajustées par blocs de 100 ms. Le gain est borné à six, interpolé entre blocs et limité par les crêtes adjacentes. Le profil Précision examine ensuite les lacunes des sous-titres par canal, en excluant les bords des segments existants. Une heuristique sur l’énergie des trames de 20 ms sélectionne les intervalles à réécouter sans amorce. Les résultats sont replacés sur l’horloge d’origine.

Le direct traite les WAV micro et PC séparément lorsqu’ils existent, puis trie les lignes horodatées en conservant les interventions simultanées. En cas de piste indisponible, il essaie le mixage. Le texte provisoire de la note et le dernier résumé utilisent des champs distincts. La dernière tranche et les éventuels retards du direct sont repris au traitement final.

Les composants Cue sont conservés en millisecondes dans les éléments de réunion. Les états En file et Transcription permettent une reprise au lancement. Le modèle reste Large v3. Les tests simulés ne mesurent pas la séparation réelle ni la qualité IA.

### Phase 3 — Captures et repères

observer.rs travaille sur une horloge audio hors du fil de dessin. Une empreinte visuelle limite les répétitions. OCR Windows facultatif et index FTS5. Tesseract absent du poste. Comparaison multilingue, vision et tests de confidentialité réels restent à réaliser.

### Phase 4 — Validation des engagements

Les actions extraites sont transférées dans proposals et deviennent indépendantes du brief après acceptation. La correspondance utilise titre, responsable et citation normalisés. Les doublons ambigus exigent une revue. 44 tests réussis.

### Phase 5 — Historique et projets

Les dix échanges locaux sont conservés dans la ligne messages. Le moteur lexical intègre les captures OCR. Les liens proposés utilisent le texte et les titres disponibles, sans résolution sémantique. La page Projet trie par date puis position.

### Phase 6 — Accueil et consultation des preuves

Rendu des vignettes 160 × 90 via StretchDIBits. Les images s’ouvrent dans la visionneuse du poste. Suppression individuelle du fichier dans le dossier médias. Vérification visuelle sur données fictives en thèmes clair et sombre.

### Phase 7 — Fiabilité, exports et installation Windows

Le mutex Windows précède le chargement de la bibliothèque réelle. Le mode de démonstration utilise un dossier temporaire. Les raccourcis globaux suivent l’état de capture. calendar.rs lit les VEVENT simples et écrit les VTODO. pdf.rs encode les pages GDI en images compressées. Le workflow Windows produit des artefacts et empreintes SHA-256. Le script Inno Setup cible le profil utilisateur. Consulter [le bilan des tests et limites](docs/LIVRAISON.md).

### Parcours simplifié de réunion

Une bibliothèque neuve contient uniquement les paramètres et les structures de stockage. L’application prépare une page de saisie vide en mémoire. Le mode de démonstration utilise un répertoire temporaire. La commande interne `--empty-library <dossier>` exige un nouveau dossier, écrit puis relit SQLite, sans remplacer le pointeur actif.

La fin de capture mémorise la pause initiale et demande le titre avant de signaler l’arrêt au moteur. Les pistes isolées alimentent la transcription par canal. La vue Séquences groupe les segments par division entière du temps initial en millisecondes par 40 000. La lecture cible le média mixé. Les notes de suivi sont des copies indépendantes. Les rappels horaires enregistrent la dernière heure civile traitée, séparément de l’alarme ponctuelle.

### Lecteur intégré

Le module `media/player.rs` isole la session Windows MediaPlayer sur un thread WinRT. Windows fournit le temps courant et le son. Pour la vidéo, un sous-processus FFmpeg fournit des images BGRA de 1 024 × 576 à 15 images par seconde. Le lecteur limite le nombre d’images en attente et relance le décodage après un saut. Le rendu GDI conserve les proportions et affiche directement le tampon. La forme d’onde est calculée sur les WAV en arrière-plan. Les autres formats audio utilisent une barre de progression.

`application/player.rs` gère la session active et les commandes. `presentation/ui/player.rs` conserve les commandes au-dessus de la transcription défilante. Le lecteur ne modifie ni la base ni les fichiers multimédias. Le test facultatif `cargo test --release --locked local_player -- --ignored` crée un WAV silencieux et un MP4 animé temporaire. Il nécessite FFmpeg et les codecs Windows.

### Historique local des médias

Les champs facultatifs `recorded_at` et `capture_source` conservent l’heure locale de départ et les sources disponibles une fois le diagnostic effectué. Pour les entrées plus anciennes, le nom horodaté du fichier et les pistes isolées apportent des indications complémentaires. Les imports utilisent l’heure de copie. `Store::recent_media` classe une vue des réunions par date, sans modifier leur position dans la bibliothèque. Les listes réutilisent le même composant de présentation sur l’accueil, la page de capture et les notes de réunion.

Les commandes permanentes de navigation sont séparées de la liste défilante des favoris et notes récentes. Le scénario Windows masqué vérifie les accès avec 60 pages supplémentaires et exerce la copie, la corbeille et la restauration sur une bibliothèque temporaire.

## Capsule et liaison facultative

Le contrôleur de capture reste unique entre les fenêtres. Le minuteur permanent du Studio suit l’état de capture. Un second minuteur Win32 redimensionne la capsule pendant la transition puis s’arrête. Les rendus et zones de clic sont dans `src/presentation/ui/mini.rs`. Les commandes de sélection sont regroupées dans `src/application/bulk.rs`.

Le client web est dans `mobile/`. Les ressources sont embarquées dans le binaire Windows à la compilation. Lors de l’activation, `src/application/mobile.rs` prépare un répertoire temporaire par session et démarre Node sans console. Le service accepte une requête à la fois. Le code est propre au processus, transmis par en-tête et conservé en mémoire côté navigateur. Les fichiers temporaires de requête et de réponse sont publiés par renommage.

Rust reste le seul écrivain de la bibliothèque Windows. Une modification de note utilise une empreinte du document. Une sélection active, une saisie ou un traitement peuvent empêcher une écriture distante. Pour la lecture, le client fournit un identifiant de réunion. Rust contrôle le chemin canonique, l’extension et la taille avant de confier le transfert à Node. Le cache hors ligne ne reçoit que les ressources de l’interface. Le mode local du navigateur utilise IndexedDB.

## Espace partagé autonome

Le point d’entrée `mobile/start.mjs` lance le serveur Node avec une clé de session aléatoire. Le module `hub.mjs` gère une base SQLite indépendante avec vérification des révisions et opérations groupées transactionnelles. La version Windows embarque le client et le serveur de liaison. Le serveur autonome est livré dans l’archive mobile séparée.
