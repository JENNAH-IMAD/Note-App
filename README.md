# Appel Studio 1.2.1

Appel Studio enregistre tes réunions, les transcrit en français, anglais, arabe et darija, puis en tire des notes et des tâches. Tout le traitement reste sur l’appareil : pas de compte, pas d’abonnement, pas de cloud.

| Partie | Dossier | Technologies |
| --- | --- | --- |
| Application Windows x64 | `src/` | Rust, API Win32, rendu GDI, SQLite, Whisper.cpp, FFmpeg, Ollama |
| Application mobile Android et iPhone | `mobile/app/` | Flutter, Whisper sur le téléphone (whisper.cpp), synthèse vocale |
| Site de présentation | `web/`, construit dans `site/` | Vite, React, TypeScript, Motion, GSAP ScrollTrigger, Lenis |

Le PC et le téléphone sont **indépendants** : chacun garde ses enregistrements, transcrit en local et n’a pas besoin de l’autre.

![Accueil sur données fictives](docs/images/accueil.png)

## Installer

- **Windows** : lance `Appel-Studio-1.2.1-Setup.exe` (dossier `dist/` après compilation, ou page de téléchargement du site). Le binaire n’est pas signé : Windows peut demander une confirmation.
- **Android** : installe `AppelStudio.apk` (ARM 32 et 64 bits, Android 7 ou plus récent). Autorise l’installation depuis cette source si Android le demande.
- **iPhone** : iOS 15.6 ou plus récent. La compilation demande un Mac avec Xcode, ou la CI `.github/workflows/mobile-ios.yml`.

Ferme l’ancienne instance avant le premier lancement et garde une copie de ton dossier de données.

## Sur le téléphone

- **Enregistrer** une réunion vocale ou avec partage d’écran, mettre en pause, reprendre, arrêter.
- **Transcrire sur le téléphone** avec Whisper : modèle *Rapide* (60 Mo) ou *Précis* (190 Mo), téléchargé une fois puis vérifié par SHA-256. Ensuite tout marche hors connexion. Points clés, copie, partage et création de note à partir du texte.
- **Parler à Appel Studio** : « lance une réunion avec partage d’écran », « note : rappeler Sara », « tâche : envoyer le devis demain », « qu’est-ce que j’ai aujourd’hui ? ». Réponses à l’écrit et à voix haute, mode mains libres. L’assistant suit des règles sur le téléphone : il n’utilise pas de modèle de langage en ligne.

## Documentation

- [Transcription multilingue et moteurs](docs/STT.md)
- [Bilan de livraison](docs/LIVRAISON.md) et [audit initial](docs/AUDIT.md)
- [Application mobile](mobile/app/README.md)

## Compiler

Windows x64, Rust stable MSVC, outils de compilation Visual Studio et SDK Windows :

    cargo test --release --locked
    cargo build --release --locked
    target\release\AppelStudio.exe --preview previews
    powershell -ExecutionPolicy Bypass -File scripts\verify.ps1

`--preview` produit des rendus PNG de démonstration sur données fictives. Avec Inno Setup 6 installé, `ISCC.exe scripts\appel.iss` produit l’installateur dans `dist/`.

Mobile (Flutter 3.50 ou plus récent) :

    cd mobile\app
    flutter test
    powershell -ExecutionPolicy Bypass -File ..\..\scripts\mobile.ps1

Site :

    powershell -ExecutionPolicy Bypass -File scripts\site.ps1
    cd web
    npm ci
    npm run build
    npm run preview

`site.ps1` copie l’installateur et l’APK dans `web/public/downloads`. Le site construit (`site/`) se sert en HTTP : il ne s’ouvre pas en double-clic depuis le disque.

# Guide de l’application Windows

## Démarrer une réunion

![Validation des engagements sur données fictives](docs/images/validation.png)

![Mini Studio en mode sombre](docs/images/mini.png)

![Confirmation de capture](docs/images/confirmation.png)

