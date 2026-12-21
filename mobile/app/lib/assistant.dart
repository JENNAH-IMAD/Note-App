import 'dart:async';
import 'dart:io';

import 'package:flutter/services.dart';
import 'package:flutter_tts/flutter_tts.dart';
import 'package:material_ui/material_ui.dart';
import 'package:path/path.dart' as path;
import 'package:path_provider/path_provider.dart';
import 'package:record/record.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'brain.dart';
import 'editor.dart';
import 'recorder.dart';
import 'store.dart';
import 'theme.dart';
import 'transcribe.dart';
import 'understand.dart';
import 'widgets.dart';

/// One line of the conversation.
class Line {
  Line(this.mine, this.text);
  final bool mine;
  String text;
}

String _t(String lang, String fr, String en, String ar) => switch (lang) { 'en' => en, 'ar' => ar, _ => fr };

String _today() {
  final n = DateTime.now();
  return '${n.year}-${n.month.toString().padLeft(2, '0')}-${n.day.toString().padLeft(2, '0')}';
}

/// "NoteAI" on the phone: it listens (Whisper, on the phone), understands
/// the four languages, acts on the library and the capture, and answers in
/// writing and aloud. Nothing goes to the PC nor to the Internet.
class Assistant extends ChangeNotifier {
  Assistant._();
  static final instance = Assistant._();

  final lines = <Line>[];
  bool speak = true, handsFree = false, listening = false, thinking = false;
  double level = 0;

  /// Seconds before a meeting asked by voice starts; 0 when none.
  int count = 0;
  Timer? _countdown;
  bool _loaded = false, _stopEar = false;

  // Created on first use: the visual tests never touch the microphone.
  late final _ear = AudioRecorder();
  late final _tts = FlutterTts();

  Future<void> load() async {
    if (_loaded) return;
    final prefs = await SharedPreferences.getInstance();
    speak = prefs.getBool('assistant.speak') ?? true;
    handsFree = prefs.getBool('assistant.handsFree') ?? false;
    _loaded = true;
    notifyListeners();
  }

  Future<void> choose({bool? speak, bool? handsFree}) async {
    final prefs = await SharedPreferences.getInstance();
    if (speak != null) await prefs.setBool('assistant.speak', this.speak = speak);
    if (handsFree != null) await prefs.setBool('assistant.handsFree', this.handsFree = handsFree);
    if (this.speak == false) await _tts.stop();
    notifyListeners();
  }

  /// Writes the answer, and says it when the voice is on.
  Future<void> reply(String text, String lang) async {
    lines.add(Line(false, text));
    notifyListeners();
    await _say(text, lang);
  }

  Future<void> _say(String text, String lang) async {
    if (!speak) return;
    try {
      await _tts.awaitSpeakCompletion(true);
      await _tts.setLanguage(switch (lang) { 'en' => 'en-US', 'ar' => 'ar-SA', _ => 'fr-FR' });
      await _tts.speak(text.replaceAll('•', '').replaceAll('« ', '').replaceAll(' »', ''));
    } catch (_) {}
  }

