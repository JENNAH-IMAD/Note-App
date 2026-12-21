# Appel Studio 1.2.1 — Audit et plan de réalisation

> Document d’archive : l’application s’appelait alors Appel Studio ; elle s’appelle aujourd’hui NoteAI. Certaines pages décrites ici (Mémoire IA, liaison avec le téléphone) ont été retirées depuis : voir le [README](../README.md) et le [journal des modifications](../CHANGELOG.md).

**Phase 0 · 15 décembre 2026 · Windows x64 · référence Git `9594d61`**

**Décision proposée** — Valider d’abord le socle de données et sa restauration. Le premier jalon utile est de pouvoir ouvrir une copie de la bibliothèque, retrouver une page archivée, une tâche et son média, interrompre la migration, puis revenir à l’état initial. Le second est de pouvoir expliquer et relancer chaque traitement. Les captures et les tâches sourcées dépendent de ces deux garanties.

Cette phase est documentaire. La version 1.2.1 reste le point de départ. Aucune migration, installation de moteur, nouvelle prise de son, capture du bureau ou lecture de bibliothèque personnelle n’a été effectuée. Les constats proviennent du dépôt et de rendus fictifs. Les estimations et seuils de recette sont des propositions.

## 1. Diagnostic confronté au code

| Question | Comportement observé dans le code | Conséquence et vérification à prévoir |
| --- | --- | --- |
| Pourquoi « À transcrire » ? | Dans `src/presentation/ui.rs:190`, après les cas démo et brief présent, le seul critère est un texte vide. `application/jobs.rs::finish` lance la transcription automatique si `local_audio()` trouve Whisper, son modèle de plus de 2 Gio et FFmpeg. Un média importé est simplement ajouté. | Une note vide, un fichier manquant, un import en attente ou une analyse échouée peuvent avoir le même aspect. Impossible de déterminer la cause des cinq cas cités avec les captures seules. Conserver étape, motif, progression et action possible par réunion. |
| Pourquoi des titres identiques ? | `jobs.rs::finish` reprend le nom saisi ou un libellé à la minute. `main.rs::stamp` crée séparément un identifiant temporel plus précis. L’accueil montre aussi des **pages** dont le titre par défaut est commun. | Deux libellés identiques ne prouvent pas un doublon média. Conserver les noms choisis, distinguer page et capture, suggérer un titre sourcé et afficher heure et durée. Aucune suppression automatique des essais. |
| Pourquoi un résumé creux ? | `speech.rs` filtre le silence, `jobs.rs::analyze` refuse le vide et `ai.rs::isolated_promo` traite un cas ciblé. Un texte très court peut encore déclencher le modèle. | Mesurer la parole utile et la richesse du texte après retrait des horodatages. Conserver le verbatim et permettre une tâche manuelle même pour un engagement bref. |
| Pourquoi un faux retard ? | `domain/data.rs:119` consulte le statut enregistré avant les indices d’attente et la comparaison stricte de la date au jour local. `application/tasks.rs:149` propose « En retard » comme statut manuel. Le calendrier préremplit le jour sélectionné. Une date vide est acceptée. | Un statut forcé peut afficher un retard sans date ou masquer un retard réel. Aucun défaut général « date de la réunion » trouvé. Distinguer échéance, créneau, priorité et état. Reproduire les deux chemins avec données fictives. |
| Une preuve existe-t-elle ? | `ui/planning.rs:182` affiche la citation si présente. `ui/meeting.rs:92` propose l’écoute. `commands.rs:434` cherche le premier clip contenant la citation entière. | Une citation répétée peut ouvrir le mauvais passage. Une citation sur deux clips ou modifiée peut échouer. Stocker les références de segments et les bornes originales. |
| Où sont les images ? | `commands.rs` traite `snap` après confirmation et écrit un PNG. `media/capture/screen.rs` traite séparément la vidéo de l’écran principal. Aucun objet image dans `Meeting`. | Ni la présence du PNG ni sa proximité temporelle ne prouvent une association. Introduire une horloge commune et une validation de l’association. |
| La croix coupe-t-elle un appel ? | `host.rs` route la fermeture vers `exit`. `commands.rs` refuse de quitter si `busy`, ce qui inclut la capture. Au repos elle quitte. | La protection existe. Rendre l’effet explicite, conserver une voie de retour visible et tester aussi Alt+F4, la pause et la finalisation. |