1. Dans Mini Studio, active **Microphone** pour ta voix, **Son du PC** pour ce que tu entends et **Vidéo de l’écran principal** pour filmer l’écran principal. Le violet indique une source active. L’audio du PC peut inclure les autres applications. Utilise un casque pour limiter l’écho.
2. Préviens les participants puis clique sur **Enregistrer**. Relis les sources disponibles et les éventuels avertissements. Clique sur **Démarrer** pour confirmer. **Annuler**, **Échap** et la croix ferment la demande sans lancer de capture. Si un moteur manque, prépare-le dans Réglages avant une réunion importante.
3. **Arrêt** suspend la capture pendant la saisie du titre. Valide pour enregistrer et ouvrir le Studio. Annuler rétablit l’état précédent.
4. Dans **Mes réunions**, sélectionne un enregistrement pour afficher **Séquences** (ou **Lecture** sur une petite fenêtre). Clique sur une phrase ou une tranche de 40 secondes pour démarrer la lecture à cet instant. La lecture continue jusqu’à la fin ou jusqu’à la pause. Le fichier original reste entier.
5. Vérifie les propositions dans **Mes tâches → À valider**. Depuis **Options…**, crée une note indépendante avec la synthèse et les tâches acceptées. Les cases de cette copie ne changent pas les statuts du planificateur. La suppression d’une réunion retire ses tâches et ses liens. Les fichiers et notes indépendantes sont conservés.

Dès le démarrage, le Studio ou Mini Studio laisse place à une capsule noire en haut de l’écran. Survole le chrono pour afficher la pause, l’arrêt, le retour au Studio et le chevron du panneau détaillé. Un clic sur la capsule compacte ouvre aussi le panneau. Échap revient au Studio.

![Capsule de capture](docs/images/barre.png)
![Commandes au survol](docs/images/commandes.png)

Le point rouge et son halo animé indiquent une capture active. En pause, le symbole de pause devient fixe. Pendant le démarrage et la finalisation, le point est gris.

![Capture en cours dans Mini Studio](docs/images/mini-actif.png)

## Voix simultanées et darija

Active **Microphone** et **Son du PC** pour enregistrer deux pistes. La transcription en direct et le traitement final les lisent séparément. Deux personnes sur la même sortie du PC restent sur une seule piste. Utilise un casque pour limiter l’écho. Dans la note de réunion, le texte provisoire reste disponible pendant la génération du brief. Le traitement final repart des fichiers audio.

**Mix Maroc** conserve la détection automatique de Whisper avec un contexte bilingue et des fenêtres courtes qui se recouvrent. La langue du brief est indépendante. Pour reprendre un ancien enregistrement, ouvre **Mes réunions → Séquences → Transcrire**. Sauvegarde tes corrections avant de confirmer le remplacement.

## Consulter un enregistrement

![Lecteur audio et transcription sur données fictives](docs/images/sequences.png)

Utilise **Espace** pour lire ou suspendre, et **←** ou **→** pour reculer ou avancer de dix secondes. Clique sur la barre de temps ou la forme d’onde WAV pour atteindre un autre moment. Le haut-parleur coupe uniquement le son du lecteur. Pendant la lecture, le passage actif est surligné. Changer de réunion ou d’onglet interrompt la lecture.

![Partage d’écran fictif dans le lecteur intégré](docs/images/lecture-video.png)

Pour une vidéo, **Agrandir** étend le partage d’écran dans la fenêtre. **Échap** rétablit le panneau. La lecture utilise les codecs Windows et l’affichage vidéo nécessite FFmpeg local. **Ouvrir** permet de consulter le fichier dans son lecteur Windows associé, notamment pour voir la vidéo dans sa résolution originale.

## Notes de réunion

Une bibliothèque neuve démarre en Mini Studio sombre. Depuis le Studio, utilise **Nouvelle note** pour une page indépendante ou **Nouvelle réunion** pour prendre des notes pendant la capture. **Ctrl + Maj + L** permet ensuite de changer de thème.