  /// Handles a sentence said or typed. False when nothing was understood.
  Future<bool> handle(String said, BuildContext context) async {
    final text = said.trim();
    if (text.isEmpty) return false;
    lines.add(Line(true, text));
    notifyListeners();
    final lang = replyLanguage(text);
    final rec = Recorder.instance;
    final store = Store.instance;
    switch (understand(text)) {
      // « lance » during a pause: the meeting goes on.
      case StartMeeting() when rec.running && rec.paused:
        await _control('resume', lang, context);
      // « enregistre la réunion » with nothing running: one starts, as on the PC.
      case Control(what: 'save') when !rec.running && count == 0:
        await reply(_t(lang, 'Réunion vocale dans 3 secondes. Dis « annule » pour l’arrêter.', 'Voice meeting in 3 seconds. Say “cancel” to stop it.',
            'اجتماع صوتي من دابا 3 ثواني. قول « لغي » باش توقفو.'), lang);
        _startIn(false, null);
      case StartMeeting(:final screen, :final title):
        if (rec.running || count > 0) {
          await reply(_t(lang, 'Une réunion est déjà en cours.', 'A meeting is already running.', 'كاين اجتماع خدام دابا.'), lang);
          return true;
        }
        if (screen && !Platform.isAndroid) {
          await reply(_t(lang, 'L’iPhone ne permet pas la capture de l’écran : je lance une réunion vocale.',
              'iPhone does not allow screen capture: starting a voice meeting.', 'الآيفون ما كيسمحش بتسجيل الشاشة: غادي نبدا اجتماع صوتي.'), lang);
        }
        await reply(
            _t(lang, '${screen ? 'Réunion avec l’écran' : 'Réunion vocale'}${title == null ? '' : ' « $title »'} dans 3 secondes. Dis « annule » pour l’arrêter.',
                '${screen ? 'Screen meeting' : 'Voice meeting'}${title == null ? '' : ' “$title”'} in 3 seconds. Say “cancel” to stop it.',
                '${screen ? 'اجتماع مع الشاشة' : 'اجتماع صوتي'}${title == null ? '' : ' « $title »'} من دابا 3 ثواني. قول « لغي » باش توقفو.'),
            lang);
        _startIn(screen && Platform.isAndroid, title);
      case Control(:final what, :final text):
        await _control(what, lang, context, text);
      case NewNote(:final body):
        if (body.isEmpty) {
          await reply(_t(lang, 'J’ouvre une nouvelle note.', 'Opening a new note.', 'غادي نحل ملاحظة جديدة.'), lang);
          if (context.mounted) await openEditor(context, Item());
        } else {
          final title = body.split(RegExp(r'\s+')).take(6).join(' ');
          await store.save(Item(title: title, body: body));
          await reply(_t(lang, 'Note créée : « $title ».', 'Note created: “$title”.', 'تزادت الملاحظة: « $title ».'), lang);
        }
      case NewTask(:final title, :final due):
        if (title.isEmpty) {
          await reply(_t(lang, 'J’ouvre une nouvelle tâche.', 'Opening a new task.', 'غادي نحل مهمة جديدة.'), lang);
          if (context.mounted) await openEditor(context, Item(kind: 'task'));
        } else {
          await store.save(Item(kind: 'task', title: title, due: due));
          final when = due.isEmpty ? '' : ' (${due.substring(8)}/${due.substring(5, 7)})';
          await reply(_t(lang, 'Tâche ajoutée : « $title »$when.', 'Task added: “$title”$when.', 'تزادت المهمة: « $title »$when.'), lang);
        }
      case Query(:final what, :final text):
        await reply(await _answer(what, text, lang), lang);
      case Unknown():
        // Free conversation: the model on the phone answers anything.
        if (await _converse(lang)) return true;
        await reply(
            _t(lang, 'Je n’ai pas compris. Essaie « lance une réunion », « note : … », « tâche : … demain » ou « mes tâches aujourd’hui ».',
                'I did not understand. Try “start a meeting”, “note: …”, “task: … tomorrow” or “my tasks today”.',
                'ما فهمتش. جرب « بدا الاجتماع »، « ملاحظة: … »، « مهمة: … غدا » ولا « المهام ديال اليوم ».'),
            lang);
        return false;
    }
    return true;
  }

  void _startIn(bool screen, String? title) {
    count = 3;
    notifyListeners();
    _countdown?.cancel();
    _countdown = Timer.periodic(const Duration(seconds: 1), (t) async {
      HapticFeedback.selectionClick();
      if (--count > 0) return notifyListeners();
      t.cancel();
      _stopEar = true;
      if (listening) await _ear.stop();
      notifyListeners();
      await Recorder.instance.start(screen: screen, title: title);
    });
  }