## 2. Cartographie de l’existant

Inventaire des 52 fichiers Rust sous `src/`, y compris les modules de déclaration et les tests. Les chemins suivants sont relatifs à ce dossier. L’exécutable Cargo unique utilise Rust 2021, les API Windows, Serde et des outils locaux. `build.rs` produit l’icône multirésolution à partir de `brand.rs` et intègre les ressources Windows. `Cargo.lock` fixe les dépendances Rust. Aucun pilote SQLite dans `Cargo.toml`.

| Zone | Responsabilités et couplages |
| --- | --- |
| `main.rs` | Démarrage, choix du répertoire, état partagé `Studio`, sélection et insertion, préparation du montage, mode `--preview`, tests d’intégration. |
| `platform/host.rs`, `host/{frame,dialog,inline}.rs` | Fenêtres et boucle de messages Win32, DPI, raccourcis, presse-papiers, file de commandes, cadre, dialogues et champ EDIT superposé. Écriture après 650 ms d’inactivité et à la sortie du champ. |
| `presentation/paint.rs`, `paint/{theme,icons}.rs` | Canevas GDI, mesure, découpe, couleurs, symboles, régions cliquables et PNG. |
| `presentation/ui.rs` et `ui/` | Composition et liste des réunions. `desktop`, `sidebar`, `dashboard`, `documents`, `session` gèrent la navigation et l’édition. `record`, `mini`, `meeting`, `editor` couvrent capture et consultation. `tasks`, `planning`, `memory`, `exports`, `settings` couvrent suivi et outils. |
| `application/` | `commands` distribue des chaînes de commande. `desktop` gère onglets, historique et notes de séance. `documents` modifie pages et blocs. `tasks` et `planning` pilotent les fiches et rappels. `jobs` lance les traitements et applique leurs résultats. |
| `domain/data.rs` et `domain/data/` | État sérialisé et clés. `storage`, `migration`, `history` assurent la conservation. `documents`, `tasks`, `planning` portent les règles. `retrieval` classe les extraits. `exports` produit notamment Markdown, DOCX, CSV et XLSX. |
| `media/` | `capture` ouvre les deux flux WASAPI, les synchronise et produit le WAV. `capture/screen` gère PNG, vidéo et assemblage. `edit` analyse les repères, calcule les crêtes, lit et exporte les coupes et sous-titres. |
| `services/` | `engines` détecte, télécharge et contrôle les composants. `speech` décode, découpe, invoque Whisper et rapproche les sous-titres. `speech/tests` couvre notamment chevauchements, graphies et silence. `ai` construit les requêtes, valide les réponses et les citations. |

### Schéma persistant actuel

`%LOCALAPPDATA%\AppelStudio\Rust\studio.json` contient les métadonnées. Les fichiers médias sont séparés. Un chemin peut pointer vers l’ancienne arborescence.

| Objet | Champs et liens déterminants |
| --- | --- |
| Store | `desktop_layout`, `pages[]`, `notebook` (exigences, suivi), `personal` (Meeting spécial), `meetings[]`, `prefs` (langues, glossaire, propriétaire, contexte, Mini, thème, mode). |
| Document | Titre, blocs ordonnés (type, texte, coche), parent par **indice**, favori, largeur, icône, date de modification, corbeille, liste d’identifiants de réunions. SessionNote facultative avec date et heure locales, notes, nom et participants en texte libre. Une page peut lier plusieurs enregistrements. |
| Meeting | ID texte, titre, date texte, transcription, chemin média facultatif, clips, brief facultatif, historique, actions manuelles, dictionnaires de plans et statuts, indicateur de démo. Clip contient début en secondes, texte et coupe. |
| Brief et Revision | Langue, résumé, points, décisions et questions en chaînes, actions structurées. Dix briefs antérieurs au maximum. L’horodatage historique jour/mois et heure ne contient pas l’année. Restaurer ne restaure ni montage ni transcription. |
| Action et Plan | Titre, responsable, échéance facultative, citation et attribution personnelle. Clé calculée sur responsable et titre normalisés, préfixée par la longueur du responsable. Plan contient priorité, catégorie, début, fin, alarme, indicateur de notification, exigences et suivi. Dates de plan locales sans fuseau. |