- Clique sur **Nouvelle réunion** pour ouvrir une page datée. Le titre, la date, l’heure, le nom de la réunion et les participants sont modifiables. Les noms sont conservés localement et aucune invitation n’est envoyée.
- Écris directement dans **Notes**. **Entrée** crée une ligne et **Ctrl + Entrée** termine la saisie. **Créer un plan** ajoute un ordre du jour, les points abordés, les décisions et les prochaines étapes.
- **Micro**, **Son du PC** et **Écran** sont directement accessibles au-dessus des notes. Le violet indique une source active. **Tester** vérifie les périphériques, l’écriture WAV et la présence de FFmpeg sans enregistrer la réunion. **Enregistrer** lance la confirmation. Pendant la capture, tu peux couper le micro, suspendre ou arrêter. Les autres sources restent fixes jusqu’à l’arrêt.
- **Transcription** affiche le texte de la dernière capture de cette page. Les enregistrements liés apparaissent sous les notes. Si aucun enregistrement n’est lié, la liste affiche les dernières captures de toute la bibliothèque.
- **Mes notes** permet d’ouvrir, de dupliquer, de mettre en favori ou de déplacer une page à la corbeille. Les titres, les listes et les notes restent modifiables dans la page.

![Sources et historique sur une réunion fictive](docs/images/reunion-sources.png)

### Retrouver une capture

Dans **Accueil** ou **Capture audio et vidéo**, les cinq derniers médias sont classés du plus récent au plus ancien. **Mes réunions** filtre les enregistrements par type et permet de rechercher un titre ou une phrase. L’onglet **Médias** regroupe les informations du fichier, l’accès au montage, la création d’une note et le retrait de la bibliothèque. Pour les imports, l’heure affichée est celle de l’ajout au Studio. Les informations manquantes des anciens fichiers peuvent rester inconnues.

![Gestion des notes sur données fictives](docs/images/gestion-notes.png)

- **Poser une question** utilise les notes et la dernière transcription de cette page avec le moteur local. Pour rechercher dans toutes les réunions, ouvre **Mémoire IA**. **Partager** copie l’onglet affiché dans le presse-papiers Windows, avec ou sans titre.
- **Ctrl + T** ouvre un onglet, **Ctrl + Tab** passe au suivant et **Ctrl + W** ferme l’onglet actif. Les flèches parcourent l’historique de chaque onglet. Fermer un onglet conserve la page.

## Pages et prise de notes

**Accueil** donne accès aux pages et réunions récentes et aux tâches ouvertes. Clique sur **Premiers pas** pour découvrir l’éditeur, ou utilise **Nouvelle page** pour partir de zéro. Dans **Mes notes**, utilise **Nouvelle note**, **Nouvelle réunion** ou directement un modèle. **Modifier** ouvre la note en édition. **Supprimer** place la page dans la corbeille.

