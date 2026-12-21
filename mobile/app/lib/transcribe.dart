import 'dart:async';
import 'dart:io';
import 'dart:math';

import 'package:crypto/crypto.dart';
import 'package:material_ui/material_ui.dart';
import 'package:path/path.dart' as path;
import 'package:path_provider/path_provider.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:whisper_ggml/whisper_ggml.dart';

import 'store.dart';
import 'sounds.dart';
import 'theme.dart';
import 'widgets.dart';

/// Whisper models the phone can run, as published by whisper.cpp. Downloaded
/// once, checked byte for byte, then everything happens on the phone.
enum Engine {
  fast('base-q5_1', 59707625, '422f1ae452ade6f30a004d7e5c6a43195e4433bc370bf23fac9cc591f01a8898', 'Rapide',
      'Whisper Base multilingue, plus léger'),
  precise('small-q5_1', 190085487, 'ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb', 'Précis',
      'Whisper Small, conseillé pour l’arabe et la darija'),
  turbo('large-v3-turbo-q5_0', 574041195, '394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2',
      'Turbo', 'Whisper Large V3 Turbo · option pour téléphones récents');

  const Engine(this.file, this.size, this.sha256, this.label, this.detail);
  final String file, sha256, label, detail;
  final int size;

  Uri get uri => Uri.parse('https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-$file.bin');
  String get megabytes => '${(size / 1000000).round()} Mo';
}

/// Languages of the meetings, as on the PC: code saved, name shown.
const languages = [
  ('auto', 'Détection automatique'),
  ('ma', 'Mix Maroc'),
  ('fr', 'Français'),
  ('en', 'English'),
  ('ar', 'العربية'),
  ('ary', 'Darija (الدارجة)'),
  ('de', 'Deutsch'),
  ('ru', 'Русский'),
  ('uk', 'Українська'),
  ('sq', 'Shqip'),
  ('es', 'Español'),
  ('it', 'Italiano'),
  ('pt', 'Português'),
  ('nl', 'Nederlands'),
  ('tr', 'Türkçe'),
  ('zh', '中文'),
  ('ja', '日本語'),
  ('ko', '한국어'),
  ('hi', 'हिन्दी'),
  ('pl', 'Polski'),
  ('ro', 'Română'),
  ('af', 'Afrikaans'),
  ('am', 'Amharic'),
  ('hy', 'Armenian'),
  ('as', 'Assamese'),
  ('az', 'Azerbaijani'),
  ('ba', 'Bashkir'),
  ('eu', 'Basque'),
  ('be', 'Belarusian'),
  ('bn', 'Bengali'),
  ('bs', 'Bosnian'),
  ('br', 'Breton'),
  ('bg', 'Bulgarian'),
  ('ca', 'Catalan'),
  ('hr', 'Croatian'),
  ('cs', 'Czech'),
  ('da', 'Danish'),
  ('et', 'Estonian'),
  ('fo', 'Faroese'),
  ('fi', 'Finnish'),
  ('gl', 'Galician'),
  ('ka', 'Georgian'),
  ('el', 'Greek'),
  ('gu', 'Gujarati'),
  ('ht', 'Haitian creole'),
  ('ha', 'Hausa'),
  ('he', 'Hebrew'),
  ('hu', 'Hungarian'),
  ('is', 'Icelandic'),
  ('id', 'Indonesian'),
  ('jw', 'Javanese'),
  ('kn', 'Kannada'),
  ('kk', 'Kazakh'),
  ('km', 'Khmer'),
  ('lo', 'Lao'),
  ('la', 'Latin'),
  ('lv', 'Latvian'),
  ('ln', 'Lingala'),
  ('lt', 'Lithuanian'),
  ('lb', 'Luxembourgish'),
  ('mk', 'Macedonian'),
  ('mg', 'Malagasy'),
  ('ms', 'Malay'),
  ('ml', 'Malayalam'),
  ('mt', 'Maltese'),
  ('mi', 'Maori'),
  ('mr', 'Marathi'),
  ('mn', 'Mongolian'),
  ('my', 'Myanmar'),
  ('ne', 'Nepali'),
  ('no', 'Norwegian'),
  ('nn', 'Nynorsk'),
  ('oc', 'Occitan'),
  ('ps', 'Pashto'),
  ('fa', 'Persian'),
  ('pa', 'Punjabi'),
  ('sa', 'Sanskrit'),
  ('sr', 'Serbian'),
  ('sn', 'Shona'),
  ('sd', 'Sindhi'),
  ('si', 'Sinhala'),
  ('sk', 'Slovak'),
  ('sl', 'Slovenian'),
  ('so', 'Somali'),
  ('su', 'Sundanese'),
  ('sw', 'Swahili'),
  ('sv', 'Swedish'),
  ('tl', 'Tagalog'),
  ('tg', 'Tajik'),
  ('ta', 'Tamil'),
  ('tt', 'Tatar'),
  ('te', 'Telugu'),
  ('th', 'Thai'),
  ('bo', 'Tibetan'),
  ('tk', 'Turkmen'),
  ('ur', 'Urdu'),
  ('uz', 'Uzbek'),
  ('vi', 'Vietnamese'),
  ('cy', 'Welsh'),
  ('yi', 'Yiddish'),
  ('yo', 'Yoruba'),
];