Les onglets, la progression, les échanges IA (dix au maximum), les piles d’annulation et les événements en transit vivent en mémoire. `Brief` et `Action` sont définis dans le service IA et `Clip` dans le montage. Une évolution des formats de ces composants touche donc aussi la lecture du disque.

### Lecture et sauvegarde

1. `storage.rs::load_snapshot` lit le fichier principal. Si celui-ci est présent mais invalide, le chargement s’arrête. La copie `studio-precedent.json` est lue automatiquement si le principal est absent.
2. En l’absence des deux, l’import historique consulte le dossier parent, notamment `reunions.json`, `suivi-pro.json`, `mode-pro.txt` et `Montages`. Il vérifie l’empreinte des montages, reconstruit les chemins des médias et ignore les démos historiques. Le chargement convertit l’ancien état Urgent en priorité.
3. Une sauvegarde sérialise tout le magasin dans un temporaire synchronisé. Elle relit et désérialise l’ancien fichier avant rotation, puis remplace le principal. Les médias restent hors de cette rotation. Détail à tester lors de la migration, le lecteur accepte un BOM UTF-8 alors que la validation avant rotation désérialise directement les octets.

## 3. Parcours d’une réunion

1. **Démarrage.** Un clic devient une commande via la boucle Windows. `Studio::record` vérifie les sources et le dossier, propose un repli si une source ou FFmpeg manque et attend une confirmation. Le choix de la page est mémorisé dans `record_doc`.
2. **Acquisition.** Les deux entrées sont alignées sur une horloge commune puis mélangées en mono 16 kHz. La pause est retranchée. Le WAV est écrit progressivement, son en-tête actualisé environ toutes les 500 ms et les données synchronisées en fin de capture. En vidéo, FFmpeg suit la progression audio et assemble un MP4. Un échec d’assemblage peut laisser un WAV exploitable.
3. **Direct.** Le minuteur de 140 ms appelle `tick`. Un traitement auxiliaire limité par `live_busy` produit des extraits et éventuellement un résumé. Le champ d’affichage peut recevoir successivement les deux. Le direct ne constitue pas la transcription finale.
4. **Fin.** `job` envoie `Done::Recorded` via le canal. `finish` appelle `add_to_page`, insère la réunion en tête, relie son ID à la page et sauvegarde avant transcription. Si les moteurs audio manquent, l’utilisateur peut préparer les moteurs et relancer. Une interruption avant cette insertion peut laisser un média sans fiche.
5. **Transcription.** Whisper travaille par morceaux. Les objets `Cue` issus du SRT disposent de bornes plus fines que le texte final. `Transcript::finish` écrit le début à la seconde. `Done::Text` régénère les clips, archive le brief précédent, sauvegarde puis peut démarrer l’analyse. Le caractère de contrôle initial dans le résultat signale l’enchaînement automatique.
6. **Analyse et tâches.** L’analyse utilise le montage conservé ou le texte. Ollama reçoit les requêtes sur la boucle locale. `ai.rs::validate` contrôle les citations des décisions et des actions, certaines négations, les propriétaires et les dates. Le résumé et chaque chiffre ne disposent pas tous d’une preuve structurée. `Meeting::actions` enchaîne directement les actions du brief et les manuelles. Remplacer le brief peut donc faire disparaître des tâches de la vue courante.
7. **Recherche et suivi.** Ctrl+K parcourt les textes en mémoire. La Mémoire IA classe des extraits lexicaux, vérifie des références numérotées et peut refuser une réponse. La question depuis une page utilise ses notes et sa dernière transcription. Les rappels sont sondés toutes les dix secondes tant que le processus tourne.

## 4. Risques et priorités

Les risques ci-dessous sont déduits des chemins de code. Aucune perte de données réelle n’a été reproduite sur le poste.