- Clique sur un titre ou un bloc pour écrire directement. Le Studio enregistre les modifications localement après une courte pause et quand tu quittes le champ.
- **Entrée** sépare le texte en deux blocs, **Maj + Entrée** insère une ligne et **Échap** termine la saisie. Tape **/** dans un bloc vide pour choisir un titre, du texte, une liste, une case à cocher, une citation ou un séparateur.
- Survole un bloc puis déplace sa poignée à six points vers un autre bloc. Clique sur la poignée pour le transformer, le dupliquer ou le supprimer. Une case à cocher de page reste locale à la page. Pour attribuer un responsable ou une alarme, utilise **Mes tâches**.
- L’étoile ajoute une page aux favoris. Clique sur l’icône au-dessus du titre pour la modifier. Utilise la barre de la note pour renommer, dupliquer ou supprimer. **Sous-page** se trouve en bas du document. **Corbeille → Restaurer** réaffiche la page avec ses sous-pages.

Dans **Corbeille**, choisis **Supprimer définitivement** puis **Supprimer** pour retirer une note de la bibliothèque et de la base SQLite active. Cette opération ne peut pas être annulée. Les sous-pages restent récupérables dans la corbeille. Les réunions, fichiers liés et sauvegardes antérieures sont conservés.
- **Ctrl + K** lance la recherche dans les pages, tâches et réunions. **Ctrl + N** crée une page, ou une tâche depuis Mes tâches. **Ctrl + Maj + L** bascule entre les thèmes clair et sombre.

## Enregistrer depuis une page

Dans le menu latéral, l’icône du microphone près d’**Accueil** donne accès aux sources, à la vidéo facultative et au diagnostic. Depuis une page de texte, le bouton **Enregistrer** en haut à droite utilise les sources sélectionnées et demande confirmation. Préviens les participants et obtiens leur accord. Tu peux écrire pendant la capture et la mettre en pause ou l’arrêter depuis le bas de la fenêtre. À la fin de la capture, le Studio ajoute un lien vers la réunion sous le titre de la page d’origine.

Le Studio fonctionne sur cet ordinateur. Il ne se connecte à aucun espace Notion. Les pages, favoris et liens vers les réunions sont locaux. La corbeille conserve les pages dans le fichier de données.

## Organiser ses tâches

Dans **Mes tâches**, utilise **Nouvelle tâche** ou **Ctrl+N** pour créer une tâche personnelle ou liée à une réunion. Le responsable et l’échéance sont facultatifs. Clique sur le nom d’une tâche dans la table ou sur sa carte dans le Kanban pour ouvrir sa fiche. Les en-têtes de la table permettent de trier les lignes. Clique sur le statut ou la priorité pour les changer, ou coche la case pour terminer une tâche.

- **Priorité** permet de choisir Urgente, Prioritaire, Ensuite ou Flexible. Le statut suit l’avancement indépendamment de la priorité. L’ancien statut Urgent est repris comme priorité.
- **Type de tâche** accepte une catégorie libre, par exemple Appel ou Livraison.
- **Période de réalisation** définit le début et la fin facultative. Saisis une heure locale au format `AAAA-MM-JJ HH:MM`, par exemple `2026-12-18 14:30`. Efface le début pour retirer le créneau. L’échéance reste indépendante.
- **Mon horaire** regroupe les tâches ouvertes par jour et heure. Pour un nouveau créneau, les rappels horaires sont activés par défaut dès 8 h le jour même, une fois par heure civile jusqu’au début prévu, y compris à la première ouverture dans cette plage. Désactive-les dans la fiche de la tâche. Pour une tâche avant 8 h, utilise une alarme ponctuelle.
- **Alarme** propose le début du créneau ou dix minutes avant si ces horaires sont à venir. Une date et une heure personnalisées sont aussi possibles. Le rappel est ponctuel, à heure fixe. Si tu déplaces la tâche, vérifie son rappel. Terminer la tâche le désactive.
- **Exigences** regroupe les objectifs, les livrables et les contraintes. **Suivi** conserve les décisions, les obstacles et les prochaines étapes. L’onglet **Notes** offre les mêmes rubriques pour le carnet général.
- **Calendrier** indique le nombre de tâches par jour. Un clic affiche les tâches du jour et propose cette date comme échéance pour une nouvelle tâche. Les tâches s’affichent sur toute leur période, le jour de l’échéance et celui du rappel, une seule fois par jour.

Laisse Appel Studio ou Mini Studio ouvert pour voir le rappel Windows à l’heure prévue. Le son dépend des réglages système. Si le PC est en veille ou que le Studio est fermé, les rappels échus des tâches ouvertes sont regroupés à la reprise ou au prochain lancement. Aucun service en arrière-plan n’est installé.

## Si la capture ne démarre pas

Ouvre les réglages du bloc de réunion et clique sur **Tester les sources** pour vérifier le microphone, la sortie du PC, l’écriture d’un WAV temporaire de silence et la disponibilité de FFmpeg. Le test ne prélève aucun échantillon audio. Vérifie le périphérique par défaut et les autorisations du micro dans Windows en cas d’erreur.

Pour démarrer, active au moins une source et confirme la sélection dans la fenêtre Windows. Si une seule source est disponible, la confirmation précise laquelle sera utilisée. Sans FFmpeg, l’application propose l’audio seul. La réunion est sauvegardée avant la transcription. Si les moteurs audio manquent, prépare-les dans Paramètres puis ouvre la réunion pour la transcrire. **Dossier des médias** permet de retrouver le fichier.

## Actions groupées

Dans les notes, les réunions, la corbeille et les vues liste, tableau et horaire des tâches, coche les lignes ou utilise **Ctrl+A**. Vérifie le compteur et les filtres avant de valider. **Échap** annule la sélection et **Suppr** demande confirmation. La suppression définitive dans la corbeille retire les notes sélectionnées de la bibliothèque active. Les sauvegardes déjà exportées restent inchangées.

![Confirmation de suppression](docs/images/alerte.png)

## Commandes vocales

Dans Paramètres, active **Commandes vocales « Appel Studio »**. Dis « Appel Studio », puis la commande, d’une traite ou après le signal de l’île : lancer une réunion (ou avec l’écran), pause, reprendre, ajouter un repère, arrêter et enregistrer, annuler, nouvelle note. **Voir les commandes** les donne en français, anglais, arabe et darija.

Le français et l’anglais sont reconnus aussitôt par Windows. L’arabe et la darija passent par Whisper Large v3, sur ce PC, dans la langue choisie pour la transcription : installe les moteurs dans Paramètres et compte quelques secondes. Une réunion lancée à la voix démarre après 3-2-1, et « annule » demande confirmation avant de supprimer une capture. Rien de ce qui est dit n’est envoyé ni conservé : l’extrait d’une commande est effacé dès qu’il est lu.

Avec les moteurs installés, la voix dicte aussi : « Appel Studio, note : rappeler Sara », « tâche : envoyer le devis demain » (tâche personnelle, échéance aujourd’hui ou demain), « arrête et appelle-la Point hebdo » (arrêt et titre de la réunion), ou une question (« qu’a-t-on décidé sur le budget ? ») à laquelle Mémoire répond avec Ollama local en citant les réunions sources. La réponse n’est que du texte : elle ne déclenche aucune action, et la suppression d’une capture demande toujours confirmation. **Réponses parlées aux commandes vocales** fait lire les réponses de l’île par les voix de Windows.

## Fenêtre et Mini Studio

Le bouton Mini Studio en bas du menu affiche la barre flottante à la place du Studio. Ctrl+M bascule dans les deux sens. Dans la barre, clique sur la flèche sortant du carré ou appuie sur Échap pour revenir à la fenêtre principale. Le chevron déplie les réglages. La croix quitte l’application. Arrête la capture ou termine le traitement en cours avant de quitter.

## Nouveautés

- L'accueil donne accès aux dernières réunions et aux tâches ouvertes ou urgentes. L'exemple Studio Atlas est exclu des compteurs. Réduire le menu libère de la place pour le texte.
- Dans Paramètres, choisis le thème clair ou sombre. Les dialogues internes suivent le thème. La confirmation de capture, les rappels, les sélecteurs de fichiers et les menus contextuels gardent le style de Windows.
- Dans Mes tâches, le bouton du statut ouvre un menu. Le Kanban regroupe les états en trois colonnes. Modifier la tâche permet de renommer, de réattribuer ou de supprimer une tâche manuelle.
- Dans **Mémoire IA**, **Écrire à Studio** accepte une question ou une commande. Tu peux demander ce qui a été décidé dans une réunion, lister les tâches en retard ou dicter une action avec une échéance. Les commandes écrites qui modifient la bibliothèque ou contrôlent la capture demandent une confirmation.
- **Continuer le fil** permet un suivi comme « Et pour Karim ? » sur les réunions citées dans l’échange précédent. À la voix, commence une relance par « Et… ». **Autre sujet** recherche dans toute la bibliothèque. **Créer une note** sauvegarde la réponse affichée avec ses citations après confirmation.
- Mémoire IA conserve les dix derniers échanges dans la bibliothèque. Effacer l’historique les retire de la vue active.
- Avant de revenir à une ancienne version, sauvegarde le dossier de données. Un ancien exécutable, même numéroté 1.2.1, peut ignorer les nouvelles propriétés et les perdre en sauvegardant.

## Choisir les langues

Dans Réunions, choisir la langue sur la ligne du brief. La même préférence se trouve dans Mini Studio et Paramètres. Le choix est enregistré pour les prochaines générations. Pour un ancien compte rendu, sélectionner Régénérer. Cette opération remplace le brief après réussite et ne modifie pas la transcription. Vérifier ensuite les fiches et les statuts des actions dont le titre ou le responsable a changé. Une action régénérée sous un autre nom peut être traitée comme une nouvelle tâche. La réunion fictive propose des exemples préécrits dans chaque langue.

- Darija, Français et English demandent un compte rendu dans une seule langue, même pour un appel multilingue. Un contrôle heuristique repère certains mélanges et demande une nouvelle génération au modèle. Il peut se tromper sur les phrases courtes, les noms étrangers ou le dialecte.
- Mixte suit les langues réellement parlées et peut conserver les changements de langue. Les titres sont en français. Aucune traduction parallèle systématique.
- Les citations restent dans la langue originale dans Actions, les documents et la mémoire. La transcription en direct peut donc être multilingue avant le brief.
- Un message isolé d’abonnement reconnu par le filtre est signalé pour vérification sans engagement automatique.

Historique des briefs conserve jusqu’à dix versions précédentes par réunion. Le menu affiche la date d’archivage. Une restauration change le brief sans restaurer le texte, le montage ou les statuts. Vérifier la cohérence des citations après une correction.

## Premier appel

1. Installer avec `Appel-Studio-1.2.1-Setup.exe`, puis ouvrir Appel Studio. Le binaire est non signé. Aucune installation de .NET ou de navigateur requise.
2. À la première utilisation, ouvrir Accueil. Si Mini Studio est déjà activé, utiliser le chevron puis Ouvrir Studio. Un exemple fictif permet de découvrir les pages.
3. Choisir Préparer les modèles sur l’accueil ou dans Paramètres. Prévoir Internet pour cette étape et de préférence 20 Go libres. L’application essaie de réutiliser les moteurs disponibles. Elle prépare Whisper.cpp avec Large v3, FFmpeg et Ollama avec Qwen3 8B. Les modèles sont volumineux et le téléchargement peut durer. Si le réseau bloque les serveurs, réessayer sur une connexion qui les autorise. Aucun abonnement ni clé API.
4. Dans **Paramètres → Transcription audio**, choisir **Mix Maroc** pour les alternances darija et français, **Darija** si la conversation est principalement marocaine ou **Auto · mixte** pour les autres langues. Le réglage de la langue du résumé est indépendant. Ajouter les noms et termes métier au glossaire si nécessaire. Les préférences sont mémorisées.
5. Dans Enregistrer, vérifier micro et son du PC. Utiliser de préférence un casque pour limiter l’écho. La vidéo de l’écran principal est optionnelle. Prévenir les participants et obtenir leur accord. Enregistrer, puis arrêter. Attendre la fin de la transcription et du compte rendu avant de quitter.
6. Vérifier les citations, les noms et les dates. Montage permet de corriger et de couper des passages. Générer à nouveau le brief après correction. Exporter vers un nouveau fichier. Pour un PDF, choisis l’export direct. Le texte est rendu sous forme d’images. Utilise le DOCX pour modifier ou copier le texte.

## Ce qui reste sur le poste

Bibliothèque locale dans %LOCALAPPDATA%\AppelStudio\Rust\studio.db. Les anciens JSON restent en lecture seule. Les médias sont séparés. Le stockage et les archives ne sont pas chiffrés.

Les moteurs sont recherchés notamment dans %LOCALAPPDATA%\AppelStudio\Moteurs. Le modèle conversationnel passe par le service local Ollama sur 127.0.0.1, port 11434. Les téléchargements nécessitent des connexions externes. L’interface, la capture, le montage et la gestion des réunions sont programmés en Rust avec les API Windows. Les moteurs externes ont leurs propres licences et ne sont pas inclus dans l’archive.

## Vérification et limites

Le direct travaille par extraits. Express vise 30 secondes avec aperçu textuel, Équilibré 40 secondes et Précision 60 secondes avec davantage de contexte. Automatique adapte la cadence au nombre de processeurs logiques. Les temps réels dépendent du matériel et du chargement des moteurs. La transcription finale reprend le fichier entier. Le mode **Précision** utilise le même modèle Whisper Large v3. Après l’arrêt, il réécoute les intervalles sans texte d’au moins deux secondes qui présentent une énergie variable suffisante. Cette vérification sans amorce lexicale peut prendre davantage de temps. Un bruit peut être pris pour une voix. Vérifie les passages incertains à l’écoute.

Le traitement relève localement les voix faibles dans les extraits temporaires, sans modifier l’enregistrement original. Les corrections du lexique arabe tolèrent les signes de vocalisation et le caractère d’allongement. Par exemple, une règle pour محمد peut aussi reconnaître مُحَمَّد.

Il n’y a pas de séparation automatique fiable des voix. Une personne citée peut ne pas être celle qui parle. Les règles de validation filtrent les citations absentes, certaines négations et les échéances non justifiées. Elles ne garantissent pas le sens. La Darija repose sur le modèle multilingue, le contexte et des règles de langue. Aucun réentraînement sur Atlasia. Les tâches et la mémoire exigent une relecture humaine.

Avant une réunion importante, faire un essai de deux minutes avec micro et son du PC. Inclure une négation, une date corrigée, des noms propres et une alternance darija, français et anglais. Comparer le texte à l’écoute puis vérifier le délai du brief. Les tests automatisés utilisent des données fictives. Ils ne mesurent pas le taux d’erreur vocal et ne téléchargent aucun modèle.

## Détails techniques

### Bibliothèque SQLite

Le premier démarrage copie les JSON dans avant-sqlite puis vérifie la conversion. Dans Paramètres, sauvegarde en ZIP et restaure dans un dossier séparé. Le prochain démarrage ouvre cette copie. Bibliothèque initiale revient au dossier Rust. Utilise des archives de confiance.

### Pistes et file de transcription

Avec les deux sources actives, deux WAV supplémentaires conservent séparément le micro et la sortie PC. Les noms de canal ne prouvent pas qui parle. Tout transcrire traite les médias vides de texte, dans l’ordre de la liste. Les textes de moins de huit mots utiles sont conservés sans brief.

### Captures et repères

Dans Enregistrer, Images propose quatre modes. Par défaut le mode manuel demande confirmation. Ctrl+Maj+M crée un repère et Ctrl+Maj+P demande une image pendant une capture. Les exclusions détectent des titres de fenêtres pour les PNG de réunion, sans garantie de masquage des notifications ou de la vidéo. L’OCR utilise les langues installées dans Windows.

### Validation des engagements

Mes tâches → À valider permet d’accepter, corriger, rejeter, fusionner ou accepter un lot sans doublon détecté. La date absente reste vide. Un conflit de date est à relire. Les tâches terminées ne sont jamais en retard.

### Historique et projets

Mes réunions → Projet regroupe les réunions par nom de projet. Utilise la même série pour retrouver les décisions et les tâches ouvertes de la séance précédente. Chrono classe les segments, captures et repères par temps audio.

### Accueil et consultation des preuves

Le tableau de bord donne accès aux propositions et aux tâches du jour. Captures affiche les vignettes et le texte OCR. Chrono permet de corriger un segment avant de régénérer le brief. La croix du Mini revient au Studio pendant une capture.

### Fiabilité, exports et installation Windows

Dans Paramètres, masque le Studio dans la zone de notification pour garder les rappels actifs. Quitter le processus arrête les alarmes. Le lancement à l’ouverture de session est facultatif dans l’installateur. Importe un fichier ICS via l’import de média. Les exports proposent les tâches ICS et les réunions en PDF, JSON ou ZIP. Vérifie le contenu avant tout partage. [Guide de contribution](CONTRIBUTING.md) · [Journal des modifications](CHANGELOG.md).
