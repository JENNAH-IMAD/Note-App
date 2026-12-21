<div align="center">

<img src="docs/images/logo.png" alt="Logo NoteAI" width="112" height="112" />

# NoteAI

**Tes réunions, à la voix. Enregistre, transcris en local, transforme en notes et en tâches,<br/>et discute avec une IA gratuite qui tourne sur ton appareil.**

Windows · Android · iPhone · 99 langues, la darija en tête · sans compte ni cloud

[![Windows](https://github.com/JENNAH-IMAD/Note-App/actions/workflows/windows.yml/badge.svg)](https://github.com/JENNAH-IMAD/Note-App/actions/workflows/windows.yml)
![Version](https://img.shields.io/badge/version-1.2.1-5b4df5)
![Rust](https://img.shields.io/badge/Rust-Win32%20·%20GDI-000000?logo=rust&logoColor=white)
![Flutter](https://img.shields.io/badge/Flutter-Android%20·%20iOS-02569B?logo=flutter&logoColor=white)
![IA locale](https://img.shields.io/badge/IA%20locale-Qwen3%20·%20Gemma%204-111111)
![Transcription](https://img.shields.io/badge/Transcription-Whisper%20·%20fihrIA-111111)

### [🌐 noteai-studio.vercel.app](https://noteai-studio.vercel.app)

[Pourquoi NoteAI](#pourquoi-noteai) · [Fonctionnalités](#fonctionnalités) · [Assistant IA](#assistant-ia) · [Darija](#darija-et-langues-mélangées) · [Voix](#commandes-vocales) · [Sons](#sons) · [Installer](#installer) · [Compiler](#compiler-depuis-les-sources)

<br/>

<img src="docs/images/accueil-sombre.png" alt="Accueil de NoteAI sur Windows, thème sombre, données fictives" width="68%" />
&nbsp;
<img src="docs/images/mobile-sombre.png" alt="Accueil de NoteAI sur téléphone, thème sombre, données fictives" width="22%" />

</div>

---

## Pourquoi NoteAI

| | |
|---|---|
| 🔒 **Tout reste sur l’appareil** | Capture, transcription, comptes rendus, recherche et assistant tournent en local. Aucun compte, aucun abonnement, aucun envoi vers un serveur. |
| 🇲🇦 **Pensé pour le Maroc** | Darija, français, anglais et arabe, même mélangés dans une phrase. La darija s’écrit en lettres latines (3, 7, 9) avec les mots français en français. |
| 🎙️ **Piloté à la voix** | « NoteAI, lance une réunion avec l’écran », « note : rappeler Sara », « tâche : envoyer le devis demain ». |
| 💬 **Un assistant comme un chat** | Pose n’importe quelle question, à l’écrit ou à la voix. Il répond, lit à voix haute, et peut lancer une réunion ou ajouter une tâche. Gratuit et hors ligne. |
| ✅ **Des réunions aux actions** | Points clés, décisions, tâches avec responsable et échéance, rappels Windows. |
| 📱 **Deux applications indépendantes** | Le PC et le téléphone ont chacun leur bibliothèque et leur transcription. Rien ne les relie, rien ne transite entre eux. |

## Fonctionnalités

| | Windows | Android et iPhone |
|---|:---:|:---:|
| Enregistrer le micro | ✓ | ✓ |
| Enregistrer le son du PC, en piste séparée | ✓ | — |
| Enregistrer l’écran | ✓ | Android |
| Transcription locale | Whisper Large V3 | Whisper Base, Small ou Large V3 Turbo |
| Moteur darija fihrIA, horodatage mot par mot WhisperX | ✓ optionnels | — |
| Darija en lettres latines, mots français en français | ✓ | — |
| Transcription en direct pendant la réunion | ✓ | — |
| Points clés et tâches tirés de la transcription | ✓ | ✓ |
| Compte rendu rédigé par l’IA locale | ✓ | — |
| Commandes vocales « NoteAI… » | ✓ | ✓ |
| Assistant IA façon chat, à l’écrit ou à la voix | ✓ Qwen3 8B | ✓ Gemma 4 E2B |
| Notes en blocs, sous-pages, favoris, corbeille | ✓ | Notes simples |
| Tâches : table, Kanban, horaire, calendrier, alarmes | ✓ | Liste et échéances |
| Lecteur, montage, captures d’écran avec OCR | ✓ | Lecture |
| Exports PDF, DOCX, JSON, ZIP, ICS | ✓ | Partage du texte |
| Thèmes clair et sombre | ✓ | ✓ |

## Assistant IA

Une page **Assistant IA**, comme ChatGPT ou Claude, sur le PC et sur le téléphone. Tu écris ou tu parles ; il répond en direct, dans ta langue, et peut lire sa réponse à voix haute.

![Assistant IA sur Windows : conversation en français et en darija, données fictives](docs/images/assistant.png)

- **Il comprend tout**, pas seulement des mots-clés : français, anglais, arabe et darija, en lettres arabes ou latines.
- **Il agit** : lancer ou arrêter une réunion, ajouter une tâche avec son échéance (« demain », « vendredi », « غدا »), créer une note, chercher dans tes réunions.
- **Il n’invente rien sur tes réunions** : pour une question sur une réunion, il cherche d’abord dans tes transcriptions.
- **Gratuit et hors ligne** : Qwen3 8B par Ollama sur le PC, Gemma 4 E2B sur le téléphone (2 Go à installer une fois, Android 11 ou plus récent).

Une phrase dite après « NoteAI » qui n’est pas une commande part aussi à l’assistant, qui répond à voix haute.

## Darija et langues mélangées

Choisis **Mix Maroc** quand la conversation passe de la darija au français dans la même phrase. Par défaut, la transcription écrit la darija **en lettres latines**, comme on la tape au téléphone, et garde les mots français en français :

| Ce que Whisper entend | Ce que NoteAI écrit |
|---|---|
| واش البروجي واجد ولا مازال؟ | wach le projet wajd wla mazal? |
| خاصنا نصيفطو الديفي للكليان | khassna nsiftou le devis l le client |
| on valide la présentation et من بعد نشوفو البلانينغ | on valide la présentation et men b3d nchoufou le planning |

Pendant la réunion, un dictionnaire et des règles convertissent le texte aussitôt. À la transcription finale, le modèle local réécrit chaque ligne, sans traduire ni résumer. **Paramètres → Écriture de la darija → Lettres arabes** garde l’écriture arabe.

| Moteur | Où | Usage |
|---|---|---|
| Whisper Large V3 (whisper.cpp) | Windows | Direct et transcription finale, 99 langues |
| fihrIA ASR 1.7B | Windows, optionnel | Darija et Mix Maroc : garde les mots français en lettres latines, proposé en premier pour **Transcrire** |
| WhisperX | Windows, optionnel | Horodatage mot par mot |
| Whisper Base, Small, Large V3 Turbo | Android et iPhone | Transcription sur le téléphone |

Les moteurs optionnels s’installent avec `scripts\install-stt.ps1 -Engine fihria` (ou `whisperx`). L’essai comparatif est dans [docs/STT.md](docs/STT.md).

## Commandes vocales

Dis « NoteAI » (« Note A I », « Note IA » ; « Notre AI » est aussi compris), puis la commande :

| Action | Français | English | العربية | Darija |
|---|---|---|---|---|
| Démarrer | lance une réunion | start the meeting | ابدأ الاجتماع | بدا الريونيون · bda meeting |
| Avec l’écran | lance une réunion avec l’écran | start a meeting with the screen | ابدأ الاجتماع مع الشاشة | بدا مع الشاشة |
| Pause | mets en pause, pose la réunion | pause the meeting | توقف مؤقتًا | وقف شوية · wagaf réunion |
| Reprendre | reprends, reprendre la réunion | resume the meeting | تابع | كمل · kamel meeting |
| Repère | ajoute un repère | add a marker | ضع علامة | دير علامة |
| Arrêter | arrête, stoppe, termine | stop the meeting | أنهِ الاجتماع | سالي الريونيون · sali |
| Enregistrer | enregistre la réunion, sauvegarde-la | save the meeting | احفظ الاجتماع | سجل الريونيون · sajjel, save |
| Supprimer | annule la réunion, supprime-la | cancel the meeting | ألغِ الاجتماع | لغي الريونيون · msah meeting |
| Note | nouvelle note | new note | ملاحظة جديدة | نوطة جديدة |

- Chaque verbe se dit avec « la », « le », « la réunion », « l’enregistrement » ou « la capture » : « mets l’enregistrement en pause », « supprime-la ». Une phrase négative ne supprime rien (« ne supprime pas, enregistre-la »).
- La commande tient compte de ce qui se passe : « lance » pendant une pause reprend la réunion, et « supprime-la » dans les 3 minutes qui suivent l’arrêt propose de retirer la réunion qui vient d’être enregistrée, avec confirmation.
- En anglais, Windows comprend la commande aussitôt, d’une traite. En français, le plus fiable est de dire « NoteAI », d’attendre le signal de l’île, puis la commande ; Whisper la lit en quelques secondes si Windows ne l’a pas reconnue. La réponse s’affiche en entier sur l’île, même pendant l’enregistrement.
- La voix sert aussi à dicter : « note : rappeler Sara », « tâche : envoyer le devis demain ».
- Une réunion lancée à la voix démarre après un décompte 3-2-1 ; « supprime » demande toujours une confirmation avant d’effacer quoi que ce soit.
- L’ancien nom, « Appel Studio », reste compris.

## Sons

Un même pack de 22 sons sert sur le PC, le téléphone et le site : des sons numériques doux, accordés dans la même gamme pour que deux sons qui se suivent ne jurent pas. Chaque type d’action a le sien.

| Action | Son |
|---|---|
| Toucher un bouton, un interrupteur, modifier une note | Tic de verre très court, deux notes qui montent ou descendent |
| Démarrer une réunion | Souffle qui monte, grains qui grimpent, puis une cloche claire |
| Pause, reprise | Deux notes qui descendent, puis les mêmes qui remontent |
| Couper / réactiver le micro | Une note qui s’enfonce, comme couverte d’une main ; la même qui s’ouvre et remonte |
| Capture d’écran | Déclencheur de verre (ouverture, fermeture) et éclat de grains |
| Repère | Un ping cristallin |
| Arrêter et enregistrer | Cloche, puis grains qui retombent et se dissipent |
| Supprimer, restaurer | Les grains se dispersent ; à la restauration ils se rassemblent |
| Supprimer un enregistrement en cours | Dispersion plus longue et plus grave, pour ne pas la confondre avec une note |
| Tâche terminée, transcription prête | Accord majeur lumineux ; pour la transcription, données qui accélèrent avant l’accord |
| Notification, rappel | Carillon de deux notes ; le rappel joue trois notes, deux fois |
| Alerte, erreur | Deux impulsions de synthé ; une chute grave et courte |

Les sons des touches restent discrets ; les alertes s’entendent de loin. Pendant une capture, les commandes (pause, micro, repère, capture d’écran) ont leur son ; il peut s’entendre dans l’enregistrement, et **Sons pendant la capture** le coupe. Les fichiers sont générés par `node scripts/sounds.mjs` (48 kHz, sans échantillon externe), y compris l’intro du site, qui joue à l’ouverture de la page, ou au premier toucher si le navigateur bloque le son. Les sons du site sont toujours actifs.

## Captures

> Toutes les captures utilisent des données fictives.

| Capture audio et vidéo | Assistant IA |
|---|---|
| ![Page Enregistrer](docs/images/capture.png) | ![Assistant IA](docs/images/assistant.png) |
| **Séquences et transcription** | **Validation des engagements** |
| ![Séquences](docs/images/sequences.png) | ![Validation](docs/images/validation.png) |
| **NoteAI Mini et capsule de capture** | **Langues et Mix Maroc** |
| ![NoteAI Mini](docs/images/mini-actif.png) | ![Mix Maroc](docs/images/mix-maroc.png) |

<p align="center">
  <img src="docs/images/mobile-accueil.png" alt="Accueil mobile, thème clair" width="24%" />
  &nbsp;
  <img src="docs/images/mobile-reunion.png" alt="Réunion transcrite sur le téléphone" width="24%" />
  &nbsp;
  <img src="docs/images/mobile-sombre.png" alt="Accueil mobile, thème sombre" width="24%" />
</p>

## Installer

| Plateforme | Télécharger | Configuration |
|---|---|---|
| **Windows** | [Installeur](https://github.com/JENNAH-IMAD/Note-App/releases/download/v1.2.1/NoteAI-1.2.1-Setup.exe) · [portable (.zip)](https://github.com/JENNAH-IMAD/Note-App/releases/download/v1.2.1/NoteAI-1.2.1-Windows.zip) | Windows 10 ou 11, 64 bits. Prévoir environ 20 Go pour les modèles. |
| **Android** | [APK](https://github.com/JENNAH-IMAD/Note-App/releases/download/v1.2.1/NoteAI-1.2.1-Android.apk) | Android 11 ou plus récent, 64 bits. Autorise l’installation depuis cette source. |
| **iPhone** | [IPA non signée](https://github.com/JENNAH-IMAD/Note-App/releases/download/v1.2.1/NoteAI-1.2.1-iPhone-non-signe.ipa) | iOS 15.6 ou plus récent. Pas encore sur l’App Store : s’installe avec Sideloadly ou AltStore et ton identifiant Apple ([guide](mobile/app/README.md#installer-sur-iphone-sans-mac)). |

Les mêmes fichiers sont sur le [site](https://noteai-studio.vercel.app/#telecharger) et dans la [page des versions](https://github.com/JENNAH-IMAD/Note-App/releases/latest), avec leurs empreintes SHA-256. Le binaire Windows n’est pas signé : si Windows affiche « Windows a protégé votre ordinateur », choisis **Informations complémentaires → Exécuter quand même**.

**Premier lancement sur Windows**

1. Ouvre NoteAI. Un exemple fictif présente les pages.
2. Choisis **Préparer les modèles** dans l’Accueil ou les Paramètres : Whisper Large V3, FFmpeg et Ollama avec Qwen3 8B. Internet ne sert qu’à ce téléchargement.
3. Dans **Paramètres → Transcription audio**, choisis **Mix Maroc** pour la darija mêlée de français, ou **Auto** pour les autres langues.
4. Préviens les participants, puis clique sur **Enregistrer**, ou dis « NoteAI, lance une réunion ».
5. Ouvre **Assistant IA** dans le menu pour discuter avec le modèle local.

Le [guide complet](docs/GUIDE.md) détaille chaque écran.

**Sur le téléphone**

Ouvre **Transcription** et télécharge un modèle une seule fois : *Rapide* (60 Mo), *Précis* (190 Mo) ou *Turbo* (574 Mo), vérifié par SHA-256. Pour discuter de tout comme avec un chat, installe **Gemma 4** depuis l’assistant (2 Go). Ensuite tout fonctionne hors connexion.

## Compiler depuis les sources

**Windows** · Rust stable MSVC, outils de compilation Visual Studio, SDK Windows.

```powershell
.\scripts\verify.ps1                  # format, clippy, tests, build, rendus de démonstration
cargo build --release --locked
& "C:\Program Files (x86)\Inno Setup 6\ISCC.exe" scripts\appel.iss   # installateur dans dist\
```

**Mobile** · Flutter 3.50 ou plus récent, Android NDK 29, un Mac avec Xcode pour l’iPhone.

```powershell
cd mobile\app
flutter test
..\..\scripts\mobile.ps1              # APK signé à la racine du dépôt
..\..\scripts\icons.ps1               # icônes Android et iPhone depuis docs\images\logo.png
```

**Site** · Node 20 ou plus récent.

```powershell
.\scripts\site.ps1 -Release           # liens du site vers la version GitHub (tailles, SHA-256)
cd web
npm ci
npm run build                         # produit site\
npm run preview                       # http://localhost:4173
```

Le site est en ligne sur [noteai-studio.vercel.app](https://noteai-studio.vercel.app) : Vercel (projet `noteapp`, dossier racine `web`) le reconstruit à chaque push sur `main`. Les fichiers à télécharger ne sont pas dans le dépôt : ils sont joints à la [version GitHub](https://github.com/JENNAH-IMAD/Note-App/releases/latest), et `.\scripts\site.ps1 -Release` écrit les liens du site vers elle.

## Architecture

```text
src/                Application Windows en Rust (Win32, rendu GDI, SQLite)
├── application/    Commandes, traitements en arrière-plan, assistant, planification
├── domain/         Modèle de données, recherche, exports, migrations
├── media/          Capture audio et vidéo, lecteur, montage
├── platform/       Fenêtres, menus, dialogues, écoute vocale
├── presentation/   Dessin, thème, un module par écran
└── services/       Moteurs, transcription, darija en lettres latines, IA locale
mobile/app/         Application Flutter Android et iPhone
mobile/             Client web privé servi par le PC (Node.js, HTTPS sur le réseau)
web/                Site (Vite, React, Motion, GSAP), publié sur Vercel
scripts/            Vérification, installateur, APK, icônes, moteurs, site
docs/               Guide, transcription, logo, captures
```

Le détail des modules est dans [ARCHITECTURE.md](ARCHITECTURE.md).

## Confidentialité et limites

- Bibliothèque Windows dans `%LOCALAPPDATA%\AppelStudio` (nom gardé pour conserver les données existantes), base SQLite non chiffrée ; médias stockés à part.
- L’IA locale passe par Ollama sur `127.0.0.1:11434`. Aucune clé API, aucun service en ligne.
- La transcription peut se tromper sur les noms propres, les phrases courtes et les alternances de langues ; la darija en lettres latines suit l’orthographe la plus courante mais n’a pas de norme. Relis les tâches proposées.
- Pas de séparation automatique des voix : deux personnes sur la même source restent sur la même piste.
- Les tests automatisés utilisent des données fictives et ne mesurent pas le taux d’erreur.

## Documentation

- [Guide d’utilisation Windows](docs/GUIDE.md) · [Transcription et moteurs](docs/STT.md) · [Application mobile](mobile/app/README.md)
- [Architecture](ARCHITECTURE.md) · [Contribuer](CONTRIBUTING.md) · [Journal des modifications](CHANGELOG.md)
- [Audit initial](docs/AUDIT.md) · [Bilan de livraison](docs/LIVRAISON.md)

## Auteur

**Imad Jennah** · [GitHub](https://github.com/JENNAH-IMAD) · [LinkedIn](https://www.linkedin.com/in/imad-jennah/)
