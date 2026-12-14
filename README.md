# Appel Studio 1.2.1 • Windows x64

Appel Studio combine la capture audio et vidéo, les comptes rendus de réunions et la planification des tâches sur Windows. Les notes et les rappels fonctionnent sans modèle d’IA.

## Organiser ses tâches

Dans **Mes tâches**, utilise **Nouvelle tâche** ou **Ctrl+N** pour créer une tâche personnelle ou liée à une réunion. Le responsable et l’échéance sont facultatifs. Depuis la liste ou le Kanban, ouvre **Fiche et notes** pour la compléter.

- **Priorité** permet de choisir Urgente, P1 (en premier), P2 (ensuite) ou Flexible. Le statut suit l’avancement indépendamment de la priorité. L’ancien statut Urgent est repris comme priorité.
- **Type de tâche** accepte une catégorie libre, par exemple Appel ou Livraison.
- **Période de réalisation** définit le début et la fin facultative. Saisis une heure locale au format `AAAA-MM-JJ HH:MM`, par exemple `2026-12-18 14:30`. Efface le début pour retirer le créneau. L’échéance reste indépendante.
- **Alarme** propose le début du créneau ou dix minutes avant si ces horaires sont à venir. Une date et une heure personnalisées sont aussi possibles. Le rappel est ponctuel, à heure fixe. Si tu déplaces la tâche, vérifie son rappel. Terminer la tâche le désactive.
- **Exigences** regroupe les objectifs, les livrables et les contraintes. **Suivi** conserve les décisions, les obstacles et les prochaines étapes. L’onglet **Notes** offre les mêmes rubriques pour le carnet général.
- **Calendrier** indique le nombre de tâches par jour. Un clic affiche les tâches du jour et propose cette date comme échéance pour une nouvelle tâche. Les tâches s’affichent sur toute leur période, le jour de l’échéance et celui du rappel, une seule fois par jour.

Laisse Appel Studio ou Mini Studio ouvert pour voir le rappel Windows à l’heure prévue. Le son dépend des réglages système. Si le PC est en veille ou que le Studio est fermé, les rappels échus des tâches ouvertes sont regroupés à la reprise ou au prochain lancement. Aucun service en arrière-plan n’est installé.

## Si la capture ne démarre pas

Ouvre **Capture → Tester les sources** pour vérifier le microphone, la sortie du PC, l’écriture d’un WAV temporaire de silence et la disponibilité de FFmpeg. Le test ne prélève aucun échantillon audio. Vérifie le périphérique par défaut et les autorisations du micro dans Windows en cas d’erreur.

Pour démarrer, active au moins une source et confirme la sélection dans la fenêtre Windows. Si une seule source est disponible, la confirmation précise laquelle sera utilisée. Sans FFmpeg, l’application propose l’audio seul. La réunion est sauvegardée avant la transcription. Si les moteurs audio manquent, prépare-les dans Réglages puis ouvre la réunion pour la transcrire. **Dossier des médias** permet de retrouver le fichier.

## Fenêtre et Mini Studio

Le bouton Mini Studio en bas du menu affiche la barre flottante à la place du Studio. Ctrl+M bascule dans les deux sens. Dans la barre, clique sur la flèche sortant du carré ou appuie sur Échap pour revenir à la fenêtre principale. Le chevron déplie les réglages. La croix quitte l’application. Arrête la capture ou termine le traitement en cours avant de quitter.

## Nouveautés

- L'accueil donne accès aux dernières réunions et aux tâches ouvertes ou urgentes. L'exemple Studio Atlas est exclu des compteurs. Réduire le menu libère de la place pour le texte.
- Dans Réglages, choisis le thème clair ou sombre. Les dialogues internes suivent le thème. La confirmation de capture, les rappels, les sélecteurs de fichiers et les menus contextuels gardent le style de Windows.
- Dans Mes tâches, le bouton du statut ouvre un menu. Le Kanban regroupe les états en trois colonnes. Modifier la tâche permet de renommer, de réattribuer ou de supprimer une tâche manuelle.
- Mémoire IA garde les dix dernières questions avec leur réponse et les passages proposés pendant la session. Fermer complètement l'application efface cet historique.
- Avant de revenir à une ancienne version, sauvegarde le dossier de données. La version 1.1 ignore les nouvelles propriétés et peut les perdre en sauvegardant.

## Choisir les langues

Dans Réunions, choisir la langue sur la ligne du brief. La même préférence se trouve dans Mini Studio et Réglages. Le choix est enregistré pour les prochaines générations. Pour un ancien compte rendu, sélectionner Régénérer. Cette opération remplace le brief après réussite et ne modifie pas la transcription. Vérifier ensuite les fiches et les statuts des actions dont le titre ou le responsable a changé. Une action régénérée sous un autre nom peut être traitée comme une nouvelle tâche. La réunion fictive propose des exemples préécrits dans chaque langue.

