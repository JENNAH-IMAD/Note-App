<div align="center">

<img src="docs/images/logo.svg" alt="" width="72" height="72" />

# NoteAI

**Enregistre tes réunions, transcris-les en local, transforme-les en notes et en tâches, et discute avec une IA gratuite qui tourne sur ton appareil.**<br/>
Windows · Android · iPhone · 99 langues, la darija en tête · sans compte ni cloud<br/>
**Site : [noteai-studio.vercel.app](https://noteai-studio.vercel.app)**

[![Windows](https://github.com/JENNAH-IMAD/Note-App/actions/workflows/windows.yml/badge.svg)](https://github.com/JENNAH-IMAD/Note-App/actions/workflows/windows.yml)
![Version](https://img.shields.io/badge/version-1.2.1-5b4df5)
![Rust](https://img.shields.io/badge/Rust-Win32%20·%20GDI-000000?logo=rust&logoColor=white)
![Flutter](https://img.shields.io/badge/Flutter-Android%20·%20iOS-02569B?logo=flutter&logoColor=white)
![Site](https://img.shields.io/badge/Site-Vite%20·%20React%2019-646CFF?logo=vite&logoColor=white)
![Whisper](https://img.shields.io/badge/STT-Whisper%20·%20MoulSot%20·%20fihrIA-111111)

[Fonctionnalités](#fonctionnalités) · [Captures](#captures) · [Installer](#installer) · [Moteurs](#moteurs-de-transcription) · [Compiler](#compiler-depuis-les-sources) · [Guide complet](docs/GUIDE.md)

<br/>

<img src="docs/images/accueil-sombre.png" alt="Accueil de NoteAI sur Windows, thème sombre, données fictives" width="68%" />
&nbsp;
<img src="docs/images/mobile-sombre.png" alt="Accueil de NoteAI sur téléphone, thème sombre, données fictives" width="22%" />

</div>

---

## Pourquoi NoteAI

- **Tout reste sur l’appareil.** La capture, la transcription, les comptes rendus et la recherche tournent en local. Aucun compte, aucun abonnement, aucun envoi vers un serveur.
- **Pensé pour le Maroc.** Darija, français, anglais et arabe, même mélangés dans une phrase. Des moteurs spécialisés en darija ([MoulSot](https://huggingface.co/atlasia/moulsot.v0.3), [fihrIA](https://huggingface.co/fihriaLab/fihrIA-ASR-1.7B)) complètent Whisper sur le PC.
- **Piloté à la voix.** « NoteAI, lance une réunion avec l’écran », « note : rappeler Sara », « tâche : envoyer le devis demain ».
- **Un assistant comme un chat.** Pose n’importe quelle question, à l’écrit ou à la voix, en français, anglais, arabe ou darija. Il répond, lit à voix haute, et peut lancer une réunion, ajouter une tâche ou une note. Le modèle tourne sur l’appareil : gratuit, sans compte, hors ligne.
- **Des réunions aux actions.** Points clés, décisions, tâches avec responsable et échéance, rappels Windows.
- **Deux applications indépendantes.** Le PC et le téléphone ont chacun leur bibliothèque et leur transcription. Rien ne les relie, rien ne transite entre eux.

## Fonctionnalités

| | Windows | Android et iPhone |
|---|:---:|:---:|
| Enregistrer le micro | ✓ | ✓ |
| Enregistrer le son du PC, en piste séparée | ✓ | — |
| Enregistrer l’écran | ✓ | Android uniquement |
| Transcription locale Whisper | Large V3 | Base, Small ou Large V3 Turbo |
| Moteurs darija MoulSot et fihrIA, horodatage WhisperX | ✓ optionnels | — |
| Transcription en direct pendant la réunion | ✓ | — |
| Points clés et tâches extraits de la transcription | ✓ | ✓ |
| Compte rendu rédigé par une IA locale (Ollama) | ✓ | — |
| Commandes vocales « NoteAI… » | ✓ | ✓ |
| Assistant IA façon chat, à l’écrit ou à la voix | ✓ Qwen3 8B (Ollama) | ✓ Gemma 4 E2B sur le téléphone |
| Questions sur les réunions et actions par l’assistant | ✓ | ✓ |
| Notes en blocs, sous-pages, favoris, corbeille | ✓ | Notes simples |
| Tâches : table, Kanban, horaire, calendrier, alarmes | ✓ | Liste et échéances |
| Lecteur, montage, captures d’écran avec OCR | ✓ | Lecture |
| Exports PDF, DOCX, JSON, ZIP, ICS | ✓ | Partage du texte |
| Thèmes clair et sombre | ✓ | ✓ |

## Captures

> Toutes les captures utilisent des données fictives.

![Assistant IA sur Windows : conversation en français et en darija, données fictives](docs/images/assistant.png)

| Capture audio et vidéo | Mémoire IA |
|---|---|
| ![Page Enregistrer](docs/images/capture.png) | ![Mémoire IA](docs/images/memoire.png) |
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

| Plateforme | Fichier | Configuration |
|---|---|---|
| **Windows** | `NoteAI-1.2.1-Setup.exe` | Windows 10 ou 11, 64 bits. Prévoir environ 20 Go pour les modèles. |
| **Android** | `NoteAI.apk` | Android 11 ou plus récent, 64 bits. Autorise l’installation depuis cette source. |
| **iPhone** | compilation Xcode ou CI | iOS 15.6 ou plus récent. Pas encore sur l’App Store. |

L’installateur et l’APK sont produits par les scripts du dépôt (voir [Compiler](#compiler-depuis-les-sources)) et proposés sur le site. Le binaire Windows n’est pas signé : Windows peut demander une confirmation.

### Premier lancement sur Windows

1. Ouvre NoteAI. Un exemple fictif présente les pages.
2. Choisis **Préparer les modèles** dans l’Accueil ou les Réglages : Whisper Large V3, FFmpeg et Ollama avec Qwen3 8B. Internet n’est utile que pour ce téléchargement.
3. Dans **Réglages → Transcription audio**, choisis **Mix Maroc** pour la darija mêlée de français, ou **Auto** pour les autres langues. Par défaut, la darija est écrite en **lettres latines**, comme on la tape au téléphone (« wach ghadi tji l la réunion? », 3, 7, 9), et les mots français restent en français dans la même phrase. **Écriture de la darija → Lettres arabes** garde l’écriture arabe.
4. Préviens les participants, puis clique sur **Enregistrer**, ou dis « NoteAI, lance une réunion ».
5. Ouvre **Assistant IA** dans le menu pour discuter librement avec le modèle local, au clavier ou avec le micro.

Le [guide complet](docs/GUIDE.md) détaille chaque écran.

### Sur le téléphone

Ouvre **Transcription** et télécharge un modèle une seule fois : *Rapide* (60 Mo), *Précis* (190 Mo) ou *Turbo* (574 Mo). Chaque modèle est vérifié par SHA-256. Ensuite tout fonctionne hors connexion. Le bouton micro de l’accueil ouvre l’assistant. Pour discuter de tout comme avec un chat, installe une fois **Gemma 4** depuis l’assistant (2 Go, gratuit) : il répond ensuite hors ligne.

## Commandes vocales

Dis « NoteAI » (« Note A I » ou « Note IA »), puis :

| Action | Français | English | العربية | Darija |
|---|---|---|---|---|
| Démarrer | lance une réunion | start a meeting | ابدأ الاجتماع | بدا الريونيون |
| Avec l’écran | lance une réunion avec l’écran | start a meeting with the screen | ابدأ الاجتماع مع الشاشة | بدا مع الشاشة |
| Pause | pause | pause the meeting | توقف مؤقتًا | وقف شوية |
| Reprendre | reprends | resume | تابع | كمل |
| Repère | ajoute un repère | add a marker | ضع علامة | دير علامة |
| Arrêter | arrête la réunion | stop the meeting | أنهِ الاجتماع | سالي الريونيون |
| Annuler | annule la réunion | cancel the meeting | ألغِ الاجتماع | لغي الريونيون |
| Note | nouvelle note | new note | ملاحظة جديدة | نوطة جديدة |

Une phrase qui n’est pas une commande part à l’assistant IA, qui y répond à voix haute. L’ancien nom, « Appel Studio », reste compris. En français, le plus fiable est de dire « NoteAI », d’attendre le signal de l’île, puis la commande.

La voix sert aussi à dicter : « note : rappeler Sara », « tâche : envoyer le devis demain ». Sur Windows, le français et l’anglais sont reconnus aussitôt ; l’arabe et la darija passent par Whisper en quelques secondes. Une réunion lancée à la voix démarre après un décompte 3-2-1, et « annule » demande toujours une confirmation avant de supprimer quoi que ce soit.

## Moteurs de transcription

| Moteur | Où | Usage |
|---|---|---|
| Whisper Large V3 (whisper.cpp) | Windows | Direct et transcription finale, 99 langues |
| fihrIA ASR 1.7B | Windows, optionnel | Retranscription darija et Mix Maroc, proposé en premier |
| MoulSot v0.3 | Windows, optionnel | Retranscription darija et Mix Maroc |
| WhisperX | Windows, optionnel | Horodatage mot par mot |
| Whisper Base, Small, Large V3 Turbo | Android et iPhone | Transcription sur le téléphone |

Les moteurs optionnels s’installent avec `scripts\install-stt.ps1 -Engine fihria` (ou `moulsot`, `whisperx`). Un essai comparatif sur un extrait en darija figure dans [docs/STT.md](docs/STT.md).

## Architecture

```text
src/                Application Windows en Rust (Win32, rendu GDI, SQLite)
├── application/    Commandes, traitements en arrière-plan, planification
├── domain/         Modèle de données, recherche, exports, migrations
├── media/          Capture audio et vidéo, lecteur, montage
├── platform/       Fenêtres, menus, dialogues, écoute vocale
├── presentation/   Dessin, thème, un module par écran
└── services/       Moteurs, transcription, IA locale
mobile/app/         Application Flutter Android et iPhone
web/                Site de présentation (Vite, React, Motion, GSAP), construit dans site/
scripts/            Vérification, installateur, APK, moteurs STT, site
docs/               Guide, transcription, audit, captures
```

Le détail des modules est dans [ARCHITECTURE.md](ARCHITECTURE.md).

## Compiler depuis les sources

**Windows.** Prérequis : Rust stable MSVC, outils de compilation Visual Studio, SDK Windows.

```powershell
cargo test --release --locked
cargo build --release --locked
.\scripts\verify.ps1                  # format, clippy, tests, build, rendus de démonstration
& "C:\Program Files (x86)\Inno Setup 6\ISCC.exe" scripts\appel.iss   # installateur dans dist\
```

**Mobile.** Prérequis : Flutter 3.50 ou plus récent ; Android NDK 29 ; un Mac avec Xcode pour l’iPhone.

```powershell
cd mobile\app
flutter test
..\..\scripts\mobile.ps1              # APK signé à la racine du dépôt
```

**Site.**

```powershell
.\scripts\site.ps1                    # copie l’installateur et l’APK dans web\public\downloads
cd web
npm ci
npm run build                         # produit site\
npm run preview                       # http://localhost:4173
```

En ligne sur [noteai-studio.vercel.app](https://noteai-studio.vercel.app) (Vercel, projet `noteapp`, dossier racine `web`) : chaque push sur `main` reconstruit et publie le site. Les fichiers à télécharger ne sont pas dans le dépôt : `.\scripts\site.ps1 -BaseUrl <adresse des fichiers>` écrit les liens vers leur hébergement (par exemple une version GitHub).

Le site construit se sert en HTTP : un double-clic sur le fichier HTML ne suffit pas.

## Confidentialité et limites

- Bibliothèque Windows dans `%LOCALAPPDATA%\AppelStudio`, base SQLite non chiffrée ; médias stockés à part.
- L’IA locale passe par Ollama sur `127.0.0.1:11434`. Aucune clé API.
- La transcription peut se tromper sur les noms propres, les phrases courtes et les alternances de langues. Les tâches proposées doivent être relues.
- Il n’y a pas de séparation automatique des voix : deux personnes sur la même source restent sur la même piste.
- Les tests automatisés utilisent des données fictives et ne mesurent pas le taux d’erreur de la transcription.

## Documentation

- [Guide d’utilisation Windows](docs/GUIDE.md)
- [Transcription et moteurs](docs/STT.md)
- [Application mobile](mobile/app/README.md)
- [Architecture](ARCHITECTURE.md) · [Contribuer](CONTRIBUTING.md) · [Journal des modifications](CHANGELOG.md)
- [Audit initial](docs/AUDIT.md) · [Bilan de livraison](docs/LIVRAISON.md)

## Auteur

**Imad Jennah** · [GitHub](https://github.com/JENNAH-IMAD) · [LinkedIn](https://www.linkedin.com/in/imad-jennah/)