String languageName(String code) =>
    languages.firstWhere((l) => l.$1 == code, orElse: () => languages.first).$2;

/// Whisper knows Arabic; Darija is Arabic with a Moroccan prompt.
String whisperLanguage(String code) => switch (code) {
  'ary' => 'ar',
  'ma' => 'auto',
  _ => languages.any((entry) => entry.$1 == code) ? code : 'auto',
};

/// A first sentence in the spoken style: Whisper keeps the script and the
/// punctuation of the prompt.
String? languageHint(String code) => switch (code) {
      'fr' => 'Bonjour à tous. Voici la réunion de l’équipe.',
      'en' => 'Hello everyone. This is the team meeting.',
      'ar' => 'مرحبا بالجميع. هذا اجتماع الفريق.',
      'ary' => 'السلام عليكم، كيدايرين؟ دابا غادي نبداو الاجتماع ديال الفريق.',
      'ma' => 'دابا نبدأو la réunion. We keep the original words.',
      _ => null,
    };

/// "[01:05] Texte" per segment, the transcript format of the PC.
String transcriptOf(WhisperTranscribeResponse r) {
  final segments = r.segments ?? const [];
  if (segments.isEmpty) return r.text.trim();
  return [
    for (final s in segments)
      if (s.text.trim().isNotEmpty) '[${clock(s.fromTs.inMilliseconds)}] ${s.text.trim()}',
  ].join('\n');
}

// Word edges that also hold for Arabic: \b only knows ASCII letters.
const _a = r'(?<![\p{L}\p{N}_])', _z = r'(?![\p{L}\p{N}_])';
const _w = r'[\p{L}\p{N}]*';
final _clauses = RegExp(r'[^\r\n.!?؟…]+[.!?؟…]*', unicode: true);
final _stamp = RegExp(r'^\s*\[\d{1,2}(?::\d{2}){1,2}\]\s*');
final _priority = RegExp(
    '(?:$_a(?:décid$_w|valid$_w|confirm$_w|livr$_w|envoi$_w|demain|doit|dois|avant|deadline|will|must|agreed|please|'
    'tomorrow|send|urgent|khass?$_w|ghadi|sift$_w|gh?dda|tsenna|تافق$_w|خاص$_w|غادي|غدا|غداك|نصيفط$_w|تسنى|قبل|قرر$_w|واش)$_z|[?؟])',
    caseSensitive: false,
    unicode: true);
final _blocker = RegExp(
    '(?:$_a(?:machi|mashi|ماشي|مازال|tsenna|tsna|تسنى|حتى|7ta|ila|إلا|pas\\s+encore|ne\\s+pas|attends?|attendre|si|if|until|'
    'don[\'’]?t|do\\s+not|not\\s+yet|cancel$_w|annul$_w|wach|واش)$_z|[?؟])',
    caseSensitive: false,
    unicode: true);
final _action = RegExp(
    '$_a(?:doit|dois|devons|faut|envoy$_w|prépar$_w|valid$_w|confirm$_w|livr$_w|appel$_w|relanc$_w|must|need|send|prepare|'
    'call|deliver|follow|khass?$_w|khassna|sift$_w|nsift$_w|خاص$_w|خصنا|نصيفط$_w|صيفط$_w|وجد$_w)$_z',
    caseSensitive: false,
    unicode: true);

