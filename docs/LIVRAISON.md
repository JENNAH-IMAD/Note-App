# Bilan local · Appel Studio 1.2.1

> Document d’archive : l’application s’appelait alors Appel Studio ; elle s’appelle aujourd’hui NoteAI. Certaines pages décrites ici (Mémoire IA, liaison avec le téléphone) ont été retirées depuis : voir le [README](../README.md) et le [journal des modifications](../CHANGELOG.md).

## Vérification du 17 décembre 2026

La capsule remplace automatiquement le Studio après confirmation. Le survol propose pause, reprise, arrêt, retour à la fenêtre et panneau détaillé. Sur téléphone, le chrono commande la capsule dans la page. Le [guide mobile](MOBILE.md) distingue les fonctionnalités locales et les services qui nécessitent le PC.

| Vérification | Résultat et périmètre |
| --- | --- |
| Rust et interface Windows | Format et Clippy sans avertissement. 62 tests standard réussis avec `APPEL_TEST_LINK=1`, dont fenêtres masquées, cibles des commandes, sélection multiple, persistance et conflits. 93 rendus de démonstration générés, contrôle visuel ciblé. |
| Tests complémentaires | OCR Windows sur image locale, lecteur multimédia et Whisper réussis. Les deux voix synthétiques au même instant conservent les mots « mardi » et « Friday » sur leurs pistes respectives en Mix Maroc. |
| Liaison navigateur et PC | Requêtes HTTP locales sur une bibliothèque SQLite isolée, note en arabe, transfert et relecture d’un fichier factice, contrôle des chemins, du code et de l’origine. |
| Interface web | Chromium et WebKit sous Windows. Création, recherche, sélection, corbeille, tâches, changement de thème et contrôle de largeur de 320 à 1 280 px. Dans Chromium, rechargement hors ligne et simulation du micro, du partage vidéo et du son. |

La liaison est désactivée par défaut. Les tests n’ont pas utilisé les réunions personnelles. Les scénarios restant à vérifier sont le fonctionnement sur téléphone physique et réseau HTTPS, les captures longues, le survol sur plusieurs écrans à différentes échelles et la qualité sur un corpus de darija annoté. La séparation micro et PC ne distingue pas les personnes partageant une sortie audio. Le mobile ne reproduit pas le montage vidéo ou les rappels Windows.

Pour reproduire la recette, utiliser Node.js 22, activer `$env:APPEL_TEST_LINK='1'` et exécuter `./scripts/verify.ps1`. Lancer ensuite `cargo test --release --locked -- --ignored --skip synthetic_split_whisper` puis `./scripts/test-voix.ps1` avec les voix et le modèle locaux. Pour le web, installer Playwright Core 1.62.1 avec ses navigateurs Chromium et WebKit, affecter le chemin du module à `PLAYWRIGHT_PATH`, puis lancer `node scripts/test-mobile.mjs`.

## Test de partage multiappareil

Avec Node.js 22.14 et Playwright Core 1.62.1, `node scripts/test-devices.mjs` lance le serveur sur une base isolée, puis simule un ordinateur, un iPhone 13 et un Pixel 5. Il contrôle les icônes PNG, le dialogue d’installation, la création et la modification croisée, le refus des versions obsolètes, les octets reçus en lecture et la suppression groupée. Tests sur la boucle locale. L’installation système, le certificat réseau et les téléphones physiques restent à vérifier.

## Bilan précédent

Le 16 décembre 2026. Les sept phases ont donné lieu à des modifications vérifiées. La recette complète sur matériel reste ouverte. Voir aussi [l’audit préalable](AUDIT.md).

