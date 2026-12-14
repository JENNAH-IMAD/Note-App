# Appel Studio 1.2.1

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

## Chemin d’une opération

Un écran associe un identifiant de commande à une zone interactive. La fenêtre Windows place la commande dans une file. Studio::act la traite sur le fil de l’interface. Les traitements longs lancés par Studio::job communiquent par canal avec Studio::tick. Studio::finish applique les résultats au modèle et enregistre les changements.

Les écrans partagent encore Studio. Les modules Rust permettent de localiser les changements, sans imposer une isolation complète des dépendances. Les modèles Action et Brief sont définis dans services/ai.rs et Clip dans media/edit.rs.

## Planification et rappels

Le modèle `Plan` de `domain/data/planning.rs` regroupe priorité, catégorie, début, fin, rappel ponctuel et deux champs de notes. `Store.notebook` accueille les notes générales. `Meeting.plans` conserve chaque fiche sous la même clé normalisée que son statut. L’édition manuelle du titre ou du responsable déplace les deux entrées. Au chargement, les anciens statuts Urgent sont convertis en priorité. Les actions issues d’un brief régénéré ne retrouvent leur fiche que si la clé reste identique.

`application/planning.rs` pilote les commandes et interroge les rappels toutes les dix secondes via la boucle Windows. L’heure est locale. Les tâches terminées et les rappels déjà signalés sont exclus. L’application sauvegarde l’état avant d’ouvrir la fenêtre de rappel sur un fil séparé. Un rappel passé pendant la fermeture est traité au lancement suivant. Le calendrier utilise le même prédicat d’appartenance à un jour pour le compteur et le détail.

## Capture Windows

`media/capture.rs` ouvre indépendamment les sources WASAPI sélectionnées lors du diagnostic, sans démarrer de flux. Le test manuel vérifie aussi le chemin d’écriture avec un WAV de silence dans un dossier temporaire. Après confirmation, le traitement démarre les flux, crée le WAV puis signale le démarrage à l’interface. `application/jobs.rs` sauvegarde la réunion avant de lancer la transcription si les moteurs audio sont présents. Le montage vidéo est isolé dans `media/capture/screen.rs`.

## Données et compatibilité

Store::load relit les données existantes. Tout nouveau champ persistant doit avoir une valeur par défaut pour les documents antérieurs. Store::save valide la version précédente avant rotation et utilise un fichier temporaire. L’historique concerne les briefs. Les fichiers audio ou vidéo ne sont pas versionnés. Les tâches personnelles utilisent une collection séparée des réunions affichées.

## Vérification sur Windows

Installer Rust stable MSVC, les composants rustfmt et clippy, Visual Studio Build Tools avec C++ et le SDK Windows. Exécuter `./scripts/verify.ps1` depuis PowerShell. Les tests et les aperçus utilisent des données fictives. Examiner les PNG produits et vérifier séparément les périphériques, les moteurs et la prise en charge des différents DPI sur le poste cible.