/// Up to four key sentences, in the order they were said: the instant,
/// strictly extractive preview of the PC. No model and no network.
List<String> keyPoints(String text) {
  final best = <(int, int, String)>[];
  var i = 0;
  for (final raw in text.split('\n')) {
    final line = raw.replaceFirst(_stamp, '');
    for (final m in _clauses.allMatches(line)) {
      final clause = m.group(0)!.trim();
      final n = i++;
      if (clause.runes.where((r) => RegExp(r'\p{L}', unicode: true).hasMatch(String.fromCharCode(r))).length < 3) {
        continue;
      }
      final score = min(_priority.allMatches(clause).length, 4) + (_blocker.hasMatch(clause) ? 1 : 0);
      if (best.length == 4 && score <= best[3].$1) continue;
      if (best.any((b) => b.$3.toLowerCase() == clause.toLowerCase())) continue;
      best.add((score, n, clause));
      best.sort((a, b) => b.$1.compareTo(a.$1));
      if (best.length > 4) best.removeLast();
    }
  }
  // Greetings only fill in when nothing was decided or asked.
  if (best.any((b) => b.$1 > 0)) best.removeWhere((b) => b.$1 == 0);
  best.sort((a, b) => a.$2.compareTo(b.$2));
  return [for (final b in best) b.$3.length > 280 ? '${b.$3.substring(0, 280)}…' : b.$3];
}

/// A key point that asks someone to do something: offered as a task.
bool soundsLikeTask(String sentence) => _action.hasMatch(sentence) && !sentence.trim().endsWith('?');

/// Transcription on the phone: the model, the language, and the meetings
/// being transcribed. Nothing leaves the phone except the one-time download
/// of the model.
class Transcriber extends ChangeNotifier {
  Transcriber._();
  static final instance = Transcriber._();

  String language = 'auto';
  Engine engine = Engine.fast;
  bool auto = false;
  final installed = <Engine>{};

  /// Download of a model: 0 to 1.
  final downloading = <Engine, double>{};

  /// Meetings being transcribed, by id: 0 to 1, or -1 while waiting for the model.
  final working = <String, double>{};
  bool _loaded = false;
  bool _hearing = false;

  bool get ready => installed.contains(engine);

  Future<Directory> _dir() async {
    final d = Directory(path.join((await getApplicationSupportDirectory()).path, 'whisper'));
    await d.create(recursive: true);
    return d;
  }

  Future<File> modelFile(Engine e) async => File(path.join((await _dir()).path, 'ggml-${e.file}.bin'));

  Future<void> load() async {
    if (_loaded) return;
    final prefs = await SharedPreferences.getInstance();
    language = prefs.getString('speech.language') ?? 'auto';
    engine = Engine.values.firstWhere((e) => e.name == prefs.getString('speech.engine'), orElse: () => Engine.fast);
    auto = prefs.getBool('speech.auto') ?? false;
    for (final e in Engine.values) {
      final f = await modelFile(e);
      if (await f.exists() && await f.length() == e.size) installed.add(e);
    }
    _loaded = true;
    notifyListeners();
  }

  Future<void> choose({String? language, Engine? engine, bool? auto}) async {
    final prefs = await SharedPreferences.getInstance();
    if (language != null) await prefs.setString('speech.language', this.language = language);
    if (engine != null) await prefs.setString('speech.engine', (this.engine = engine).name);
    if (auto != null) await prefs.setBool('speech.auto', this.auto = auto);
    notifyListeners();
  }

  /// Streams the model to a temporary file, checks its size and SHA-256,
  /// then puts it in place: a broken download never counts as a model.
  Future<void> download(Engine e) async {
    if (installed.contains(e) || downloading.containsKey(e)) return;
    downloading[e] = 0;
    notifyListeners();
    final target = await modelFile(e);
    final part = File('${target.path}.part');
    final client = HttpClient()..connectionTimeout = const Duration(seconds: 20);
    try {
      final response = await (await client.getUrl(e.uri)).close();
      if (response.statusCode != 200) throw Exception('Téléchargement impossible (${response.statusCode}).');
      final sink = part.openWrite();
      final digest = _DigestSink();
      final hasher = sha256.startChunkedConversion(digest);
      var received = 0, shown = 0.0;
      try {
        await for (final chunk in response) {
          sink.add(chunk);
          hasher.add(chunk);
          received += chunk.length;
          final now = received / e.size;
          if (now - shown >= 0.01) {
            downloading[e] = shown = now.clamp(0, 1);
            notifyListeners();
          }
        }
      } finally {
        await sink.close();
        hasher.close();
      }
      if (received != e.size || digest.value.toString() != e.sha256) {
        throw Exception('Modèle incomplet ou modifié : réessaie.');
      }
      await part.rename(target.path);
      installed.add(e);
    } catch (_) {
      if (await part.exists()) await part.delete();
      rethrow;
    } finally {
      client.close(force: true);
      downloading.remove(e);
      notifyListeners();
    }
  }

  Future<void> remove(Engine e) async {
    if (_hearing || working.isNotEmpty) return;
    final f = await modelFile(e);
    if (await f.exists()) await f.delete();
    installed.remove(e);
    notifyListeners();
  }