| Priorité | Risque et raison | Réduction proposée et essai de contrôle |
| --- | --- | --- |
| P0 | Sauvegarde complète et rotation d’une seule génération. Un état valide mais incomplet peut finir par remplacer la copie. Les fichiers et le JSON ne sont pas transactionnels ensemble. | Sauvegarde indépendante vérifiée, journal de migration et de finalisation, rapprochement des médias orphelins. Interrompre l’import à chaque étape et rouvrir. |
| P0 | Une tâche issue du brief dépend du titre et du responsable. Une reformulation peut dissocier son plan ou rattacher un ancien statut à un homonyme. | Identité propre à la tâche, versions de preuve, conservation des entrées sans correspondance. Tester deux engagements identiques à des minutes différentes et une régénération. |
| P0 | L’écran principal peut contenir d’autres fenêtres et notifications. Images, texte OCR, miniatures, index et sauvegardes peuvent survivre séparément. | Activation explicite, exclusions avant écriture, arrêt si la zone autorisée est incertaine, indicateur et purge des dérivés. Tester fenêtres superposées et notifications fictives. Documenter la durée de vie des sauvegardes déjà exportées. |
| P1 | `job_index`, `busy` et l’annulation sont globaux. Les événements de direct ne portent pas d’identité de séance. Le garde actuel limite les écritures concurrentes, mais une future file et les retours tardifs peuvent viser une autre sélection. | Adresser chaque résultat par UUID de réunion, opération et révision. Écarter un résultat périmé. Simuler annulation, changement d’onglet, insertion en tête et reprise. |
| P1 | `timeline()` appelle durée et crêtes sur le fil UI. Import de média, PNG, exports de données, recherche, sauvegarde et rotation peuvent aussi bloquer. Le rendu parcourt des collections. | Travaux longs via `Studio::job` et canaux, lectures paginées, cache borné, écriture sérialisée et acquittée. Mesurer les pauses avec 500 réunions et un média long. |
| P1 | Dates soumises par le modèle puis filtrées par `supported_date`. Le filtre reconnaît notamment demain, après-demain et certains jours dans les sept jours suivants. Il ne tranche pas toutes les corrections et ambiguïtés. | Conserver phrase, base temporelle, règle et confirmation. Tester vendredi même, fin de mois, négation, changement d’année et réunion passée minuit. |
| P1 | Un repère retrouvé par recherche textuelle peut être faux. L’ancienne date de révision ne donne pas l’année. La source audio ne garantit pas l’identité vocale (écho, plusieurs personnes par micro). | Conserver preuves originales, plages, provenance et degré de précision. Ne déduire ni identité certaine ni année historique. |
| P2 | Une alarme est marquée avant affichage du dialogue. Une fermeture peut interrompre la notification. L’ordinateur éteint ne peut exécuter le rappel. | Distinguer planifié, présenté, acquitté. Tester fermeture, veille, reprise et changement d’heure. Démarrage en zone de notification sur choix explicite. |

### Décision de rendu proposée

Conserver Win32 et GDI, avec les contrôles natifs déjà utilisés pour la saisie. Les lignes dessinées sont des rectangles de clic recalculés, sans arbre automatique de contrôles accessibles. Une grille de PNG décodés à chaque peinture, une forme d’onde recalculée pendant la lecture ou des chaînes arabes mesurées différemment du dessin bloqueraient ou décaleraient l’interaction. Le drapeau `DT_RTLREADING` existe déjà. Il faut vérifier les phrases mêlant heures, ponctuation, français et arabe en lecture **et** en édition.

Prototyper une grille limitée aux vignettes visibles, un cache avec plafond mémoire et des crêtes précalculées. Ne repeindre que la zone du curseur. Exposer noms, rôles, états et focus au clavier puis à UI Automation. Mesurer à 100, 150 et 200 % sur deux thèmes. Si les objectifs échouent, rédiger avant tout remplacement une ADR comparant optimisation GDI, contrôles Win32 et Direct2D/DirectWrite pour les seules surfaces concernées. Aucun changement de technologie décidé.

## 5. Plan soumis à validation

Estimation en **jours-personne** pour un développeur Rust/Windows expérimenté, incluant tests, documentation et revue visuelle à chaque étape. Les fourchettes couvrent une première livraison fonctionnelle, avec les options locales indiquées. Elles ne constituent pas une date de livraison. Les délais d’obtention du certificat, d’accès à plusieurs machines et de validation utilisateur sont exclus. Réestimer après le premier import et les essais audio/OCR.

