# NoteAI 1.2.1 sur téléphone et navigateur

Dans la version mobile native, ouvre **Transcription → Sons pendant la capture** pour entendre les signaux de pause, de reprise et de repère. Dans le navigateur, utilise **Sons pendant la capture**. Ces sons peuvent être repris dans le fichier audio. Le réglage est activé au départ dans l’application native et désactivé dans le navigateur. Le signal de départ joue avant la capture et le signal d’arrêt après sa fermeture.

La version mobile est une application web installable. La capsule apparaît dans la page pendant la capture. Touche le chrono pour accéder à **Pause**, **Reprendre** et **Arrêter**. Touche ailleurs pour réduire les commandes. Le point rouge indique une capture active. Les barres sont une animation sur mobile et suivent le niveau audio dans la version Windows.

## Même bibliothèque sur iPhone, Android et ordinateur

Utilise le **client web sur chacun des appareils**, y compris le PC. L’espace partagé enregistre notes, tâches et réunions dans une base SQLite personnelle sur une machine hôte. Cette machine doit rester accessible. Le Studio Windows peut être fermé. Si tu choisis un autre hôte, tu peux aussi éteindre le PC.

1. Extrais l’archive mobile sur l’hôte et installe Node.js 22.14 ou ultérieur. Ouvre un terminal dans le dossier `mobile`.
2. Pour un premier essai limité à cet ordinateur, lance `node start.mjs`. Ouvre l’adresse affichée dans deux navigateurs et utilise **Connexion** avec le même code. Arrête le service avec Ctrl+C avant de passer au réseau.
3. Pour tes téléphones, utilise un nom DNS privé accessible depuis tous les appareils et un certificat HTTPS reconnu sur chacun. Depuis le dossier mobile, adapte cette commande avec les chemins absolus de ton certificat et de ta clé

```powershell
node start.mjs studio.exemple.test C:\Certificats\studio-chain.pem C:\Certificats\studio-key.pem
```

4. Ouvre l’adresse affichée sur chaque appareil. Sur iPhone, utilise Safari → Partager → Sur l’écran d’accueil. Sur Android, utilise le menu de Chrome → Ajouter à l’écran d’accueil. Sur ordinateur, ouvre le site ou installe-le depuis le navigateur.
5. Dans chaque application installée, utilise **Connexion** et le code privé du terminal. Vérifie la mention **Espace partagé** avant d’ajouter tes données. Elles sont actualisées toutes les cinq secondes lorsque l’interface est libre. Une modification concurrente est refusée pour éviter d’écraser la version enregistrée.

Le code donne les droits de lecture, modification et suppression de tout l’espace. Utilise un réseau privé de confiance. Le code change à chaque redémarrage du lanceur et doit être ressaisi après rechargement. Les données restent dans `.appel-studio/partage/appel-partage.sqlite` du dossier personnel de l’hôte. Pour sauvegarder, arrête le service puis copie le dossier complet. Les médias sont limités à 64 Mio par fichier dans cet espace.

Ce mode est distinct de la bibliothèque Windows et du stockage local hors ligne. Il ne synchronise pas automatiquement les données existantes entre ces trois modes. Il ne lance pas Whisper. Pour transcrire, utilise la liaison Windows ci-dessous. Les deux serveurs utilisent par défaut le port 48217, choisis un seul mode à la fois sur la même machine.

## Utiliser la bibliothèque du Studio Windows

1. Utilise Windows x64 avec Node.js 22 installé dans `C:\Program Files\nodejs`. Node est facultatif si tu utilises seulement le Studio Windows.
2. Lance AppelStudio.exe. Ouvre **Réglages → Téléphone et navigateur → Activer la liaison**. Vérifie les droits indiqués avant de confirmer.
3. Ouvre l’adresse affichée sur le PC, normalement `http://127.0.0.1:48217`. Cette adresse fonctionne seulement sur ce PC. Le navigateur démarre sur sa propre bibliothèque.
4. Pour accéder aux données Windows, choisis **Connexion** et saisis le code privé affiché. Garde le Studio ouvert. **Déconnecter** revient aux données du navigateur. **Couper la liaison** sur Windows arrête le service et révoque le code pour tous les clients.