- Darija, Français et English demandent un compte rendu dans une seule langue, même pour un appel multilingue. Un contrôle heuristique repère certains mélanges et demande une nouvelle génération au modèle. Il peut se tromper sur les phrases courtes, les noms étrangers ou le dialecte.
- Mixte suit les langues réellement parlées et peut conserver les changements de langue. Les titres sont en français. Aucune traduction parallèle systématique.
- Les citations restent dans la langue originale dans Actions, les documents et la mémoire. La transcription en direct peut donc être multilingue avant le brief.
- Un message isolé d’abonnement reconnu par le filtre est signalé pour vérification sans engagement automatique.

Historique des briefs conserve jusqu’à dix versions précédentes par réunion. Le menu affiche la date d’archivage. Une restauration change le brief sans restaurer le texte, le montage ou les statuts. Vérifier la cohérence des citations après une correction.

## Premier appel

1. Extraire le ZIP dans un dossier local. Ouvrir AppelStudio.exe. Le binaire est non signé. Aucune installation de .NET ou de navigateur requise.
2. À la première utilisation, ouvrir Accueil. Si Mini Studio est déjà activé, utiliser le chevron puis Ouvrir Studio. Un exemple fictif permet de découvrir les pages.
3. Choisir Préparer les modèles sur l’accueil ou dans Réglages. Prévoir Internet pour cette étape et de préférence 20 Go libres. L’application essaie de réutiliser les moteurs disponibles. Elle prépare Whisper.cpp avec Large v3, FFmpeg et Ollama avec Qwen3 8B. Les modèles sont volumineux et le téléchargement peut durer. Si le réseau bloque les serveurs, réessayer sur une connexion qui les autorise. Aucun abonnement ni clé API.
4. Garder Auto • mixte pour des échanges multilingues ou essayer Darija pour une conversation essentiellement marocaine. Le réglage de la langue du résumé est indépendant. Ajouter les noms et termes métier au glossaire si nécessaire. Les préférences sont mémorisées.
5. Dans Capture, vérifier micro et son du PC. Utiliser de préférence un casque pour limiter l’écho. La vidéo de l’écran principal est optionnelle. Prévenir les participants et obtenir leur accord. Enregistrer, puis arrêter. Attendre la fin de la transcription et du compte rendu avant de quitter.
6. Vérifier les citations, les noms et les dates. Montage permet de corriger et de couper des passages. Générer à nouveau le brief après correction. Exporter vers un nouveau fichier. Pour un PDF, ouvrir le DOCX dans un traitement de texte et utiliser Imprimer en PDF.

## Ce qui reste sur le poste

Réunions, tâches, notes, rappels et paramètres dans %LOCALAPPDATA%\AppelStudio\Rust\studio.json, copie précédente dans studio-precedent.json, captures dans medias. Les nouveaux médias importés sont copiés dans medias. Les anciens chemins peuvent pointer hors du dossier. Conserver les originaux. Sauvegarder le dossier et les médias séparément. Le stockage local n’est pas chiffré par l’application. Une ancienne base compatible reunions.json dans le dossier parent peut être reprise en lecture seule au premier lancement.

Les moteurs sont recherchés notamment dans %LOCALAPPDATA%\AppelStudio\Moteurs. Le modèle conversationnel passe par le service local Ollama sur 127.0.0.1, port 11434. Les téléchargements nécessitent des connexions externes. L’interface, la capture, le montage et la gestion des réunions sont programmés en Rust avec les API Windows. Les moteurs externes ont leurs propres licences et ne sont pas inclus dans l’archive.

## Vérification et limites

Le direct travaille par extraits. Express vise 30 secondes avec aperçu textuel, Équilibré 40 secondes et Précision 60 secondes avec davantage de contexte. Automatique adapte la cadence au nombre de processeurs logiques. Les temps réels dépendent du matériel et du chargement des moteurs. La transcription finale reprend le fichier entier. Le mode Précision utilise le même modèle vocal.

Il n’y a pas de séparation automatique fiable des voix. Une personne citée peut ne pas être celle qui parle. Les règles de validation filtrent les citations absentes, certaines négations et les échéances non justifiées. Elles ne garantissent pas le sens. La Darija repose sur le modèle multilingue, le contexte et des règles de langue. Aucun réentraînement sur Atlasia. Les tâches et la mémoire exigent une relecture humaine.

Avant une réunion importante, faire un essai de deux minutes avec micro et son du PC. Inclure une négation, une date corrigée, des noms propres et une alternance darija, français et anglais. Comparer le texte à l’écoute puis vérifier le délai du brief. Les tests automatisés utilisent des données fictives. Ils ne mesurent pas le taux d’erreur vocal et ne téléchargent aucun modèle.

## Compilation des sources

Sous Windows x64 avec Rust stable MSVC, outils de compilation Visual Studio et SDK Windows, depuis le dossier contenant Cargo.toml

    cargo test --release --locked
    cargo build --release --locked
    target\release\AppelStudio.exe --preview previews

Le dernier appel produit des rendus PNG de démonstration dans le dossier choisi, sans ouvrir de réunion personnelle.