  Future<void> _control(String what, String lang, BuildContext context, [String text = '']) async {
    final rec = Recorder.instance;
    if (count > 0 && (what == 'cancel' || what == 'stop')) {
      _countdown?.cancel();
      count = 0;
      return reply(_t(lang, 'C’est annulé, rien n’a été enregistré.', 'Cancelled, nothing was recorded.', 'تلغى، ما تسجل والو.'), lang);
    }
    if (!rec.running) {
      return reply(_t(lang, 'Aucune réunion en cours.', 'No meeting is running.', 'ما كاين حتى اجتماع دابا.'), lang);
    }
    switch (what) {
      case 'pause' || 'resume':
        if (rec.paused != (what == 'resume')) {
          return reply(_t(lang, what == 'pause' ? 'Déjà en pause.' : 'Ça enregistre déjà.', what == 'pause' ? 'Already paused.' : 'Already recording.',
              what == 'pause' ? 'راه واقف.' : 'راه كيسجل.'), lang);
        }
        await rec.togglePause();
        return reply(_t(lang, what == 'pause' ? 'En pause.' : 'C’est reparti.', what == 'pause' ? 'Paused.' : 'Recording again.',
            what == 'pause' ? 'وقفت شوية.' : 'رجعت نسجل.'), lang);
      case 'marker':
        rec.mark(text);
        final at = clock(rec.elapsed);
        return reply(_t(lang, 'Repère ajouté à $at${text.isEmpty ? '' : ' : « $text »'}.', 'Marker added at $at${text.isEmpty ? '' : ': “$text”'}.',
            'تزادت علامة ف $at${text.isEmpty ? '' : ': « $text »'}.'), lang);
      case 'cancel':
        if (!context.mounted) return;
        if (await confirm(context, 'Supprimer la capture ?', 'L’enregistrement en cours sera effacé.', action: 'Supprimer', danger: true)) {
          await rec.stop(keep: false);
          return reply(_t(lang, 'Capture supprimée.', 'Capture deleted.', 'تمسح التسجيل.'), lang);
        }
        return reply(_t(lang, 'D’accord, je continue.', 'OK, still recording.', 'واخا، كنكمل.'), lang);
      default:
        await rec.stop(title: text);
        final named = text.isEmpty ? '' : ' « $text »';
        return reply(_t(lang, 'Réunion$named enregistrée dans Mes réunions.', 'Meeting$named saved in My meetings.',
            'تسجل الاجتماع$named فالاجتماعات ديالي.'), lang);
    }
  }

  /// Gemma answers the conversation, word by word. False when it is not installed.
  Future<bool> _converse(String lang) async {
    final brain = Brain.instance;
    await brain.load();
    if (!brain.ready) return false;
    final history = [for (final l in lines) (l.mine, l.text)];
    final line = Line(false, '');
    lines.add(line);
    thinking = true;
    notifyListeners();
    try {
      await for (final piece in brain.answer(history, lang)) {
        line.text += piece;
        notifyListeners();
      }
    } catch (e) {
      line.text = _t(lang, 'Je n’ai pas pu répondre : $e', 'I could not answer: $e', 'ما قدرتش نجاوب: $e');
    } finally {
      thinking = false;
      line.text = line.text.trim().isEmpty ? '…' : line.text.trim();
      notifyListeners();
    }
    await _say(line.text, lang);
    return true;
  }

