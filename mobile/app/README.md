# NoteAI mobile (Android et iPhone)

Application Flutter native : un seul code pour Android (`.apk`) et iPhone (`.ipa`). Elle fonctionne seule, sans le Studio du PC : enregistrement, bibliothèque et transcription restent sur le téléphone.

Même identité que le Studio du PC et le site : logo du Studio, encre profonde, accent iris et dégradé aurora sur l'action Enregistrer.

## Ce qu'elle fait

- **Accueil** : salutation, accès rapides (Enregistrer, Écran, Nouvelle note, Nouvelle tâche), compteurs (à faire, aujourd'hui, en retard), tâches à venir, derniers enregistrements et notes récentes.
- **Notes, tâches, réunions et corbeille** sur le téléphone, sans réseau (base SQLite privée).
- **Nouvelle capture**, comme la page Capture du PC : choisis la source, puis Démarrer.
  - **Micro** : enregistrement vocal en AAC (.m4a), avec décompte 3-2-1 facultatif.
  - **Écran** (Android) : vidéo MP4 de l'écran, avec ou sans le micro. Android demande l'accord à chaque capture.
  - Pendant la capture, une île noire en haut de l'écran donne Pause, Supprimer et Arrêter. Sur Android, la capture continue écran éteint et dans une autre application, avec Pause et Arrêter dans la notification.
- **Bulle flottante** (Android) : quand tu quittes l'application pendant une capture, une pilule noire reste par-dessus les autres applis (chrono, pause, arrêt, retour). On la déplace du doigt. Au premier usage, Android demande l'autorisation « Afficher par-dessus les autres applis ».
- **Réunions** : lecture audio ou vidéo (avance et retour de 10 s), renommer, partager le fichier, importer un fichier (m4a, mp4, wav, ogg, webm). Une capture coupée (application fermée de force, téléphone éteint) revient au lancement suivant si son fichier est lisible.
- **Transcription sur le téléphone** avec Whisper (whisper.cpp, paquet `whisper_ggml`), hors ligne :
  - langue au choix comme sur le PC : détection automatique, français, anglais, arabe ou darija ;
  - trois modèles : *Rapide* (60 Mo), *Précis* (190 Mo, conseillé pour l'arabe et la darija) ou *Turbo* (574 Mo, Whisper Large V3 Turbo, pour les téléphones récents), téléchargés une seule fois depuis le dépôt officiel de whisper.cpp et vérifiés (taille et SHA-256) ;
  - texte horodaté, points clés extraits comme l'aperçu instantané du PC, tâches proposées d'un geste, copier, partager, créer une note ;
  - fonctionne aussi pour les captures d'écran et les fichiers importés (conversion audio par FFmpeg sur le téléphone) ;
  - option « Transcrire après chaque enregistrement ». Réglages : bouton **Transcription** en haut à droite.
- **Sons** : un son par action (démarrer, pause, micro, repère, arrêt, note, tâche, suppression, rappel…), le même pack que sur le PC. **Transcription → Effets sonores** les coupe ; **Sons pendant la capture** coupe ceux des commandes pendant un enregistrement.

## Android

Depuis la racine du dépôt, dans PowerShell :

```powershell
.\scripts\mobile.ps1
```

Le script prend le SDK Flutter le plus récent installé (3.50 ou plus) et produit `AppelStudio.apk` à la racine, pour les téléphones ARM 32 et 64 bits (le NDK 29 est installé au premier build). Copie-le sur le téléphone et ouvre-le ; Android demande d'autoriser l'installation depuis cette source.

La clé de signature est créée une seule fois dans `%USERPROFILE%\.appel-studio\android`. Garde une copie de ce dossier : sans la même clé, une mise à jour ne peut pas s'installer par-dessus la version précédente.

## iPhone

Apple impose un Mac avec Xcode pour produire un `.ipa`. Sur le Mac :

1. Installe Flutter et Xcode, puis ouvre `mobile/app`.
2. Lance `flutter build ipa`, ou ouvre `ios/Runner.xcworkspace` dans Xcode et choisis ton équipe dans *Signing & Capabilities*.
3. Pour ton propre iPhone, un compte Apple gratuit suffit, mais l'application expire au bout de 7 jours. Pour la garder et la distribuer, passe par TestFlight avec un compte Apple Developer (99 $ par an).

Sur iPhone, la capture de l'écran et la bulle flottante n'existent pas : iOS les réserve à des extensions natives (« Broadcast Upload Extension » pour l'écran, « Live Activity » pour la Dynamic Island), écrites en Swift et compilées sur un Mac. L'enregistrement au micro, les notes, les tâches et la transcription fonctionnent (iOS 15.6 ou plus récent, exigé par whisper.cpp).

Sans Mac, le workflow GitHub **Application iPhone** (lancement manuel dans l'onglet Actions) compile l'application sur un Mac de GitHub. Il produit une archive non signée : c'est le fichier `NoteAI-<version>-iPhone-non-signe.ipa` proposé sur le site.

### Installer sur iPhone sans Mac

Apple n'accepte une application hors App Store que signée par un identifiant Apple. Sideloadly (ou AltStore) la signe avec le tien, depuis un PC Windows ou un Mac :

1. Télécharge `NoteAI-<version>-iPhone-non-signe.ipa` sur le [site](https://noteai-studio.vercel.app/#telecharger).
2. Installe Sideloadly (sideloadly.io). Sur Windows, il a aussi besoin d'iTunes et d'iCloud : suis ce qu'il indique au premier lancement.
3. Branche l'iPhone en USB, touche **Faire confiance** sur l'iPhone, glisse le fichier `.ipa` dans Sideloadly, entre ton identifiant Apple et clique sur **Start**. Si tu préfères, crée un identifiant Apple séparé pour cet usage.
4. Sur l'iPhone, ouvre **Réglages → Général → VPN et gestion de l'appareil**, touche ton identifiant Apple puis **Faire confiance**. Sur iOS 16 ou plus récent, active aussi **Réglages → Confidentialité et sécurité → Mode développeur** (l'iPhone redémarre).
5. Avec un identifiant Apple gratuit, l'application doit être réinstallée tous les 7 jours ; tes notes et réunions restent. AltStore peut s'en charger tout seul. Avec un compte Apple Developer (99 $ par an), elle tient un an.

## Tests

```powershell
flutter test   # logique, et rendus des écrans réécrits dans test/goldens
```

Les images de `test/goldens` montrent chaque écran en clair et en sombre, avec des données fictives.
