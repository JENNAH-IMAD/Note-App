# Journal des modifications

## 1.2.1 · Commandes vocales plus souples et finitions d’interface du 21 décembre 2026

- Commandes vocales dites avec d’autres mots : « mets l’enregistrement en pause », « suspends », « supprime-la », « efface l’enregistrement », « enregistre-la », « sauvegarde-la », « stoppe », « termine », « relance » ; en anglais « save it », « delete the recording », « put it on hold ». Windows reconnaît chaque verbe avec « la », « le », « la réunion », « l’enregistrement », « la capture » (plus de 150 phrases en français, 60 en anglais), et Whisper comprend les mêmes formes.
- « Notre AI » compte comme mot d’éveil. Darija en lettres latines avec « meeting » ou « réunion » : « bda » lance, « wagaf » met en pause, « kamel » reprend, « sajjel » ou « save » enregistre, « msah » supprime ; « وقف » met aussi en pause. Les infinitifs sont compris (« reprendre la réunion », « annuler la réunion », « pose la réunion »).
- Téléphone : l’assistant comprend les mêmes formes (« Notre AI », wagaf, kamel, msah, sajjel, infinitifs, « ne supprime pas », « fin de la pause ») ; « lance » pendant une pause reprend, « enregistre la réunion » sans réunion en cours en lance une, et « resume the meeting » n’est plus pris pour « résume la dernière réunion ».
- Site : commande « Enregistrer » ajoutée, darija telle qu’on la dit (« bda meeting », « wagaf réunion », « kamel meeting », « msah meeting ») et, pour chaque langue, les autres façons de dire.
- Le listener construit ces phrases lui-même : son script reste sous la limite de longueur de la ligne de commande de Windows, ce qu’un test vérifie.
- Ce que Windows a écrit d’une phrase après « NoteAI » est lu aussitôt par le Studio : une commande dite autrement part sans attendre Whisper, qui reste le recours.
- Une phrase négative ne supprime rien (« ne supprime pas », « don’t delete it »). « Arrête la pause » ou « fin de la pause » reprend la réunion ; « enregistre une réunion » en lance une nouvelle au lieu d’arrêter celle en cours.
- Commandes selon la situation : « lance » pendant une pause reprend la réunion ; « pause » déjà en pause et « reprends » sans pause le disent ; « supprime-la » dans les 3 minutes qui suivent l’arrêt propose de retirer la réunion qui vient d’être enregistrée (confirmation, fichiers conservés).
- L’île s’élargit pour afficher ses notifications en entier, et les affiche aussi pendant l’enregistrement : la réponse à une commande vocale ne se perd plus derrière le chronomètre.
- Site : la page ne déborde plus sur téléphone (section Voix), les quatre onglets de langue tiennent sur un petit écran, « 3‑2‑1 » et les guillemets ne se coupent plus en fin de ligne, et plus d’erreur 404 sur downloads/manifest.js (fichier vide par défaut). En-têtes de sécurité ajoutés : X-Frame-Options et Permissions-Policy.
- Code : blocs compactés sur une ligne réécrits et formatés (sauvegarde et restauration, versions du brief, champs de profil, montage, captures d’écran, retrait d’une réunion, liaison) ; deux unwrap remplacés par une erreur lisible. Téléphone : dépendance inutilisée cupertino_icons retirée, sqflite et LiteRT-LM à jour. Site : Vite 8.4.5.
- Site : l’intro ne restait plus muette sur téléphone. Le premier contact du doigt n’autorise pas encore le son ; l’intro partait trop tôt, sur un lecteur audio suspendu, et seul un toucher sur l’île la réveillait. Elle attend maintenant que le navigateur autorise le son (doigt levé, clic, touche), et elle est téléchargée dès l’ouverture pour partir sans délai.
- Nouveau pack de sons pour le PC, le téléphone et le site (scripts/sounds.mjs) : un son par type d’action (démarrer, pause, reprise, repère, arrêt, note, suppression, restauration, tâche terminée, transcription prête, notification, alerte, erreur, rappel), tous dans la même gamme, avec des niveaux réglés selon leur importance et une fin douce au lieu d’une coupure. Nouvelle intro NoteAI de 3 s en stéréo.
- Nouveaux sons sur le PC et le téléphone : micro coupé et réactivé, capture d’écran, enregistrement supprimé ; l’île NoteAI Mini sonne aussi quand on l’épingle. Les sons de commande pendant la capture sont actifs par défaut (le réglage Sons pendant la capture les coupe).
- Sons du site : l’intro NoteAI joue à l’ouverture de la page ; si le navigateur bloque le son avant toute action, elle part au premier toucher, clic ou touche, n’importe où (avant, elle restait muette). Les sons du site sont toujours actifs : plus de bouton son. Les sons sont décodés une fois et partent sans délai ; un clic ne coupe plus l’intro ; l’aperçu interactif suit le même bouton.
- Téléphone : un son n’est plus perdu quand un autre joue encore (le nouveau remplace l’ancien), et les sons de plus d’une seconde ne sont plus coupés.
- Site : sections Fonctions en double fusionnées ; nouveau tableau « PC ou téléphone » qui dit ce que fait chaque appareil ; tant qu’aucun installeur n’est publié, les boutons proposent l’aperçu au lieu d’un « Télécharger » qui ne menait à rien ; captures du PC et du téléphone à jour ; titres de section sans majuscules partout ; textes resserrés.
- Menus allégés sur le PC : Assistant IA monte en haut, sous Accueil ; Mémoire IA disparaît, car l’assistant cherche déjà dans les réunions (une réponse s’ouvre dans « Réponses et sources », sans le texte brut des extraits sous les passages à écouter) ; Mon horaire et Calendrier quittent la barre latérale, car ce sont des onglets de Mes tâches.
- Téléphone : la barre du bas passe à Accueil, Notes, Tâches, Réunions et **Assistant** ; la Corbeille, rarement ouverte, devient un bouton en haut (à la place du micro, qui faisait doublon avec l’onglet Assistant), et n’affiche plus le bouton Enregistrer.
- Accueil : dans une fenêtre étroite, le bandeau de la commande vocale prend une forme courte au lieu d’être coupé. Paramètres : la ligne de langue s’intitule « Langue de transcription ».
- Analyse complète : deux clics qui pouvaient fermer le Studio sont devenus une erreur lisible (écouter une tâche retirée du compte rendu, ouvrir la source d’une réunion qui n’existe plus) ; `scripts/verify.ps1` ne s’arrête plus sur les messages de progression de Cargo sous Windows PowerShell ; site protégé par une politique de sécurité du contenu (scripts, images et sons servis par le site seulement, pas d’intégration dans un autre site) ; artefacts GitHub Actions renommés NoteAI ; documentation du téléphone à jour (modèle Turbo, sons, nom NoteAI).
- Téléchargements publiés : la version GitHub v1.2.1 contient l’installeur Windows, la version portable (.zip), l’APK Android et, pour la première fois, l’application iPhone (fichier .ipa compilé sur un Mac de GitHub, à installer avec Sideloadly ou AltStore ; guide dans mobile/app/README.md). Les boutons du site y mènent directement, avec taille et empreinte SHA-256 ; `scripts/site.ps1 -Release` écrit ces liens. Le champ « Website » du dépôt mène au site officiel.