| Phase | Charge | Dépendance principale | Résultat à valider |
| --- | ---: | --- | --- |
| 1. Stockage | 18–28 | Accord sur le plan | Reprise réversible et restauration testée |
| 2. Audio et brief | 20–32 | Identités et journal | Traitements relançables, segments et preuves |
| 3. Captures | 15–25 | Horloge et segments | Image autorisée, indexée, liée, supprimable |
| 4. Tâches | 12–20 | Preuves texte et image | Validation et échéances vérifiables |
| 5. Historique | 15–25 | Index et tâches stables | Projets et recherches traçables |
| 6. Interface | 20–32 | Services des phases 1 à 5 | Parcours complets utilisables au clavier |
| 7. Fiabilité et diffusion | 15–25 | Parcours intégrés | Récupération, exports, installation et recette |
| **Total restant** | **115–187** | Phases successives | Environ 23 à 38 semaines de cinq jours à temps plein |

### Phase 1 — Rendre la migration réversible

1. **Inventaire et sauvegarde.** Définir une interface de stockage entre les commandes et les données. Construire des jeux fictifs pour chacune des deux générations de JSON, les fichiers annexes et les médias. Avant conversion, créer une copie indépendante avec manifeste, tailles et SHA-256. Si la copie ne peut être vérifiée, arrêter. Ne jamais réécrire les sources. Respecter l’ordre de priorité actuel et proposer l’import historique séparé si les deux bibliothèques existent.
2. **Schéma.** Utiliser rusqlite, WAL, clés étrangères, migrations versionnées et FTS5. Séparer projets, séries, participants et relations, réunions, pistes, segments, corrections, chapitres, captures, marqueurs, décisions, questions, risques, tâches, relations de preuve et versions de brief. Inclure pages, blocs ordonnés, corbeille, préférences, carnet, plans, alertes, état des traitements et échanges. UUID pour chaque entité, conservation des anciens identifiants et valeurs par défaut explicites.
3. **Conversion.** Dans une base provisoire, construire les tables de correspondance avant de relier parents, pages et réunions. Préserver ordre, favoris, tâches personnelles, statuts, coupes, versions et citations. Migrer les actions existantes visibles comme acceptées avec origine historique, sans dupliquer celles des anciens briefs. Archiver les clés orphelines pour examen. Ne pas fabriquer de temps de fin ou de locuteur. Signaler doublons d’ID, liens cassés et fichiers absents. Ne pas les effacer.
4. **Bascule.** Contrôler intégrité SQLite, relations, effectifs et contenu décodé, y compris arabe et données historiques. Publier la base une fois refermée et consolidée, avec témoin de migration achevée. Réouverture idempotente. En cas d’échec, conserver la base provisoire à part et proposer le retour à la copie. Après de nouvelles écritures SQLite, sauvegarder aussi cet état avant tout retour pour éviter une perte silencieuse.
5. **Exploitation.** Écrivain unique, accès en arrière-plan et lectures par page. Export ZIP sur instantané cohérent incluant les changements du WAL et les médias référencés. Restaurer dans un dossier isolé, vérifier manifeste, chemins et empreintes avant remplacement. Rétention désactivée par défaut, avec simulation et contrôle des liens partagés. Pour le chiffrement facultatif, évaluer une base chiffrée compatible FTS5 et une clé protégée par DPAPI. Inclure journaux, index, médias, caches et portabilité des archives dans la décision. DPAPI sur la clé seule ne chiffre pas les fichiers.

**Sortie** — Tester les deux imports, BOM, principal corrompu, doublons, média absent, disque plein, interruption, double lancement de migration et restauration sur profil vierge. Sur 500 réunions fictives, publier machine, volumes, ouverture à froid, mémoire et latence. Cibles proposées après chargement, au 95e centile, moins de 100 ms pour réagir à une saisie et 300 ms pour les premiers résultats. Aucune mesure de charge effectuée en phase 0.

### Phase 2 — Audio, traitements et brief vérifiable