  Future<String> _answer(String what, String text, String lang) async {
    final store = Store.instance;
    final day = _today();
    String list(Iterable<Item> items) => items.take(4).map((i) => '• ${i.title.isEmpty ? 'Sans titre' : i.title}').join('\n');
    switch (what) {
      case 'today' || 'late' || 'tasks':
        final pending = (await store.list('task')).where((t) => !t.done).toList();
        final shown = switch (what) {
          'today' => pending.where((t) => t.due == day).toList(),
          'late' => pending.where((t) => t.due.isNotEmpty && t.due.compareTo(day) < 0).toList(),
          _ => pending,
        };
        if (shown.isEmpty) {
          return _t(lang, what == 'late' ? 'Aucune tâche en retard.' : 'Rien à faire ${what == 'today' ? 'aujourd’hui' : 'pour l’instant'}.',
              what == 'late' ? 'No late task.' : 'Nothing to do ${what == 'today' ? 'today' : 'for now'}.',
              what == 'late' ? 'ما كاين حتى مهمة متأخرة.' : 'ما كاين والو ${what == 'today' ? 'اليوم' : 'دابا'}.');
        }
        final head = _t(lang,
            '${shown.length} tâche${shown.length > 1 ? 's' : ''} ${what == 'today' ? 'pour aujourd’hui' : what == 'late' ? 'en retard' : 'à faire'} :',
            '${shown.length} task${shown.length > 1 ? 's' : ''} ${what == 'today' ? 'for today' : what == 'late' ? 'late' : 'to do'}:',
            '${shown.length} ${what == 'today' ? 'ديال اليوم' : what == 'late' ? 'متأخرين' : 'باقيين'}:');
        return '$head\n${list(shown)}';
      case 'notes':
        final notes = await store.list('note');
        if (notes.isEmpty) return _t(lang, 'Aucune note pour l’instant.', 'No note yet.', 'ما كاين حتى ملاحظة.');
        return '${_t(lang, '${notes.length} note(s), les dernières :', '${notes.length} note(s), the latest:', '${notes.length} ملاحظات، آخر وحدين:')}\n${list(notes)}';
      case 'last':
        final meetings = await store.list('meeting');
        if (meetings.isEmpty) return _t(lang, 'Aucune réunion enregistrée.', 'No meeting recorded yet.', 'ما كاين حتى اجتماع مسجل.');
        final m = meetings.first;
        if (!m.transcribed) {
          return _t(lang, 'La dernière réunion, « ${m.title} », n’est pas encore transcrite : ouvre-la et touche Transcrire.',
              'The last meeting, “${m.title}”, is not transcribed yet: open it and tap Transcrire.',
              'آخر اجتماع « ${m.title} » مازال ما تكتبش: حلو وكليكي على Transcrire.');
        }
        final points = keyPoints(m.body);
        return '${_t(lang, 'Dernière réunion, « ${m.title} » :', 'Last meeting, “${m.title}”:', 'آخر اجتماع « ${m.title} »:')}\n'
            '${points.isEmpty ? m.body.split('\n').take(3).join('\n') : points.map((x) => '• $x').join('\n')}';
      case 'search':
        final q = plain(text).trim();
        if (q.isEmpty) return _t(lang, 'Que faut-il chercher ?', 'What should I look for?', 'شنو نقلب عليه؟');
        final all = [for (final k in ['note', 'task', 'meeting']) ...await store.list(k)];
        final found = all.where((i) => plain('${i.title} ${i.body}').contains(q)).toList();
        if (found.isEmpty) return _t(lang, 'Rien trouvé pour « $text ».', 'Nothing found for “$text”.', 'ما لقيت والو على « $text ».');
        return '${_t(lang, '${found.length} résultat(s) :', '${found.length} result(s):', '${found.length} نتيجة:')}\n${list(found)}';
      default:
        return _t(lang,
            'Je peux :\n• lancer une réunion vocale ou avec l’écran (« lance la réunion Point hebdo »)\n• mettre en pause, reprendre, arrêter, annuler\n• créer une note (« note : … ») ou une tâche (« tâche : envoyer le devis vendredi »)\n• te dire tes tâches du jour ou en retard, résumer la dernière réunion, chercher dans tes notes',
            'I can:\n• start a voice or screen meeting (“start the meeting Weekly”)\n• pause, resume, stop, cancel\n• create a note (“note: …”) or a task (“task: send the quote Friday”)\n• tell your tasks for today or late ones, sum up the last meeting, search your notes',
            'نقدر:\n• نبدا اجتماع صوتي ولا مع الشاشة\n• نوقف شوية، نكمل، نسالي، نلغي\n• نزيد ملاحظة (« ملاحظة: … ») ولا مهمة (« مهمة: … غدا »)\n• نقولك المهام ديال اليوم، نلخص آخر اجتماع، نقلب فالملاحظات');
    }
  }