## 1.2.1 · NoteAI et Assistant IA du 19 décembre 2026

- Logo final : icônes Android et iPhone tirées de l’illustration de référence (docs/images/logo.png, texture et relief) par scripts/icons.ps1 ; tracé vectoriel mesuré sur elle (coins plus ronds, barres plus épaisses, carré noir en dégradé avec reflet en haut à gauche) pour l’icône Windows, les fenêtres, l’app, le site et le favicon.
- MoulSot retiré : plus lent que fihrIA et Whisper sur la darija, il écrivait aussi les mots français en lettres arabes. fihrIA reste le moteur darija proposé en premier pour Retranscrire.
- Darija en lettres latines (réglage « Écriture de la darija », activé par défaut pour Mix Maroc et Darija) : « واش غادي تجي للريونيون؟ » devient « wach ghadi tji l la réunion? ». Dans une phrase mélangée, la darija passe en Arabizi (3, 7, 9, kh, gh, ch) et les mots français retrouvent leur orthographe française. Le direct utilise un dictionnaire et des règles, instantanés ; la transcription finale est réécrite par le modèle local Qwen3, ligne par ligne, sans traduire ni résumer, avec retour aux règles si sa réponse ne garde pas chaque ligne.
- Nouveau nom, **NoteAI**, et nouveau logo : deux chevrons autour de trois niveaux de voix inclinés, blanc sur un carré noir arrondi. Le même tracé vectoriel sert à l’icône Windows, aux fenêtres, aux icônes Android et iPhone, au site et au README.
- Mot d’activation « NoteAI » (« Note A I », « Note IA ») sur le PC et le téléphone ; « Appel Studio » reste compris. La phrase « note : … » reste une dictée.
- Assistant IA façon chat sur le PC : page dédiée, à l’écrit ou au micro (fin automatique au silence), réponse en direct et lue à voix haute, suggestions, copie. Modèle local Qwen3 8B par Ollama, gratuit et hors ligne. Il comprend le français, l’anglais, l’arabe et la darija, cherche dans les réunions et peut lancer ou arrêter une réunion, ajouter une tâche avec échéance ou une note.
- Toute phrase dite après « NoteAI » qui n’est pas une commande part à l’assistant, qui répond à voix haute.
- Téléphone : Gemma 4 E2B tourne sur l’appareil (2 Go à installer une fois depuis l’assistant), pour discuter de tout hors ligne. Android 11 minimum, 64 bits.
- L’installeur s’appelle NoteAI et remplace les raccourcis « Appel Studio ». Le dossier de données et l’identifiant d’application restent les mêmes : la bibliothèque et les réglages sont conservés.