- Écrire séparément micro et boucle PC sur la même horloge d’échantillons, avec silence pour les absences et pauses exclues. Conserver un mix compatible. Transcrire par piste puis fusionner sans perdre les chevauchements. Afficher « Moi » et « Interlocuteurs » comme indications de canal modifiables. Évaluer séparément la diarisation locale ONNX ou sherpa-onnx.
- Conserver début et fin en millisecondes, langue, piste, original et révisions. Le raccourci global Ctrl+Maj+M et le bouton Marqueur utilisent cette horloge. Prévoir le conflit de raccourci. Un marqueur augmente la priorité de relecture, sans valider le contenu.
- Créer une file persistante à un traitement lourd à la fois au départ. Distinguer brouillon sans média, fichier absent, moteur requis, attente, traitement, texte seul, prêt, erreur et annulation. Sauvegarder les étapes, réessayer sans dupliquer et proposer « Tout transcrire ». Isoler le direct temporaire de la transcription de référence.
- Avant toute analyse, filtrer parole insuffisante et texte pauvre par seuil configurable. Afficher « Enregistrement trop court pour un compte rendu » et conserver le texte. Pour le brief v2, relier chaque titre suggéré, résumé court ou détaillé, chapitre, point clé, décision, question, risque, action, chiffre et date à des extraits. Contrôler les valeurs et la portée des négations. Écarter ou signaler « non vérifié » si nécessaire. Conserver les titres manuels et distinguer les homonymes.
- Détecter RAM, GPU, espace utilisé et disponibilité réelle de chaque moteur. Proposer profils léger et précision, avec taille avant téléchargement. Adapter le contrôle actuel du poids du modèle. Garder les requêtes IA locales et les accès externes hors téléchargement désactivés par défaut.

**Sortie** — Comparer pistes synthétiques à 44,1 et 48 kHz, écho, silence, pause et perte de source. Tester segment corrigé, enregistrement court, marqueur, moteur absent et reprise après interruption. Mesurer la dérive sur dix minutes et publier les écarts.

### Phase 3 — Écran et OCR

- Exiger l’activation du mode choisi, indicateur permanent et exclusions avant acquisition. Commencer par le bouton et le raccourci, puis ajouter périodicité, changement de fenêtre et changement de scène avec seuil perceptuel et délai minimal. Suspendre les acquisitions pendant la pause. Une fenêtre exclue visible impose de masquer sa zone ou d’ignorer l’image, y compris pour la vidéo.
- Ranger originaux PNG/WebP et miniatures par réunion, dédoublonner sans perdre les instants de consultation. Conserver source, empreinte, temps audio et droits de suppression. Associer d’abord par intervalle, ensuite par proximité bornée. Autoriser l’absence de lien et la correction manuelle.
- Comparer Windows.Media.Ocr et Tesseract sur les mêmes diapositives FR, EN et AR. Mesurer erreurs de caractères, chiffres exacts, latence, mémoire et disponibilité hors ligne. Documenter le choix après mesures. Indexer l’OCR avec provenance. Légende vision locale facultative via Ollama, distincte du texte lu et exclue des preuves automatiques.

**Sortie** — Vérifier répétition de scène, changement pendant pause, fenêtre interdite, capture sans OCR et suppression individuelle des dérivés. Un chiffre doit être retrouvable et ouvrir la bonne diapositive avec son passage.

### Phase 4 — Tâches fiables

- Séparer proposition et tâche acceptée. Conserver la décision humaine, y compris les rejets, lors des régénérations. Proposer accepter, modifier, rejeter ou fusionner, individuellement et par lot. Une proposition en attente ne déclenche ni alarme ni retard. Les tâches saisies directement sont acceptées.
- Séparer l’état d’avancement de l’indicateur calculé de retard. Ce dernier exige une tâche ouverte et une échéance confirmée strictement antérieure au jour local. Aucun créneau ni rappel ne crée d’échéance. Sans date explicite, valeur vide et priorité Flexible par défaut. Conserver l’ancien libellé manuel « En retard » dans l’historique pour révision.
- Résoudre les dates à partir de la réunion en conservant la formulation originale. Par défaut, « vendredi prochain » signifie le premier vendredi strictement suivant, « fin du mois » le dernier jour du mois de référence. Proposer la date pour confirmation en cas de doute. Tester français, darija arabe et translittérée, anglais, jours corrigés ou annulés.
- Réutiliser les IDs des preuves, puis comparer citation, segments, titre normalisé et responsable. Si plusieurs correspondances sont plausibles, présenter « doublon possible ». Préserver les modifications, le statut, les notes et les alarmes. Ajouter sous-tâches, projet, regroupements et export CSV enrichi et ICS avec identifiant stable.