## Utiliser un téléphone sur le même réseau privé

Le PC doit avoir un nom réseau résolu depuis les deux appareils et un certificat HTTPS valide pour ce nom, reconnu par le téléphone. Le serveur refuse de démarrer sur le réseau sans certificat et clé. Aucun certificat, domaine, compte cloud ou règle de pare-feu n’est fourni. Ne publie ni la clé ni le code.

Ferme l’ancienne instance. Depuis le dossier de l’exécutable, remplace les exemples par ton nom DNS et les chemins absolus de tes fichiers PEM, puis lance dans PowerShell

```powershell
$env:STUDIO_HOST = 'studio.exemple.test'
$env:STUDIO_CERT = 'C:\Certificats\studio-chain.pem'
$env:STUDIO_KEY = 'C:\Certificats\studio-key.pem'
.\AppelStudio.exe
```

Active la liaison sur le PC. Sur le téléphone, ouvre exactement l’adresse HTTPS indiquée, avec le port. Le navigateur doit reconnaître le certificat sans alerte. Utilise **Ajouter à l’écran d’accueil** ou **Installer** si proposé. Tu peux ensuite utiliser la bibliothèque locale ou saisir ton code. Le code donne accès aux notes, tâches, transcriptions et médias du Studio et autorise les modifications indiquées ci-dessous. Utilise uniquement un appareil de confiance.

## Stockage local et liaison Windows

| Fonction | Sur cet appareil | Avec la liaison au PC |
| --- | --- | --- |
| Notes | Créer, modifier, rechercher, sélectionner et supprimer | Consulter, créer et modifier les notes de texte et les notes de séance. Les pages structurées restent en lecture seule. Corbeille à restaurer sur Windows. |
| Tâches | Créer, modifier, cocher, dater, supprimer et restaurer | Ajouter une tâche, terminer ou rouvrir. Planification détaillée dans Windows. |
| Réunions | Enregistrer, importer, relire et télécharger | Envoyer au Studio, consulter les transcriptions, lire les fichiers gérés par le Studio. |
| Stockage | IndexedDB du navigateur, par adresse et profil | SQLite et dossier médias de Windows. Actualisation toutes les cinq secondes lorsque la page est visible et libre. |

- Les deux bibliothèques restent séparées. Pour transmettre une capture locale, utilise son action d’envoi et le code du PC dès que sa liaison est disponible à la même adresse. Il n’y a pas de fusion automatique hors ligne. Télécharge tes fichiers importants avant d’effacer les données du navigateur.
- Le micro nécessite l’autorisation du navigateur. Le partage d’écran et son audio dépendent de l’appareil. Si le navigateur le permet, tu peux ajouter le micro à la vidéo. Préviens les participants. Garde la page ouverte, au premier plan, écran déverrouillé. Cette capsule ne remplace pas un indicateur système iOS ou Android.
- Les enregistrements en cours restent en mémoire jusqu’à l’arrêt et à la sauvegarde. Pour les longues réunions, privilégie Windows. Limite de transfert de 256 Mio par fichier. La lecture sur téléphone charge le fichier en mémoire et dépend des codecs. Les fichiers importés hors du dossier médias restent accessibles sur le PC uniquement.
- La transcription utilise Whisper sur le PC. Pour les formats compressés, vérifie aussi FFmpeg. Si la liaison est occupée, attends la fin du traitement. En cas d’interruption, vérifie la bibliothèque avant de renvoyer un fichier.

## Lancer l’interface web seule

Dans l’archive mobile extraite, ouvre PowerShell dans le dossier `mobile` puis exécute `node server.mjs`. Ce mode propose le stockage du navigateur sans connexion à SQLite. Arrête le serveur avec Ctrl+C. Pour joindre la bibliothèque de Windows, ferme ce serveur et active la liaison depuis le Studio.