  /// A short sentence said to the assistant (16 kHz WAV), in the language of
  /// the meetings. The model stays loaded: the next sentence is quicker.
  Future<String> hear(String audio) async {
    await load();
    if (!ready) throw Exception('Télécharge d’abord le modèle de transcription (${engine.megabytes}).');
    if (_hearing || working.isNotEmpty) {
      throw Exception('Une transcription est déjà en cours sur le téléphone.');
    }
    _hearing = true;
    final selected = engine;
    final code = whisperLanguage(language);
    try {
      final result = await Whisper(model: WhisperModel.base).transcribe(
        transcribeRequest: TranscribeRequest(
          audio: audio,
          language: code,
          initialPrompt: switch (code) {
            'fr' => 'NoteAI, lance une réunion.',
            'en' => 'NoteAI, start a meeting.',
            'ar' => 'نوت إي آي، بدا الاجتماع.',
            _ => null,
          },
          threads: max(1, min(4, Platform.numberOfProcessors - 1)),
          isNoTimestamps: true,
          suppressNonSpeechTokens: true,
          keepModelLoaded: selected != Engine.turbo,
        ),
        modelPath: (await modelFile(selected)).path,
      );
      return result.text.replaceAll(RegExp(r'\[[^\]]*\]|\([^)]*\)'), '').trim();
    } finally {
      _hearing = false;
    }
  }

  /// Transcribes the recording of [item] on the phone and saves the text in
  /// the meeting. Downloads the model first when needed.
  Future<void> transcribe(Item item) async {
    if (working.containsKey(item.id)) return;
    if (_hearing || working.isNotEmpty) {
      throw Exception('Une transcription est déjà en cours sur le téléphone.');
    }
    working[item.id] = -1;
    notifyListeners();
    try {
      await load();
      final e = engine;
      final selectedLanguage = language;
      if (!installed.contains(e)) await download(e);
      if (!installed.contains(e)) {
        throw Exception('Attends la fin du téléchargement du modèle.');
      }
      final media = Store.instance.media(item);
      if (!await media.exists()) throw Exception('Enregistrement introuvable sur le téléphone.');
      working[item.id] = 0;
      notifyListeners();
      final result = await Whisper(model: WhisperModel.base).transcribe(
        transcribeRequest: TranscribeRequest(
          audio: media.path,
          language: whisperLanguage(selectedLanguage),
          initialPrompt: languageHint(selectedLanguage),
          threads: max(1, min(4, Platform.numberOfProcessors - 1)),
          // Long meetings: a phrase Whisper invents is not repeated to the end.
          maxContext: 64,
          suppressNonSpeechTokens: true,
        ),
        modelPath: (await modelFile(e)).path,
        onProgress: (percent) {
          working[item.id] = percent / 100;
          notifyListeners();
        },
      );
      final text = transcriptOf(result);
      if (text.trim().isEmpty) throw Exception('Aucune parole reconnue dans cet enregistrement.');
      item.body = text;
      await Store.instance.save(item);
      UiSounds.fire('14-transcription-prete');
    } finally {
      working.remove(item.id);
      notifyListeners();
    }
  }
}

class _DigestSink implements Sink<Digest> {
  late Digest value;
  @override
  void add(Digest data) => value = data;
  @override
  void close() {}
}