  /// Listens to one sentence: stops after a short silence, then Whisper reads
  /// it on the phone. In hands-free mode, listens again after the answer.
  Future<void> listen(BuildContext context) async {
    if (listening || thinking) return;
    final lang = replyLanguage(lines.where((l) => l.mine).lastOrNull?.text ?? 'fr');
    if (Recorder.instance.running) {
      return reply(_t(lang, 'Le micro enregistre la réunion : écris-moi « pause » ou « arrête », ou utilise l’île.',
          'The microphone is recording the meeting: type “pause” or “stop”, or use the island.', 'الميكرو خدام فالاجتماع: كتب « وقف » ولا استعمل الجزيرة.'), lang);
    }
    final speech = Transcriber.instance;
    await speech.load();
    if (!speech.ready) {
      return reply(_t(lang, 'Pour m’écouter, télécharge d’abord le modèle de transcription (${speech.engine.megabytes}, une seule fois) : bouton Transcription en haut.',
          'To hear you, download the transcription model first (${speech.engine.megabytes}, once): Transcription button at the top.',
          'باش نسمعك، نزل الموديل ديال الكتابة (${speech.engine.megabytes}، مرة وحدة): زر Transcription لفوق.'), lang);
    }
    if (!await _ear.hasPermission()) {
      return reply(_t(lang, 'Autorise le micro dans les réglages du téléphone.', 'Allow the microphone in the phone settings.', 'عطي الإذن للميكرو فالإعدادات.'), lang);
    }
    await _tts.stop();
    final file = path.join((await getTemporaryDirectory()).path, 'assistant.wav');
    _stopEar = false;
    listening = true;
    notifyListeners();
    HapticFeedback.lightImpact();
    var heard = false;
    final start = DateTime.now();
    var last = start;
    final done = Completer<void>();
    StreamSubscription<Amplitude>? sub;
    try {
      await _ear.start(const RecordConfig(encoder: AudioEncoder.wav, sampleRate: 16000, numChannels: 1), path: file);
      sub = _ear.onAmplitudeChanged(const Duration(milliseconds: 100)).listen((a) {
        final now = DateTime.now();
        level = ((a.current + 50) / 50).clamp(0.0, 1.0);
        if (a.current > -38) {
          heard = true;
          last = now;
        }
        notifyListeners();
        final quiet = now.difference(last) > const Duration(milliseconds: 1300);
        if (_stopEar || (heard && quiet) || now.difference(start) > const Duration(seconds: 12) ||
            (!heard && now.difference(start) > const Duration(seconds: 6))) {
          if (!done.isCompleted) done.complete();
        }
      });
      await done.future;
    } catch (_) {
    } finally {
      await sub?.cancel();
      try {
        await _ear.stop();
      } catch (_) {}
      listening = false;
      level = 0;
      notifyListeners();
    }
    if (!heard || _stopEar) return;
    thinking = true;
    notifyListeners();
    String said;
    try {
      said = await speech.hear(file);
    } catch (e) {
      thinking = false;
      notifyListeners();
      return reply(e.toString().replaceFirst('Exception: ', ''), lang);
    }
    thinking = false;
    notifyListeners();
    if (said.isEmpty) return;
    if (!context.mounted) return;
    final understood = await handle(said, context);
    if (handsFree && understood && count == 0 && !Recorder.instance.running && context.mounted) {
      await listen(context);
    }
  }

  void stopListening() {
    _stopEar = true;
    notifyListeners();
  }
}

/// Opens the conversation with the Studio.
Future<void> openAssistant(BuildContext context, {bool listen = false}) =>
    Navigator.of(context).push(MaterialPageRoute(builder: (_) => AssistantPage(listenAtStart: listen)));

class AssistantPage extends StatefulWidget {
  const AssistantPage({super.key, this.listenAtStart = false});
  final bool listenAtStart;
  @override
  State<AssistantPage> createState() => _AssistantPageState();
}

class _AssistantPageState extends State<AssistantPage> {
  final a = Assistant.instance;
  final field = TextEditingController();
  final scroll = ScrollController();

  static const _examples = [
    'Lance une réunion',
    'Lance une réunion avec l’écran',
    'Note : rappeler Karim pour le devis',
    'Tâche : envoyer le devis vendredi',
    'Mes tâches aujourd’hui',
    'Résume la dernière réunion',
    'بدا الاجتماع',
    'Start a meeting',
    'Aide-moi à préparer une présentation claire',
    'كيفاش نقاد اجتماع ناجح؟',
  ];

  @override
  void initState() {
    super.initState();
    a.load();
    Brain.instance.load();
    a.addListener(_follow);
    if (widget.listenAtStart) WidgetsBinding.instance.addPostFrameCallback((_) => a.listen(context));
  }

  @override
  void dispose() {
    a.removeListener(_follow);
    a.stopListening();
    super.dispose();
  }