## 1.2.1 · Commandes vocales, identité commune et site du 18 décembre 2026

- Commandes vocales après « Appel Studio » : lancer une réunion (audio, ou avec l’écran), mettre en pause, reprendre, ajouter un repère, arrêter et enregistrer, annuler, nouvelle note. En français et en anglais, Windows les comprend aussitôt, d’une traite (« Appel Studio, lance une réunion ») ou après le signal de l’île. En arabe et en darija (lettres arabes ou latines), la phrase passe par Whisper Large v3, sur le PC, dans la langue de transcription choisie dans Paramètres : quelques secondes, le modèle étant préchargé dès « Appel Studio ».
- Sécurité des commandes : une réunion lancée à la voix démarre toujours après le décompte 3-2-1 (« annule » l’arrête avant tout enregistrement) ; « annule » pendant une capture demande confirmation avant de supprimer ; seule la lecture préférée de Windows compte, jamais une alternative.
- L’île répond à chaque commande avec une icône micro (« je t’écoute », « je réfléchis… », réunion lancée, pause, repère, arrêt, commande non comprise). Le Studio ne passe pas devant la réunion en cours : seule « nouvelle note » l’ouvre.
- Paramètres : « Commandes vocales « Appel Studio » », dernière commande comprise et bouton « Voir les commandes » dans les quatre langues.
- Une écoute d’une version précédente du Studio est remplacée automatiquement après une mise à jour.
- Identité commune au PC, au téléphone et au site : encre profonde, gris froids, accent iris (#5b4df5) et dégradé aurora (bleu, violet, rose, orange). Sur le PC : barres de niveau aurora, halo aurora autour de « Démarrer la capture » et de « Enregistrer » dans l’île, filet aurora sous la carte Enregistrer de l’Accueil, sélection du menu en carte blanche avec icône iris, interrupteurs et focus iris, thème sombre bleuté.
- Mobile : même identité (carte Enregistrer noire avec halo, accents iris, barre d’onglets noire flottante, bouton Enregistrer aurora) et logo du Studio dans l’en-tête.
- Mobile autonome : l’app ne se relie plus au Studio du PC (plus de code de liaison, de bibliothèque du PC ni d’« Envoyer au PC ») ; chaque appareil garde son propre système. Android n’accepte plus que les autorités de certification du système.
- Transcription sur le téléphone avec Whisper (whisper.cpp), hors ligne, en détection automatique, français, anglais, arabe ou darija : modèle Rapide (60 Mo) ou Précis (190 Mo) téléchargé une fois et vérifié par SHA-256, texte horodaté, points clés, tâches proposées, copier, partager, créer une note, retranscrire, et option de transcription après chaque enregistrement. L’APK ne contient plus que les architectures des téléphones (ARM 32 et 64 bits) ; l’iPhone demande iOS 15.6.
- PC : dictée après « Appel Studio » par Whisper local — note (« note : … »), tâche personnelle avec échéance (« tâche : … demain »), titre donné à l’arrêt (« arrête et appelle-la Point hebdo »), question posée à Mémoire (Ollama local, réponse sourcée par les réunions, conservée dans le fil). Les mots passent du listener au Studio par un fichier lu une seule fois sous 30 s (protocole d’écoute 3). La génération reste du texte : aucune action n’est tirée d’une réponse ; l’annulation garde sa confirmation. Réponses de l’île lues par les voix de Windows, interrupteur dans Paramètres.
- Mobile : assistant « Appel Studio », à la voix ou par écrit (bouton micro de l’en-tête, carte de l’Accueil), en français, anglais, arabe et darija, entièrement sur le téléphone (Whisper pour écouter, voix du téléphone pour répondre). Il lance une réunion vocale ou avec l’écran (Android) avec un titre dicté et un décompte 3-2-1 annulable, met en pause, reprend, pose des repères nommés, arrête en donnant le titre (« arrête et appelle-la Point hebdo ») ou annule avec confirmation ; il crée des notes et des tâches dictées avec leur échéance (demain, vendredi…) et répond aux questions locales (tâches du jour ou en retard, résumé de la dernière réunion, recherche). Mode mains libres et réponses parlées réglables. Les repères s’affichent dans la réunion et relancent la lecture à leur moment (base mobile en version 2, données conservées).
- Site de présentation dans `site/` : fonctionnement, commandes vocales dans les quatre langues, aperçu interactif du PC et du téléphone (clair et sombre, voix simulée) et téléchargements Windows, Android et iPhone. `scripts/site.ps1` y copie l’installateur et l’APK et écrit leurs tailles et empreintes SHA-256.

## 1.2.1 · Sécurité et finitions du 17 décembre 2026

- Lancement à la voix : dans Paramètres, « Ouvrir le Studio en disant « Appel Studio » » démarre une petite écoute avec Windows (reconnaissance vocale hors ligne de Windows, aucun son enregistré ni envoyé). Elle ouvre le Studio, ou le ramène au premier plan s’il est déjà ouvert.
- Relancer AppelStudio.exe alors qu’il est déjà ouvert ramène la fenêtre au lieu d’afficher « déjà ouvert ».
- Carte « Ouvre le Studio en disant « Appel Studio » » sur l’Accueil : Activer en un clic, ou Plus tard pour la masquer.
- Animations : les pages entrent en cascade (l’ancienne s’efface, la nouvelle monte de haut en bas en 420 ms) ; la sélection du menu latéral, le soulignement des onglets, la pastille des sélecteurs et le bouton des interrupteurs glissent avec un ressort ; les boutons s’enfoncent au clic et passent en douceur à leur couleur de survol ; les compteurs de l’Accueil défilent ; les alertes et dialogues apparaissent en fondu avec une légère montée.
- Lancement à la voix fiabilisé : un second moteur anglais reconnaît « Apple Studio » prononcé à l’anglaise, la phrase compte aussi parmi les alternatives et dans la dictée, le Studio ouvert par la voix passe au premier plan et répond « je suis là ». Paramètres montre l’état de l’écoute (micro qui capte, dernière détection et sa confiance). Une écoute d’une version précédente est remplacée au lancement du Studio, et relancée si le micro se coupe.
- Menus d’options : une icône par action (renommer, note, ouvrir, supprimer en rouge) et coche du choix actuel à droite.
- Application mobile native en Flutter pour Android et iPhone (`mobile/app`) : notes, tâches, réunions et corbeille hors ligne, capture au micro avec île noire (Pause, Supprimer, Arrêter) qui continue écran éteint sur Android, lecteur, partage, import, et liaison avec le Studio du PC (consulter, cocher, écrire, écouter, envoyer une réunion à transcrire). APK construite par `scripts/mobile.ps1` ; l’iPhone se compile sur un Mac (workflow manuel « Application iPhone »).
- Mobile : onglet Accueil (salutation, accès rapides, compteurs, tâches à venir, derniers enregistrements, notes récentes), feuille « Nouvelle capture » comme la page Capture du PC (Micro ou Écran, micro sur la vidéo, décompte 3-2-1, bulle flottante), capture de l’écran en MP4 sur Android, bulle flottante par-dessus les autres applis avec Pause, Arrêter et Ouvrir, lecture vidéo des captures d’écran, récupération d’une capture interrompue, transitions entre onglets et listes qui apparaissent en cascade.
- Code de liaison mobile valable 8 heures et révoqué après 10 essais incorrects, avec un délai croissant entre les essais. Le Studio indique la raison de la coupure.
- FFmpeg 9.1 épinglé par empreinte SHA-256, comme Whisper et Ollama. Les moteurs ne sont plus cherchés dans le PATH, seulement dans le dossier géré par l’application.
- Dépendances mises à jour (`rusqlite` 0.44 avec SQLite corrigé, `zip` 9.9, `serde_json` 1.0.157). Audit RustSec et Dependabot ajoutés à l’intégration continue, actions épinglées par empreinte.
- Recherche : la requête plein texte attend une pause dans la frappe au lieu de s’exécuter à chaque touche.
- Le bouton « Partager », qui copiait seulement le contenu, devient « Copier ». Les priorités s’affichent en toutes lettres : Urgente, Prioritaire, Ensuite, Flexible.
- Noms fictifs dans les données de démonstration et les captures de la documentation.
- Style inspiré de macOS : neutres et gris système Apple en clair et en sombre, bleu système, boutons pleins en pilule, panneaux et survols plus arrondis.
- Mini Studio en Dynamic Island : toujours noire, pilule au repos, panneau arrondi une fois dépliée, bouton « Enregistrer » clair avec point rouge.
- L’île est ancrée en haut au centre de l’écran et ne se déplace plus. Elle s’ouvre au survol avec une animation à ressort (léger rebond), le contenu apparaît en fondu pendant que la forme grandit, puis elle se replie 380 ms après la sortie du curseur. Au lancement, elle reste ouverte 2,2 s pour se présenter.
- Le bouton cadenas « Garder ouvert » épingle le panneau ; la flèche « Replier » le referme.
- « Supprimer » arrête une capture sans la sauvegarder, après confirmation. Il efface l’audio, la vidéo, les pistes séparées, les repères et les images de la session. Le bouton est dans l’île, sur la page Enregistrer, dans la barre d’une nouvelle réunion et dans la capsule de la barre d’état.
- La page Enregistrer devient une carte noire « Live Activity » : statut, chrono, niveau sonore et toutes les commandes de capture (Pause, Repère, Supprimer, Arrêter et enregistrer).
- Un traitement en cours s’affiche dans une capsule noire animée avec « Annuler ».
- Notifications en île : une pilule noire s’ouvre en ressort en haut de la fenêtre (transcription prête, compte rendu prêt, enregistrement sauvegardé ou supprimé, repère ajouté), reste 3 secondes puis se replie. Quand seule l’île est visible, elle affiche la notification.
- Compte à rebours 3-2-1 dans l’île avant chaque capture, annulable. Il se désactive dans Paramètres › Capture.
- Arrêt automatique après un silence (15 min par défaut, réglable ou désactivable) et durée maximale facultative. Dans les deux cas la capture est sauvegardée.
- Repères nommés : le bouton Repère demande un nom ; le raccourci clavier ajoute toujours « Important » sans interrompre.
- Raccourcis pendant une capture : Ctrl+Maj+Espace pause, Ctrl+Maj+Fin arrêter et enregistrer, en plus de Ctrl+Maj+M et Ctrl+Maj+P.
- Choix du microphone dans Paramètres › Capture ; le micro par défaut de Windows est repris s’il est débranché.
- Design global : bouton « Enregistrer » en pilule noire sur chaque page (chrono et niveau en direct pendant une capture), carte d’accès rapide noire sur l’accueil, sélecteurs segmentés dans les paramètres.
- Système visuel unifié : cartes arrondies avec ombre douce, boutons en capsule, action principale en noir (blanc en thème sombre), un seul sélecteur segmenté partout, onglets soulignés en noir, fil d’Ariane discret au lieu du titre en double.
- Page Enregistrer refaite : sources en pastilles cliquables sur la carte de capture, onde sonore propre, options regroupées en liste (images, capture PNG, dossier, réglages), derniers enregistrements dans une carte avec badges de statut.
- Menu latéral : groupes nommés (Bibliothèque, Planifier, Outils), sélection en noir, recherche en capsule, mini île en bas qui ouvre Mini Studio et montre la capture en direct.
- Menus déroulants arrondis (Windows 11) avec bordure au thème, lignes plus aérées et survol rouge pâle sur les suppressions ; bouton « Options… » en capsule pleine.
- Montage : actions grisées tant qu’aucun passage n’est sélectionné ou sans historique, passages en cartes avec badge Conservé ou Exclu. Exports : formats égaux, sans faux choix présélectionné.
- Test automatique « tous les boutons » : chaque page, en clair et en sombre, chaque contrôle visible est cliqué puis l’écran redessiné ; rapport dans target/clics.txt.
- Alertes et menus : icône ronde, pied de fenêtre teinté, bouton principal noir, actions de suppression en rouge, choix courant coché en noir.
- Lecteur : bouton lecture et barre de progression à l’encre de l’île, horodatages assortis.
- Calendrier : jour choisi en noir, aujourd’hui en rouge, statuts des tâches en badges.
- Accueil : compteurs en tuiles chiffrées, cartes d’accès rapide harmonisées, état vide illustré.
- Pendant une capture, la barre d’état de la fenêtre principale affiche la même île noire avec chrono, niveau sonore, pause et arrêt.

## 1.2.1 · 17 décembre 2026

- Réduction automatique en capsule avec niveau sonore, durée, indicateur de pause et commandes au survol.
- Sélection multiple et confirmations adaptées aux thèmes clair et sombre.
- Traitement conjoint des deux pistes dans le même appel de prévisualisation Whisper avec sous-titres séparés.
- Client web installable, enregistrement local et liaison optionnelle avec le Studio Windows.

## 1.2.1 · Voyant de capture et transcription du 16 décembre 2026

- Voyant rouge animé en capture, pause fixe et indicateur gris pendant les transitions.
- Ajustement local du niveau sonore, fenêtres plus courtes en arabe et prise en compte des variantes vocalisées du lexique.
- En mode Précision, seconde écoute ciblée des passages sans texte après l’arrêt.

## 1.2.1 · Corbeille du 16 décembre 2026

- Suppression définitive d’une note depuis la corbeille après confirmation. Les sous-pages restent récupérables.
- Mise à jour des onglets et de l’historique. L’ouverture du Studio ne recrée plus automatiquement une note de réunion vide.

## 1.2.1 · Transcription et notes du 16 décembre 2026

- Direct sur pistes distinctes, transcription provisoire conservée séparément du résumé et mode audio Mix Maroc.
- Création, modèles, modification, duplication et suppression accessibles directement dans Mes notes.

## 1.2.1 · Mini Studio et confirmation du 16 décembre 2026

- Un interrupteur par source, icônes distinctes et bouton d’enregistrement en bas de la fenêtre dépliée.
- Confirmation en français avec les sources réellement disponibles, conservation locale et rappel du consentement.
- Menus de sélection et boutons harmonisés avec les thèmes clair et sombre.

## 1.2.1 · Navigation et historique du 16 décembre 2026

- Sources visibles sur la page de réunion, contrôles de capture et accès permanent aux fonctions principales.
- Historique daté, filtres audio et vidéo, état du traitement et fiche du média.
- Gestion des favoris, duplication et corbeille depuis Mes notes.

## 1.2.1 · Consultation des enregistrements

- Lecture audio et vidéo dans Séquences, affichage agrandi du partage d’écran et forme d’onde WAV.
- Navigation par phrase ou par intervalle, pause, réglage du son et sauts de dix secondes.

## 1.2.1 · Parcours réunion et notes

- Démarrage sur le sélecteur de sources, pause durant la saisie du titre et consultation par intervalles de 40 secondes.
- Notes de suivi, suppression des réunions de la bibliothèque et horaires avec rappels désactivables.
- Initialisation vide et protection des exports sans réunion.

## 1.2.1 · Révision locale du 15 décembre 2026

- Migration de la bibliothèque JSON vers SQLite, index de recherche et sauvegardes avec médias.
- Pistes audio séparées, file de transcription, captures avec OCR Windows et repères.
- Validation des engagements, échéances relatives, historique par projet et conservation des échanges locaux.
- Navigation dans la chronologie, extraits horodatés et tâches issues des captures.
- Import de réunions ICS, export de tâches ICS, PDF, JSON et ZIP. Icône de notification, installation par utilisateur et contrôles Windows automatisés.

Ferme l’ancienne instance et sauvegarde le dossier de données avant le premier démarrage. Les anciens exécutables 1.2.1 ne lisent pas les changements enregistrés dans SQLite. Voir le [bilan de recette](docs/LIVRAISON.md).