/// Réglages of the transcription: language, model, automatic transcription.
Future<void> showSpeechSettings(BuildContext context) {
  final t = Transcriber.instance;
  t.load();
  UiSounds.load();
  return showModalBottomSheet<void>(
    context: context,
    isScrollControlled: true,
    builder: (c) => ListenableBuilder(
      listenable: t,
      builder: (c, _) {
        final p = P.of(c);
        Widget title(String s) => Padding(
              padding: const EdgeInsets.fromLTRB(4, 16, 4, 8),
              child: Text(s, style: TextStyle(color: p.ink, fontSize: 16, fontWeight: FontWeight.w700)),
            );
        return SafeArea(
          child: SingleChildScrollView(
            padding: const EdgeInsets.fromLTRB(20, 0, 20, 20),
            child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, mainAxisSize: MainAxisSize.min, children: [
              Text('Transcription', style: TextStyle(color: p.ink, fontSize: 24, fontWeight: FontWeight.w800)),
              const SizedBox(height: 4),
              Text('Whisper fonctionne sur ce téléphone : tes réunions ne quittent jamais l’appareil.',
                  style: TextStyle(color: p.dim, fontSize: 14, height: 1.35)),
              title('Langue des réunions'),
              DropdownButton<String>(
                isExpanded: true,
                value: languages.any((entry) => entry.$1 == t.language) ? t.language : 'auto',
                items: [
                  for (final (code, name) in languages)
                    DropdownMenuItem(value: code, child: Text(name)),
                ],
                onChanged: (value) {
                  if (value != null) t.choose(language: value);
                },
              ),
              title('Modèle'),
              ValueListenableBuilder<bool>(
                valueListenable: UiSounds.enabled,
                builder: (_, enabled, _) => SwitchListTile(
                  value: enabled,
                  onChanged: UiSounds.setEnabled,
                  title: const Text('Effets sonores'),
                  subtitle: const Text('Démarrage, arrêt et confirmations'),
                ),
              ),
              ValueListenableBuilder<bool>(
                valueListenable: UiSounds.duringCapture,
                builder: (context, enabled, _) => SwitchListTile(
                  value: enabled,
                  onChanged: (value) async {
                    if (!value || await confirm(context, 'Sons pendant la capture ?',
                        'Les sons peuvent être entendus dans le fichier audio de la réunion.')) {
                      await UiSounds.setDuringCapture(value);
                    }
                  },
                  title: const Text('Sons pendant la capture'),
                  subtitle: const Text('Inclut la pause, la reprise et les repères'),
                ),
              ),
              for (final e in Engine.values) _engineRow(c, p, t, e),
              const SizedBox(height: 6),
              SwitchListTile(
                contentPadding: const EdgeInsets.symmetric(horizontal: 4),
                value: t.auto,
                onChanged: (v) => t.choose(auto: v),
                title: Text('Transcrire après chaque enregistrement',
                    style: TextStyle(color: p.ink, fontSize: 15.5, fontWeight: FontWeight.w600)),
                subtitle: Text('Quand le modèle est installé', style: TextStyle(color: p.dim, fontSize: 13)),
              ),
            ]),
          ),
        );
      },
    ),
  );
}

Widget _engineRow(BuildContext c, P p, Transcriber t, Engine e) {
  final on = t.engine == e;
  final progress = t.downloading[e];
  final have = t.installed.contains(e);
  return Padding(
    padding: const EdgeInsets.only(bottom: 8),
    child: Material(
      color: on ? p.irisTint : p.soft,
      borderRadius: BorderRadius.circular(18),
      clipBehavior: Clip.antiAlias,
      child: InkWell(
        onTap: () => t.choose(engine: e),
        child: Padding(
          padding: const EdgeInsets.fromLTRB(14, 12, 10, 12),
          child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
            Row(children: [
              Icon(on ? Icons.radio_button_checked_rounded : Icons.radio_button_unchecked_rounded,
                  color: on ? p.iris : p.dim),
              const SizedBox(width: 12),
              Expanded(
                child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                  Text('${e.label} · ${e.megabytes}',
                      style: TextStyle(color: p.ink, fontSize: 15.5, fontWeight: FontWeight.w700)),
                  Text(e.detail, style: TextStyle(color: p.dim, fontSize: 13)),
                ]),
              ),
              if (have)
                IconButton(
                  tooltip: 'Supprimer le modèle',
                  icon: Icon(Icons.delete_outline_rounded, color: p.dim),
                  onPressed: t.working.isNotEmpty ? null : () async {
                    if (await confirm(c, 'Supprimer le modèle ?', 'Il faudra le retélécharger (${e.megabytes}).',
                        action: 'Supprimer', danger: true)) {
                      await t.remove(e);
                    }
                  },
                )
              else if (progress == null)
                IconButton(
                  tooltip: 'Télécharger',
                  icon: Icon(Icons.download_rounded, color: p.ink),
                  onPressed: () => t.download(e).catchError((Object err) {
                    if (c.mounted) toast(c, err.toString().replaceFirst('Exception: ', ''));
                  }),
                ),
            ]),
            if (progress != null) ...[
              const SizedBox(height: 10),
              ClipRRect(
                borderRadius: BorderRadius.circular(99),
                child: LinearProgressIndicator(value: progress, minHeight: 6, color: p.iris, backgroundColor: p.card),
              ),
              const SizedBox(height: 4),
              Text('Téléchargement · ${(progress * 100).round()} %', style: TextStyle(color: p.dim, fontSize: 12.5)),
            ] else if (have)
              Padding(
                padding: const EdgeInsets.only(left: 36, top: 4),
                child: Text('Installé sur ce téléphone', style: TextStyle(color: P.green, fontSize: 12.5)),
              ),
          ]),
        ),
      ),
    ),
  );
}