  void _follow() {
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (scroll.hasClients) {
        scroll.animateTo(scroll.position.maxScrollExtent, duration: const Duration(milliseconds: 250), curve: Curves.easeOut);
      }
    });
  }

  Future<void> send(String text) async {
    field.clear();
    await a.handle(text, context);
  }

  @override
  Widget build(BuildContext context) {
    final p = P.of(context);
    return ListenableBuilder(
      listenable: Listenable.merge([a, Recorder.instance]),
      builder: (context, _) => Scaffold(
        appBar: AppBar(
          backgroundColor: p.bg,
          surfaceTintColor: Colors.transparent,
          leading: IconButton(
              icon: Icon(Icons.arrow_back_ios_new_rounded, color: p.ink, size: 20), onPressed: () => Navigator.pop(context)),
          title: Row(mainAxisSize: MainAxisSize.min, children: [
            const Mark(size: 24),
            const SizedBox(width: 8),
            Text('Assistant', style: TextStyle(color: p.ink, fontSize: 17, fontWeight: FontWeight.w700)),
          ]),
          centerTitle: true,
          actions: [
            IconButton(
              tooltip: a.speak ? 'Réponses parlées' : 'Réponses écrites',
              icon: Icon(a.speak ? Icons.volume_up_rounded : Icons.volume_off_rounded, color: a.speak ? p.iris : p.dim),
              onPressed: () => a.choose(speak: !a.speak),
            ),
            IconButton(
              tooltip: 'Mains libres',
              icon: Icon(Icons.all_inclusive_rounded, color: a.handsFree ? p.iris : p.dim),
              onPressed: () {
                a.choose(handsFree: !a.handsFree);
                toast(context, a.handsFree
                    ? 'Mains libres : j’écoute à nouveau après chaque réponse'
                    : 'Mains libres désactivé');
              },
            ),
          ],
        ),
        body: SafeArea(
          child: Column(children: [
            Expanded(
              child: a.lines.isEmpty
                  ? _welcome(p)
                  : ListView.builder(
                      controller: scroll,
                      padding: const EdgeInsets.fromLTRB(16, 8, 16, 16),
                      itemCount: a.lines.length,
                      itemBuilder: (_, i) => Appear(key: ValueKey(i), child: _bubble(p, a.lines[i])),
                    ),
            ),
            _brainCard(p),
            if (a.count > 0) _countdown(p),
            if (Recorder.instance.running)
              Padding(
                padding: const EdgeInsets.fromLTRB(16, 0, 16, 8),
                child: Tag('Réunion en cours · écris « pause » ou « arrête »', tone: 4),
              ),
            _composer(p),
          ]),
        ),
      ),
    );
  }

  Widget _welcome(P p) => ListView(padding: const EdgeInsets.fromLTRB(24, 30, 24, 16), children: [
        Center(
          child: Container(
            width: 84,
            height: 84,
            decoration: BoxDecoration(
              gradient: P.auroraGradient,
              shape: BoxShape.circle,
              boxShadow: [BoxShadow(color: P.aurora[1].withValues(alpha: 0.35), blurRadius: 30, offset: const Offset(0, 10))],
            ),
            child: const Icon(Icons.graphic_eq_rounded, color: Colors.white, size: 38),
          ),
        ),
        const SizedBox(height: 18),
        Text('Parle à NoteAI', textAlign: TextAlign.center, style: TextStyle(color: p.ink, fontSize: 26, fontWeight: FontWeight.w800, letterSpacing: -0.5)),
        const SizedBox(height: 6),
        Text('Français, anglais, arabe ou darija. Tout se passe sur ce téléphone.',
            textAlign: TextAlign.center, style: TextStyle(color: p.dim, fontSize: 15, height: 1.35)),
        const SizedBox(height: 22),
        Wrap(alignment: WrapAlignment.center, spacing: 8, runSpacing: 8, children: [
          for (final e in _examples)
            ActionChip(label: Text(e), onPressed: () => send(e)),
        ]),
      ]);

  /// Until Gemma is on the phone, the assistant only knows its orders: offer it.
  Widget _brainCard(P p) => ListenableBuilder(
        listenable: Brain.instance,
        builder: (context, _) {
          final b = Brain.instance;
          if (b.ready || !Brain.supported) return const SizedBox.shrink();
          final pct = b.progress;
          return Container(
            margin: const EdgeInsets.fromLTRB(16, 0, 16, 10),
            padding: const EdgeInsets.fromLTRB(16, 12, 12, 12),
            decoration: BoxDecoration(color: p.card, borderRadius: BorderRadius.circular(18), boxShadow: p.lift),
            child: Row(children: [
              Container(
                width: 36,
                height: 36,
                decoration: const BoxDecoration(gradient: P.auroraGradient, shape: BoxShape.circle),
                child: const Icon(Icons.auto_awesome_rounded, color: Colors.white, size: 19),
              ),
              const SizedBox(width: 12),
              Expanded(
                child: Column(crossAxisAlignment: CrossAxisAlignment.start, mainAxisSize: MainAxisSize.min, children: [
                  Text('Discuter de tout, comme avec un chat', style: TextStyle(color: p.ink, fontWeight: FontWeight.w700, fontSize: 14.5)),
                  const SizedBox(height: 2),
                  Text(
                      pct != null
                          ? 'Téléchargement de Gemma 4 · ${(pct * 100).round()} %'
                          : (b.error.isNotEmpty ? b.error : 'Gemma 4 sur le téléphone · ${Brain.size}, gratuit et hors ligne'),
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(color: p.dim, fontSize: 13)),
                  if (pct != null) ...[
                    const SizedBox(height: 6),
                    LinearProgressIndicator(value: pct, minHeight: 4, borderRadius: BorderRadius.circular(4)),
                  ],
                ]),
              ),
              if (pct == null) ...[const SizedBox(width: 8), Pill('Installer', kind: 1, onTap: b.download)],
            ]),
          );
        },
      );

  Widget _bubble(P p, Line l) => Align(
        alignment: l.mine ? Alignment.centerRight : Alignment.centerLeft,
        child: Container(
          constraints: BoxConstraints(maxWidth: MediaQuery.of(context).size.width * 0.8),
          margin: const EdgeInsets.only(bottom: 10),
          padding: const EdgeInsets.symmetric(horizontal: 15, vertical: 11),
          decoration: BoxDecoration(
            color: l.mine ? p.ink : p.card,
            borderRadius: BorderRadius.only(
              topLeft: const Radius.circular(20),
              topRight: const Radius.circular(20),
              bottomLeft: Radius.circular(l.mine ? 20 : 6),
              bottomRight: Radius.circular(l.mine ? 6 : 20),
            ),
            boxShadow: l.mine ? null : p.lift,
          ),
          child: SelectableText(l.text, style: TextStyle(color: l.mine ? p.onInk : p.ink, fontSize: 15.5, height: 1.4)),
        ),
      );

  Widget _countdown(P p) => Container(
        margin: const EdgeInsets.fromLTRB(16, 0, 16, 10),
        padding: const EdgeInsets.fromLTRB(18, 12, 12, 12),
        decoration: BoxDecoration(color: P.island, borderRadius: BorderRadius.circular(999)),
        child: Row(children: [
          Text('${a.count}', style: const TextStyle(color: Colors.white, fontSize: 26, fontWeight: FontWeight.w800)),
          const SizedBox(width: 12),
          const Expanded(child: Text('La réunion démarre…', style: TextStyle(color: Colors.white, fontSize: 15, fontWeight: FontWeight.w600))),
          Pill('Annuler', kind: 3, onTap: () => send('annule')),
        ]),
      );

  Widget _composer(P p) {
    final busy = a.thinking;
    return Padding(
      padding: const EdgeInsets.fromLTRB(12, 4, 12, 12),
      child: Row(children: [
        Expanded(
          child: TextField(
            controller: field,
            textInputAction: TextInputAction.send,
            onSubmitted: send,
            decoration: InputDecoration(
              hintText: a.listening ? 'Je t’écoute…' : (busy ? 'Je réfléchis…' : 'Écris à NoteAI'),
              suffixIcon: IconButton(icon: Icon(Icons.arrow_upward_rounded, color: p.ink), onPressed: () => send(field.text)),
            ),
          ),
        ),
        const SizedBox(width: 10),
        GestureDetector(
          onTap: a.listening ? a.stopListening : (busy ? null : () => a.listen(context)),
          child: AnimatedContainer(
            duration: const Duration(milliseconds: 120),
            width: 56 + a.level * 10,
            height: 56 + a.level * 10,
            decoration: BoxDecoration(
              gradient: P.auroraGradient,
              shape: BoxShape.circle,
              boxShadow: [
                BoxShadow(color: P.aurora[1].withValues(alpha: a.listening ? 0.55 : 0.3), blurRadius: a.listening ? 26 : 14, offset: const Offset(0, 6)),
              ],
            ),
            child: busy
                ? const Padding(padding: EdgeInsets.all(17), child: CircularProgressIndicator(strokeWidth: 2.4, color: Colors.white))
                : Icon(a.listening ? Icons.stop_rounded : Icons.mic_rounded, color: Colors.white, size: 28),
          ),
        ),
      ]),
    );
  }
}
