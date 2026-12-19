# Transcription locale · NoteAI 1.2.1

## Choisir la langue

Dans les réglages de transcription, choisis **Automatique** pour laisser Whisper détecter la langue. Les listes Windows, Android et iPhone permettent aussi d’imposer une langue, dont le français, l’anglais, l’allemand, le russe, l’ukrainien et l’albanais.

- **Arabe** utilise le mode arabe de Whisper. **Darija marocaine** ajoute un contexte marocain. **Mix Maroc** utilise la détection automatique avec un contexte marocain. Sur Windows, Mix Maroc utilise des intervalles plus courts.
- Utilise **Mix Maroc** pour des échanges qui passent de la darija au français ou à l’anglais. Sur mobile, le modèle peut privilégier la langue dominante du fichier. La précision varie selon le dialecte, l’accent et le niveau sonore.
- **Écriture de la darija** (Windows, Mix Maroc et Darija) : en **lettres latines** par défaut. Whisper et les moteurs darija écrivent en lettres arabes, y compris les mots français ; NoteAI réécrit ensuite chaque ligne : la darija en Arabizi (3 pour ع, 7 pour ح, 9 pour ق, kh, gh, ch), les mots français dans leur orthographe française, l’anglais en anglais. Le direct utilise un dictionnaire de mots fréquents et des règles ; la transcription finale passe en plus par le modèle local Qwen3 (environ une seconde par groupe de 30 lignes), qui ne traduit ni ne résume. Si le modèle est absent ou que sa réponse perd une ligne, les règles sont gardées.
- La langue de transcription est indépendante de celle du brief et des commandes de l’assistant. Les commandes de l’assistant restent prévues pour le français, l’anglais, l’arabe et la darija.

## Windows

Whisper Large V3 reste le moteur du direct et des transcriptions lancées automatiquement. Pour essayer un autre moteur sur une réunion, choisis **Transcrire** dans sa fiche, puis sélectionne un moteur. Après confirmation, le texte, les coupes et le brief sont remplacés uniquement si la transcription aboutit. Quand le micro et le son du PC ont été enregistrés séparément, le Studio conserve leurs étiquettes et leur chronologie.

| Option | Usage |
| --- | --- |
| fihrIA 1.7B | Spécialisé en darija et Mix Maroc : garde les mots français en lettres latines. Sous-titres par passage audio. |
| WhisperX | Transcription multilingue par Whisper Turbo, suivie d’un alignement lorsqu’un modèle local convient. Les passages restent lisibles si l’alignement est indisponible. Cette configuration ne sépare pas les voix d’une piste commune. |

### Installer les moteurs optionnels

Installe [uv](https://docs.astral.sh/uv/getting-started/installation/) puis ouvre PowerShell dans le dossier NoteAI. Exécute la commande correspondant au moteur souhaité.

```powershell
.\scripts\install-stt.ps1 -Engine fihria
.\scripts\install-stt.ps1 -Engine whisperx
```

Les téléchargements peuvent faire plusieurs gigaoctets. Qwen utilise PyTorch CUDA 12.8 par défaut. Ajoute `-Cpu` à la commande si tu veux installer son environnement CPU, qui peut être sensiblement plus lent. WhisperX utilise le CPU et précharge les modèles d’alignement arabe, français et anglais lorsqu’ils sont disponibles. Sa transcription peut fonctionner avec d’autres langues, avec horodatage au niveau des passages si l’alignement correspondant est absent.

Le script installe les dépendances Python 3.12, précharge les poids et marque le moteur comme prêt. Les fichiers sont enregistrés dans `%LOCALAPPDATA%\AppelStudio\Moteurs\STT`. Si la mémoire vidéo est occupée, fihrIA passe sur le processeur. Les réunions ne sont pas envoyées pour inférence. Avant le premier usage, prépare FFmpeg depuis les réglages Windows si nécessaire.

### Essai comparatif sur ce PC

Extrait public de 3 secondes en darija mêlée de français (échantillon du modèle fihrIA), sens : « mon téléphone est tombé et son écran s’est cassé ». Temps mesurés sur le PC de développement, chargement du modèle compris.

| Moteur | Texte obtenu | Temps |
|---|---|---|
| fihrIA 1.7B | تلفون ديالي طاح وتهرس ليه l'écran | 19 s |
| MoulSot v0.3 | تيليفون ديالي طاح وتهرس ليه ليكرون | 42 s |
| Whisper Large V3 | تليفون ديالي طاح وتهرس لي الإلكرون | 25 s |
| WhisperX | تليفون ديالي تاحو تحرسلي لك خو (avec horodatage par mot) | 50 s |

Un seul extrait ne mesure pas un taux d’erreur : c’est un contrôle que les moteurs fonctionnent et une indication. Seul fihrIA garde « l’écran » en lettres latines. Il est donc proposé en premier pour **Retranscrire** en darija ou Mix Maroc quand il est installé. MoulSot, deux fois plus lent et qui écrit aussi les mots français en lettres arabes, a été retiré de NoteAI. Whisper reste le moteur du direct et des autres langues ; WhisperX sert aux horodatages par mot.

## Android et iPhone

Dans **Transcription**, choisis un modèle et télécharge-le une fois. **Rapide** utilise Whisper Base, **Précis** utilise Whisper Small et **Turbo** utilise Whisper Large V3 Turbo quantifié (574 Mo). Essaie **Précis** pour la darija avant **Turbo** sur les téléphones avec peu de mémoire. Les moteurs fihrIA et WhisperX de cette livraison s’exécutent sur Windows. Le téléphone utilise sa propre bibliothèque et transcrit localement avec le modèle Whisper choisi.