**Sortie** — Deux formulations de la même promesse gardent une seule fiche après validation. Deux promesses identiques à des instants distincts restent séparables. Une tâche sans date reste sans retard le lendemain. Depuis la fiche, ouvrir la réunion, la citation, le son à l’instant original et les images liées.

### Phase 5 — Historique et recherche

- Construire une chronologie par réunion. Distinguer les instants du média (segments, chapitres, captures, marqueurs, décisions) et les événements ultérieurs datés (acceptation, évolution des tâches, révisions du brief). Ne pas attribuer une minute audio à une modification faite après l’appel.
- Relier séries et projets. Présenter décisions, tâches reportées, progression et « Depuis la dernière réunion » en utilisant la réunion antérieure de la même série. Produire localement un bilan hebdomadaire des réunions, décisions, tâches terminées et retards.
- Alimenter FTS5 pour pages, notes, transcriptions, OCR, décisions et tâches. Ctrl+K combine extraits et filtres date, projet, statut et captures. Préserver le texte d’origine lors de la normalisation FR/AR. Évaluer des embeddings Ollama locaux facultatifs sur un jeu de requêtes avant activation.
- Conserver les échanges et références par UUID avec effacement possible. Vérifier chaque fait et la citation avant affichage. Si la source a disparu, ne plus la présenter comme vérifiable. En l’absence de preuve, répondre « Je ne trouve pas de source vérifiable ».

**Sortie** — Redémarrer, retrouver une réponse, ouvrir ses sources, corriger puis supprimer une source et contrôler l’invalidation. Tester deux séries homonymes, un projet sans antécédent, la recherche mixte et le parcours sans modèle.

### Phase 6 — Parcours Windows

Des commandes minimales accompagnent les phases précédentes pour permettre leur recette. Cette phase harmonise les écrans et leurs interactions.

| Écran | Changement attendu |
| --- | --- |
| Accueil | Cartes différenciées par titre, date, durée, statut, miniature autorisée et résumé. Accès à À valider, En retard, Aujourd’hui et Dernières décisions. |
| Réunions | Filtres de statut, date, projet, images et tâches ouvertes. Tri, durée, participants, compteurs, motif de blocage et relance. Sélection multiple avec transcription, fusion prévisualisée et suppression réversible. |
| Fiche | En-tête projet, participants, durée et langue. Onglets Brief, Transcription, Actions, Captures, Chronologie, Médias. Lecteur intégré avec vitesse, forme d’onde, curseur et repères cliquables. Différencier horloge d’origine et montage. Recherche interne, correction et régénération. Galerie plein écran, OCR, légende et création de tâche. |
| Mes tâches | Source et minute, responsable, échéance, filtres projet et réunion. Volet de preuve avec citation, extrait audio et captures. Même calcul de retard dans table, Kanban, calendrier et exports. |
| Enregistrer et Mini Studio | Choix de capture, consentement saisi par l’utilisateur, minuteur, niveaux, compteur d’images, transcription récente, pause, marqueur et capture. Pendant l’appel, la croix du Mini revient au Studio avec indicateur actif. |
| Paramètres | Profils, état des moteurs, capture, exclusions, rétention, espace, sauvegarde et restauration. |

**Sortie** — Parcours clavier complet avec focus visible, narration des commandes, deux thèmes, haut DPI, taille minimale, zoom, titres longs, arabe et chiffres mixtes. État vide ou erreur avec action adaptée. Examiner les PNG et les interactions natives réelles, y compris lecteur et fermeture pendant capture.

### Phase 7 — Fiabilité et distribution

- Étendre les points de reprise WAV déjà présents. Vérifier l’espace avant et pendant la capture, rapprocher les fichiers partiels au redémarrage et préserver l’audio en cas d’échec vidéo. Simuler panne, manque d’espace et arrêt pendant assemblage sur répertoire temporaire.
- Ajouter une zone de notification avec démarrage automatique facultatif, distinction entre masquer et quitter, rattrapage et dédoublonnage des rappels. Import ICS local, fuseaux, participants, mise à jour par UID et export des tâches.
- Réutiliser Markdown et DOCX. Ajouter PDF natif, JSON versionné et ZIP de réunion avec preuves, transcription et médias choisis. Vérifier polices arabes, liens, fichiers manquants et absence d’éléments exclus.
- Automatiser le contrôle Windows sur GitHub Actions, publier les empreintes SHA-256 et préparer un installateur. Évaluer MSIX, WiX et Inno Setup selon droits nécessaires et mise à niveau. Signer avec un certificat autorisé et protéger les secrets hors du dépôt. Recherche de mise à jour uniquement si activée. Licence à choisir avec le propriétaire avant publication, description, sujets, captures fictives, journal des changements et guide de contribution.
- Constituer un corpus fictif FR, darija, EN et mixte avec textes de référence. Suivre taux d’erreur mot et caractère, noms, chiffres, dates, engagements manqués et fausses attributions. Versionner les paramètres et les résultats agrégés. Ne jamais journaliser les réunions personnelles.