| Phase | Livré et contrôlé | Limite et prochaine vérification |
| --- | --- | --- |
| 1 · Bibliothèque | SQLite WAL et FTS5, sauvegarde et restauration séparée. Migration de 500 réunions fictives, vérification des liens, corruption détectée et ZIP relu. | Certaines lignes restent des documents JSON. Mesurer la latence des sauvegardes et recherches synchrones sur une grosse bibliothèque. Chiffrement et rétention automatique restent à ajouter. |
| 2 · Audio | Mixage, pistes séparées, file de transcription, segments, seuil avant synthèse. Tests locaux des médias et des citations. | Les noms de canaux ne distinguent pas les personnes sur une même piste. Tester le décalage réel, les changements de langue et les performances Whisper. Le titre est saisi à l’arrêt. Chapitres automatiques, résumé détaillé et confiance par élément restent incomplets. |
| 3 · Écran | Capture manuelle ou automatique, repères, détection de changements, OCR Windows. Le test local a lu 48200 sur une image générée en mémoire. | Les exclusions par titre ne garantissent pas la confidentialité des fenêtres superposées. Tester le partage réel, les langues OCR, le masquage et les autres moteurs. Pas de modèle de vision. |
| 4 · Tâches | Validation, fusion, refus, correction, dates relatives et statuts. Tests trilingues, conflits et régénération. | Vérifier les reformulations proches et les cas ambigus à la main. Compléter les sous-tâches et le rapprochement des responsables. |
| 5 · Historique | Projet et série par nom, recherche lexicale, dix échanges conservés. Relecture après redémarrage simulé et recherche du montant OCR. | Pas de recherche sémantique. Vérifier les homonymes et la navigation depuis les citations sur plusieurs projets réels. |
| 6 · Interface | Accueil, validation, chronologie, captures, écoute par extrait, Mini Studio. Rendus Windows examinés sur données fictives, y compris l’arabe. | Le brief affiche au plus six extraits par catégorie. Les risques sont repérés par mots-clés. Ajouter le réglage de la vitesse, les filtres, le clavier et UI Automation. |
| 7 · Distribution | Calendrier, PDF, ZIP, JSON, mode notification, récupération manuelle des WAV, installateur Inno Setup compilé. Tests de calendrier et de structure PDF. | Tester installation et désinstallation sur une machine vierge, panne en capture et récurrences ICS. Pas de signature, de mise à jour automatique ni de release distante. La licence de redistribution reste à choisir par le propriétaire. |

## Révision du 16 décembre 2026

La liste des notes repoussait les commandes de réunion sous le bord inférieur de la fenêtre. Les favoris masquaient aussi l’accès à Mémoire IA. La barre latérale réserve maintenant le défilement aux pages et aux favoris. Le scénario natif vérifie trois tailles de fenêtre avec 60 notes supplémentaires, les commandes de capture, la mise en favori, la duplication et la restauration.

La page de réunion rend les sources visibles et sépare les commandes de la zone de notes. Le diagnostic teste les périphériques et le stockage. Une capture en cours conserve ses sources. Pendant un traitement, certaines commandes restent visibles et indisponibles jusqu’à sa fin.

L’historique regroupe les médias locaux. Une note liée montre ses enregistrements. L’accueil et les pages de capture montrent les cinq derniers médias. Les tests vérifient les filtres audio et vidéo, les dates, les identifiants et le cas d’une recherche vide. Les fichiers importés ne fournissent pas nécessairement leur heure de création originale.

## Recette reproductible

- `scripts/verify.ps1` vérifie le format, Clippy avec avertissements bloquants, les tests en release, la compilation et des rendus de démonstration. Dernier passage local avec 60 tests réussis et 84 images produites.
- Deux essais supplémentaires de Whisper CLI sur des phrases générées par synthèse vocale ont réussi en anglais (Small) et français (Large v3). Ils ne testent pas les périphériques audio.
- Le test de lecture facultatif sur Windows a vérifié le WAV et le MP4 temporaires silencieux, la pause, la reprise, la recherche à 1,7 seconde, le changement d’image et la fin du fichier. La résolution de prévisualisation vidéo est de 1 024 × 576 à 15 images par seconde. Le média original est préservé.
- Le test OCR facultatif a été exécuté séparément avec succès. Voir [le guide](../CONTRIBUTING.md).
- `synthetic_meeting_review_and_reload` injecte trois segments en français, anglais et darija sur une durée logique de dix minutes. Il utilise une réponse de modèle simulée. Il vérifie le rattachement du repère et de la capture, la validation, le vendredi 18 décembre depuis le lundi 14, une échéance vide, le lendemain en darija, les statuts après régénération, la recherche et la persistance.
- Ce test ne fait pas tourner Whisper ni Ollama. Il ne remplace pas un corpus audio de référence, une mesure de taux d’erreur ou une réunion de dix minutes avec micro, sortie PC et écran. La bibliothèque personnelle n’a pas servi aux tests.