**Sortie** — Installation et mise à niveau sur Windows propre avec conservation des données, restauration d’archive, vérification de signature, essais hors ligne et recette intégrée ci-dessous. Le certificat reste une dépendance externe à la signature.

## 6. Recette finale proposée

Préparer une réunion fictive de dix minutes, datée du lundi 14 décembre 2026 dans le jeu de test, avec deux sources isolées et un projet possédant déjà une réunion. Utiliser une horloge audio de référence, une diapositive « Budget validé 12 450 MAD » et une fenêtre factice exclue. Aucun contenu personnel nécessaire.

| Repère | Événement | Résultat attendu |
| --- | --- | --- |
| 01:00 | Micro, « J’enverrai le devis vendredi prochain » | Proposition avec citation et échéance proposée au 18 décembre 2026. |
| 02:30 | Affichage de la diapositive, décision orale confirmant le montant et marqueur | Image, texte OCR recherchable, montant exact, décision et repère reliés. Aucune image de la fenêtre exclue. |
| 02:45 | Son du PC, « Je préparerai le tableau du budget » | Deuxième proposition sans date. La capture liée est consultable si elle est encore affichée. |
| 03:00 | Micro, « غادي نصيفط التقرير غدا » | Troisième proposition avec texte original et échéance proposée au 15 décembre. |
| 04:00–10:00 | Pause et reprise, changement de fenêtre, échanges sans engagement supplémentaire | Temps sans dérive après reprise, titre pertinent, segments et canaux vérifiables. Une capture ne doit être liée à une action que si elle est pertinente. |
| Après arrêt | Accepter les trois propositions, modifier une fiche, régénérer, redémarrer | Trois tâches, aucun doublon, aucune échéance imaginaire, état et notes conservés. Les clics ouvrent les passages correspondants. La décision apparaît dans le projet. La question « Quel budget a été validé ? » conserve ses preuves après redémarrage. |

Répéter l’ouverture de l’ancien JSON sur copie isolée, puis comparer inventaire, relations et médias après restauration. Pour les anciens passages dépourvus de bornes, présenter la précision disponible. Ce scénario de dix minutes reste à exécuter après réalisation des phases.

## 7. Journal de phase 0

- Lecture du README, de l’architecture, du manifeste, du script Windows et parcours des modules. Les nombres de réunions et les cas personnels décrits dans la demande n’ont pas été vérifiés dans une bibliothèque réelle.
- Exécution hors ligne de `scripts/verify.ps1` le 15 décembre 2026. Format contrôlé par `cargo fmt --check`, Clippy sur toutes les cibles avec avertissements refusés, `cargo test --release --locked` **40 réussis, 0 échec**, compilation de distribution et génération des PNG par `--preview`. Examen visuel de `Reunions-1260`, `Brief-ary`, `Fiche-930` et `Mini-true`. Le texte arabe de démonstration est aligné à droite. Le titre latéral long est tronqué. La fiche fictive distingue priorité urgente, période et absence d’échéance.
- Ces contrôles couvrent l’existant, y compris migration historique sur données fictives, rendu de fenêtres masquées et mécanismes audio simulés. Ils ne mesurent pas la précision réelle de Whisper, le comportement d’Ollama, la charge à 500 réunions, les périphériques physiques ou l’OCR.
- Chaque phase suivante donnera lieu à des commits courts, une mise à jour du README et de l’architecture, un journal de choix, les tests ciblés et la vérification complète avec inspection des rendus. Une phase en échec reste ouverte.

**Point d’arrêt** — La validation demandée porte sur ce plan et sur l’ouverture de la phase 1 seulement. Aucune modification fonctionnelle n’est engagée.