## Installation et retour arrière

1. Quitter Appel Studio, y compris dans la zone de notification. Copier le dossier `%LOCALAPPDATA%\AppelStudio` dans un emplacement privé.
2. Vérifier le SHA-256 du fichier téléchargé avec `Get-FileHash` et le comparer au manifeste fourni séparément. Installer ou utiliser l’exécutable portable.
3. Contrôler les pages, les réunions, les statuts et les médias. Créer une sauvegarde ZIP dans Paramètres. Les sauvegardes et exports peuvent contenir des chemins locaux et des informations sensibles.
4. En cas de problème, quitter l’application et conserver le nouveau dossier séparément avant de remettre la copie antérieure et l’ancien exécutable. Les modifications faites après la migration ne seront pas présentes dans l’ancien JSON.

## Vérification du 16 décembre · Mini Studio

Les 54 tests standard et les trois essais locaux supplémentaires ont réussi. Le script de vérification contrôle la présence des rendus clés. Une sélection des 80 images a également été examinée visuellement.

| Zone | Contrôle réalisé |
| --- | --- |
| Mini Studio | Huit combinaisons de sources, au repos et pendant un traitement. Zones cliquables et disponibilité de l’enregistrement. |
| Fenêtres | Annulation de la confirmation avec et sans avertissement sur des fenêtres Windows masquées. Rendus clairs et sombres, état actif et pause simulés. |
| Menus | Mesure et dessin des lignes à 100 %, 150 % et 200 %. |
| Réunions | Historique, séquences, mixage, synchronisation, lecture de médias de test et OCR sur image générée. |
| Organisation | Notes indépendantes, historique, restauration, tâches, rappels et calendrier. |

Cette passe ne valide pas les périphériques réels, une réunion longue, la qualité de transcription en direct ni l’installation sur une autre machine.

## Transcription et notes · 16 décembre

- La fenêtre « Mes notes » a été vérifiée avec les boutons directs et les trois modèles. Les tests contrôlent les cibles à 914 et 1150 pixels de large, l’ouverture de l’éditeur, la suppression réversible et la création d’une réunion.
- Les tests de segmentation vérifient la continuité du signal en mode Mix Maroc, le maintien des mots identiques entre canaux et la séparation entre résumé et transcription.
- Le test facultatif `scripts/test-voix.ps1` utilise les voix Windows Hortense et David avec Whisper Large v3 local. Les deux phrases fictives alignées à zéro ont été reconnues intégralement en français et en anglais. Le traitement a duré environ 49 secondes, chargement compris.
- Aucun enregistrement personnel n’a servi au test. La qualité en darija marocaine spontanée reste à mesurer. Les voix déjà mélangées sur une seule piste ne sont pas isolées.

## Corbeille · 16 décembre

57 tests standard et deux essais supplémentaires (OCR et lecture) réussis. Vérifications sur bases temporaires de la suppression dans SQLite, de la relecture après suppression de la dernière note, de l’annulation, de la conservation des sous-pages et des liens, du réindexage des onglets et du retour à l’état initial en cas d’échec d’écriture. Contrôle visuel en thème sombre à 930 pixels et clair à 1300 pixels. Les copies de sauvegarde antérieures restent inchangées.

## Voyant et transcription · 16 décembre

Les 60 tests standard et les trois essais complémentaires ont réussi. Le contrôle des pixels du Mini Studio vérifie que le halo change de taille, que son centre reste visible et que la pause reste fixe. Les vues de réunion et de capture ont été examinées à 930 pixels.

Les tests audio couvrent la préservation de la durée, le gain local après une crête, les corrections arabes vocalisées et la sélection des lacunes pour le second passage. Les deux phrases de synthèse française et anglaise ont été transcrites sur des pistes simultanées par Whisper Large v3 en 47,64 secondes. Cet essai ne mesure ni le taux d’erreur en darija et en arabe ni l’amélioration sur une réunion réelle.
