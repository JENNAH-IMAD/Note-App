import 'dart:async';
import 'dart:io';

import 'package:file_picker/file_picker.dart';
import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';
import 'package:path/path.dart' as path;

import 'assistant.dart';
import 'sounds.dart';
import 'capture.dart';
import 'dashboard.dart';
import 'editor.dart';
import 'island.dart';
import 'meeting.dart';
import 'recorder.dart';
import 'store.dart';
import 'theme.dart';
import 'transcribe.dart';
import 'widgets.dart';

const _sections = [
  ('home', 'Accueil', 'Accueil', Icons.space_dashboard_outlined, '', ''),
  ('note', 'Notes', 'Mes notes', Icons.sticky_note_2_outlined, 'Aucune note', 'Touche + pour écrire ta première note.'),
  ('task', 'Tâches', 'Mes tâches', Icons.check_circle_outline_rounded, 'Aucune tâche', 'Ajoute ce que tu dois faire, avec une échéance si besoin.'),
  ('meeting', 'Réunions', 'Mes réunions', Icons.graphic_eq_rounded, 'Aucune réunion', 'Touche Enregistrer pour capturer ta prochaine réunion.'),
  ('trash', 'Corbeille', 'Corbeille', Icons.delete_outline_rounded, 'Corbeille vide', 'Les éléments supprimés apparaissent ici.'),
];

class Home extends StatefulWidget {
  const Home({super.key, this.seed, this.tab = 0});

  /// Sample rows by kind, for the visual tests: no database, no network.
  final Map<String, List<Item>>? seed;
  final int tab;
  @override
  State<Home> createState() => _HomeState();
}

class _HomeState extends State<Home> with WidgetsBindingObserver {
  final store = Store.instance;
  final rec = Recorder.instance;
  final search = TextEditingController();
  int tab = 0;
  List<Item> items = [];
  bool loading = false;
  String? problem;

  final speech = Transcriber.instance;
  int _transcribing = 0;

  String get kind => _sections[tab].$1;

  // Tabs reached from elsewhere: the Accueil links, the end of a capture.
  static const _meetings = 3;
  static const _trash = 4;

  /// Rows of the visual tests: everything on the Accueil.
  List<Item> _seeded() {
    final seed = widget.seed!;
    if (kind != 'home') return seed[kind] ?? [];
    return [for (final k in ['task', 'meeting', 'note']) ...?seed[k]];
  }

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    rec.addListener(_recorded);
    speech.addListener(_spoken);
    search.addListener(() => setState(() {}));
    tab = widget.tab;
    _running = rec.running;
    if (widget.seed != null) {
      items = _seeded();
    } else {
      _restore();
    }
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    rec.removeListener(_recorded);
    speech.removeListener(_spoken);
    super.dispose();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    // Away from the screen, the floating island takes over (Android).
    if (state == AppLifecycleState.resumed) {
      rec.background(false);
      refresh();
    } else if (state == AppLifecycleState.hidden || state == AppLifecycleState.paused) {
      rec.background(true);
    }
  }

  Future<void> _restore() async {
    await refresh();
    await speech.load();
  }

  /// A transcription ended (here or on the meeting page): show its text.
  void _spoken() {
    final now = speech.working.length;
    if (now < _transcribing) refresh(quiet: true);
    if (mounted) setState(() => _transcribing = now);
  }

  /// "Transcrire après chaque enregistrement": the newest meeting, on the phone.
  Future<void> _autoTranscribe() async {
    if (widget.seed != null || !speech.auto || !speech.ready) return;
    final meetings = await store.list('meeting');
    if (meetings.isEmpty || meetings.first.transcribed) return;
    if (mounted) toast(context, 'Transcription sur le téléphone…');
    try {
      await speech.transcribe(meetings.first);
    } catch (e) {
      if (mounted) toast(context, _message(e));
    }
  }

  int _lastSaved = 0;
  bool _running = false;
  void _recorded() {
    if (rec.error != null) {
      toast(context, rec.error!);
      rec.error = null;
    }
    if (rec.saved > _lastSaved) {
      _lastSaved = rec.saved;
      if (kind != 'home') setState(() => tab = _meetings);
      toast(context, 'Réunion enregistrée sur le téléphone');
      refresh().then((_) => _autoTranscribe());
    }
    // The island redraws itself with the level; the page only when a capture starts or ends.
    if (_running != rec.running) setState(() => _running = rec.running);
  }

  Future<void> refresh({bool quiet = false}) async {
    if (widget.seed != null) {
      setState(() => items = _seeded());
      return;
    }
    if (!quiet) setState(() => loading = true);
    try {
      final list = kind == 'home'
          ? [for (final k in ['task', 'meeting', 'note']) ...await store.list(k)]
          : await store.list(kind == 'trash' ? null : kind);
      if (!mounted) return;
      setState(() {
        items = list;
        problem = null;
      });
    } catch (e) {
      if (mounted) setState(() => problem = _message(e));
    } finally {
      if (mounted) setState(() => loading = false);
    }
  }

  static String _message(Object e) {
    final s = e.toString().replaceFirst('Exception: ', '');
    // Only the one-time download of the model uses the network.
    if (e is SocketException || e is HttpException || s.contains('HandshakeException')) {
      return 'Pas de connexion pour télécharger le modèle. Réessaie avec Internet.';
    }
    return s;
  }

  Future<void> run(Future<void> Function() action, [String? done]) async {
    try {
      await action();
      if (done != null && mounted) toast(context, done);
    } catch (e) {
      if (mounted) toast(context, _message(e));
    }
    await refresh(quiet: true);
  }

  void go(int i) {
    if (i == tab) return;
    HapticFeedback.selectionClick();
    setState(() {
      tab = i;
      items = [];
      search.clear();
    });
    refresh();
  }

  List<Item> get visible {
    final q = search.text.trim().toLowerCase();
    if (q.isEmpty) return items;
    return items.where((i) => '${i.title}\n${i.body}'.toLowerCase().contains(q)).toList();
  }

  // ───────────────────────── actions

  /// [what] defaults to the shown section; the Accueil names it.
  Future<void> add([String? what]) async {
    switch (what ?? kind) {
      case 'note' || 'task':
        final saved = await openEditor(context, Item(kind: what ?? kind));
        if (saved) refresh();
      case 'meeting':
        await import();
      case 'trash':
        if (items.isEmpty) return;
        if (await confirm(context, 'Vider la corbeille ?',
            '${items.length} élément(s) et leurs enregistrements seront supprimés définitivement.',
            action: 'Vider', danger: true)) {
          await run(() async {
            for (final i in items) {
              await store.purge(i);
            }
          }, 'Corbeille vidée');
        }
    }
  }

  Future<void> import() async {
    // Audio and video the phone can play and transcribe.
    final picked = await FilePicker.pickFiles(
      type: FileType.custom,
      allowedExtensions: ['m4a', 'mp4', 'wav', 'ogg', 'webm'],
    );
    final source = picked.isEmpty ? null : picked.single.path;
    if (source == null) return;
    await run(() async {
      final ext = path.extension(source).toLowerCase();
      final name = '${DateTime.now().millisecondsSinceEpoch}$ext';
      await File(source).copy(path.join(store.recordings.path, name));
      final item = Item(
        kind: 'meeting',
        title: path.basenameWithoutExtension(source),
        file: name,
        playable: true,
        duration: await Recorder.durationOf(File(path.join(store.recordings.path, name))),
      );
      await store.save(item);
    }, 'Fichier importé');
  }

  /// The capture sheet: micro or screen, options, then the 3-2-1.
  Future<void> record([String? source]) => openCapture(context, source: source);

  Future<void> toggle(Item i) async {
    i.done = !i.done;
    await run(() async {
      await store.save(i);
      UiSounds.fire(i.done ? '13-tache-terminee' : '03-interrupteur-inactif');
    });
  }

  Future<void> remove(Item i) async {
    i.trash = true;
    await run(() async {
      await store.save(i);
      UiSounds.fire('11-note-supprimer');
    }, 'Déplacé dans la corbeille');
  }

  Future<void> transcribe(Item i) async {
    toast(context, 'Transcription sur le téléphone…');
    await run(() => speech.transcribe(i), 'Transcription terminée');
  }

  Future<void> open(Item i) async {
    if (kind == 'trash') return more(i);
    final page = i.kind == 'meeting'
        ? openMeeting(context, i)
        : openEditor(context, i);
    final changed = await page;
    if (mounted && changed) refresh();
  }

  Future<void> more(Item i) async {
    final list = <(IconData, String, bool, VoidCallback)>[];
    if (kind == 'trash') {
      list.add((Icons.restore_rounded, 'Restaurer', false, () {
        i.trash = false;
        run(() async {
          await store.save(i);
          UiSounds.fire('12-note-restaurer');
        }, 'Restauré');
      }));
      list.add((Icons.delete_forever_outlined, 'Supprimer définitivement', true, () async {
        if (await confirm(context, 'Supprimer définitivement ?', 'Cette action est irréversible.',
            action: 'Supprimer', danger: true)) {
          await run(() async {
            await store.purge(i);
            UiSounds.fire('11-note-supprimer');
          }, 'Supprimé définitivement');
        }
      }));
    } else {
      list.add((Icons.edit_outlined, i.kind == 'meeting' ? 'Ouvrir' : 'Modifier', false, () => open(i)));
      if (i.kind == 'meeting') {
        if (!i.transcribed && !speech.working.containsKey(i.id)) {
          list.add((Icons.subtitles_outlined, 'Transcrire sur le téléphone', false, () => transcribe(i)));
        }
        list.add((Icons.ios_share_rounded, 'Partager le fichier', false, () => shareMedia(context, i)));
      }
      list.add((Icons.delete_outline_rounded, 'Supprimer', true, () => remove(i)));
    }
    if (list.isEmpty) return;
    await actions(context, i.title.isEmpty ? 'Sans titre' : i.title, list);
  }

  Future<void> _assistant() async {
    await openAssistant(context);
    refresh();
  }

  // ───────────────────────── screen

  @override
  Widget build(BuildContext context) {
    final p = P.of(context);
    final s = _sections[tab];
    final shown = visible;
    final tabs = [for (var i = 0; i < _trash; i++) i];
    return Scaffold(
      body: SafeArea(
        bottom: false,
        child: Column(
          children: [
            _header(p),
            // The island drops in from the top when a capture starts.
            AnimatedSwitcher(
              duration: const Duration(milliseconds: 380),
              switchInCurve: Curves.easeOutBack,
              transitionBuilder: (child, a) => SizeTransition(
                sizeFactor: a,
                alignment: Alignment.topCenter,
                child: FadeTransition(opacity: a, child: child),
              ),
              child: rec.running ? const Island() : const SizedBox(width: double.infinity),
            ),
            if (problem != null)
              Padding(
                padding: const EdgeInsets.fromLTRB(16, 10, 16, 0),
                child: Panel(
                  onTap: refresh,
                  child: Row(children: [
                    const Icon(Icons.error_outline_rounded, color: P.red),
                    const SizedBox(width: 12),
                    Expanded(child: Text(problem!, style: TextStyle(color: p.ink, fontSize: 14))),
                  ]),
                ),
              ),
            // Each tab slides in softly, like the pages of the PC.
            Expanded(
              child: AnimatedSwitcher(
                duration: const Duration(milliseconds: 280),
                switchInCurve: Curves.easeOutCubic,
                switchOutCurve: Curves.easeInCubic,
                layoutBuilder: (current, previous) =>
                    Stack(fit: StackFit.expand, children: [...previous, ?current]),
                transitionBuilder: (child, a) => FadeTransition(
                  opacity: a,
                  child: SlideTransition(
                    position: Tween(begin: const Offset(0, 0.025), end: Offset.zero).animate(a),
                    child: child,
                  ),
                ),
                child: KeyedSubtree(
                  key: ValueKey(tab),
                  child: kind == 'home' ? _home(p) : _section(p, s, shown),
                ),
              ),
            ),
          ],
        ),
      ),
      bottomNavigationBar: _bottom(p, tabs),
    );
  }

  Widget _home(P p) => RefreshIndicator(
        color: p.ink,
        onRefresh: refresh,
        child: Dashboard(
          tasks: items.where((i) => i.kind == 'task').toList(),
          meetings: items.where((i) => i.kind == 'meeting').toList(),
          notes: items.where((i) => i.kind == 'note').toList(),
          speechReady: speech.ready,
          capture: record,
          add: add,
          open: open,
          toggle: toggle,
          go: go,
          speech: () => showSpeechSettings(context),
          assistant: _assistant,
        ),
      );

  Widget _section(P p, (String, String, String, IconData, String, String) s, List<Item> shown) => Column(
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(20, 14, 16, 10),
            child: Row(
              children: [
                Expanded(
                  child: Text(s.$3,
                      style: TextStyle(color: p.ink, fontSize: 32, fontWeight: FontWeight.w800, letterSpacing: -0.6)),
                ),
                if (loading)
                  Padding(
                    padding: const EdgeInsets.only(right: 12),
                    child: SizedBox.square(
                        dimension: 18, child: CircularProgressIndicator(strokeWidth: 2, color: p.dim)),
                  ),
                if (kind == 'trash')
                  Pill('Vider', kind: 3, onTap: items.isEmpty ? null : add)
                else
                  Round(kind == 'meeting' ? Icons.file_upload_outlined : Icons.add_rounded,
                      size: 44,
                      background: p.ink,
                      color: p.onInk,
                      tooltip: kind == 'meeting' ? 'Importer un fichier' : 'Ajouter',
                      onTap: add),
              ],
            ),
          ),
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 16),
            child: TextField(
              controller: search,
              textInputAction: TextInputAction.search,
              decoration: InputDecoration(
                hintText: 'Rechercher',
                prefixIcon: Icon(Icons.search_rounded, color: p.dim),
                suffixIcon: search.text.isEmpty
                    ? null
                    : IconButton(icon: Icon(Icons.close_rounded, color: p.dim), onPressed: search.clear),
              ),
            ),
          ),
          Expanded(
            child: RefreshIndicator(
              color: p.ink,
              onRefresh: refresh,
              child: shown.isEmpty && !loading
                  ? ListView(children: [Appear(child: _empty(p, s))])
                  : ListView.builder(
                      padding: const EdgeInsets.fromLTRB(16, 12, 16, 140),
                      itemCount: shown.length,
                      // The rows rise one after the other when the list opens.
                      itemBuilder: (_, n) =>
                          Appear(key: ValueKey(shown[n].id), index: n, child: _row(p, shown[n])),
                    ),
            ),
          ),
        ],
      );

  Widget _header(P p) => Padding(
        padding: const EdgeInsets.fromLTRB(20, 8, 16, 0),
        child: Row(
          children: [
            // The mark of the Studio, as on Windows and the launcher.
            const Mark(size: 30),
            const SizedBox(width: 10),
            Text('NoteAI', style: TextStyle(color: p.ink, fontSize: 18, fontWeight: FontWeight.w700)),
            const Spacer(),
            // The trash is rarely opened: a small button, not a tab.
            Round(Icons.delete_outline_rounded,
                size: 38,
                background: kind == 'trash' ? p.ink : p.soft,
                color: kind == 'trash' ? p.onInk : p.ink,
                tooltip: 'Corbeille',
                onTap: () => go(_trash)),
            const SizedBox(width: 8),
            // Everything stays here: the transcription settings of the phone.
            Material(
              color: _transcribing > 0 ? p.irisTint : p.soft,
              shape: const StadiumBorder(),
              clipBehavior: Clip.antiAlias,
              child: InkWell(
                onTap: () => showSpeechSettings(context),
                child: Padding(
                  padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
                  child: Row(mainAxisSize: MainAxisSize.min, children: [
                    Icon(Icons.subtitles_outlined, size: 17, color: _transcribing > 0 ? p.iris : p.ink),
                    const SizedBox(width: 6),
                    Text(_transcribing > 0 ? 'Transcription…' : 'Transcription',
                        style: TextStyle(
                            color: _transcribing > 0 ? p.iris : p.ink, fontSize: 13, fontWeight: FontWeight.w600)),
                  ]),
                ),
              ),
            ),
          ],
        ),
      );

  Widget _empty(P p, (String, String, String, IconData, String, String) s) => Padding(
        padding: const EdgeInsets.fromLTRB(32, 80, 32, 0),
        child: Column(children: [
          Container(
            width: 72,
            height: 72,
            decoration: BoxDecoration(color: p.soft, shape: BoxShape.circle),
            child: Icon(s.$4, size: 34, color: p.dim),
          ),
          const SizedBox(height: 18),
          Text(search.text.isEmpty ? s.$5 : 'Aucun résultat',
              style: TextStyle(color: p.ink, fontSize: 19, fontWeight: FontWeight.w700)),
          const SizedBox(height: 6),
          Text(search.text.isEmpty ? s.$6 : 'Essaie un autre mot.',
              textAlign: TextAlign.center, style: TextStyle(color: p.dim, fontSize: 15, height: 1.35)),
        ]),
      );

  Widget _row(P p, Item i) {
    final title = i.title.isEmpty ? 'Sans titre' : i.title;
    switch (i.kind) {
      case 'task':
        final late = !i.done && i.due.isNotEmpty && i.due.compareTo(_today()) < 0;
        return Panel(
          onTap: () => open(i),
          onLongPress: () => more(i),
          padding: const EdgeInsets.fromLTRB(8, 10, 16, 10),
          child: Row(children: [
            IconButton(
              onPressed: kind == 'trash' ? null : () => toggle(i),
              icon: AnimatedSwitcher(
                duration: const Duration(milliseconds: 200),
                transitionBuilder: (c, a) => ScaleTransition(scale: a, child: c),
                child: Icon(i.done ? Icons.check_circle_rounded : Icons.radio_button_unchecked_rounded,
                    key: ValueKey(i.done), size: 26, color: i.done ? P.green : p.dim),
              ),
            ),
            Expanded(
              child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                Text(title,
                    style: TextStyle(
                        color: i.done ? p.dim : p.ink,
                        fontSize: 16,
                        fontWeight: FontWeight.w600,
                        decoration: i.done ? TextDecoration.lineThrough : null)),
              ]),
            ),
            if (i.due.isNotEmpty) Tag(_day(i.due), tone: late ? 3 : (i.done ? 1 : 0)),
          ]),
        );
      case 'meeting':
        return Panel(
          onTap: () => open(i),
          onLongPress: () => more(i),
          child: Row(children: [
            Container(
              width: 48,
              height: 48,
              decoration: BoxDecoration(color: i.video ? p.irisTint : p.soft, borderRadius: BorderRadius.circular(15)),
              child: Icon(i.video ? Icons.smart_display_rounded : Icons.graphic_eq_rounded, color: i.video ? p.iris : p.ink),
            ),
            const SizedBox(width: 14),
            Expanded(
              child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                Text(title,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(color: p.ink, fontSize: 16, fontWeight: FontWeight.w600)),
                const SizedBox(height: 3),
                Text(
                  '${clock(i.duration)}  ·  ${when(i.created)}',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(color: p.dim, fontSize: 13),
                ),
                const SizedBox(height: 8),
                speech.working.containsKey(i.id)
                    ? const Tag('Transcription…', tone: 4)
                    : Tag(i.transcribed ? 'Transcrite' : 'Sur le téléphone', tone: i.transcribed ? 1 : 0),
              ]),
            ),
            if (i.playable && kind != 'trash') ...[
              const SizedBox(width: 8),
              Round(Icons.play_arrow_rounded, background: p.ink, color: p.onInk, onTap: () => open(i)),
            ],
          ]),
        );
      default:
        return Panel(
          onTap: () => open(i),
          onLongPress: () => more(i),
          child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
            Row(children: [
              Expanded(
                child: Text(title,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(color: p.ink, fontSize: 16, fontWeight: FontWeight.w600)),
              ),
              if (kind == 'trash') Tag(_kindName(i.kind)),
            ]),
            if (i.body.trim().isNotEmpty) ...[
              const SizedBox(height: 4),
              Text(i.body.trim(),
                  maxLines: 2, overflow: TextOverflow.ellipsis, style: TextStyle(color: p.dim, fontSize: 14, height: 1.3)),
            ],
            const SizedBox(height: 8),
            Text(when(i.updated), style: TextStyle(color: p.dim, fontSize: 12)),
          ]),
        );
    }
  }

  static String _kindName(String k) => switch (k) { 'task' => 'Tâche', 'meeting' => 'Réunion', _ => 'Note' };

  static String _today() {
    final n = DateTime.now();
    return '${n.year}-${n.month.toString().padLeft(2, '0')}-${n.day.toString().padLeft(2, '0')}';
  }

  /// 2026-12-17 → 17/12
  static String _day(String iso) {
    final d = DateTime.tryParse(iso);
    if (d == null) return iso;
    return '${d.day.toString().padLeft(2, '0')}/${d.month.toString().padLeft(2, '0')}';
  }

  Widget _tab(IconData icon, String name, bool on, VoidCallback onTap) => Expanded(
        child: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onTap: onTap,
          child: AnimatedContainer(
            duration: const Duration(milliseconds: 220),
            curve: Curves.easeOut,
            padding: const EdgeInsets.symmetric(vertical: 9),
            decoration: BoxDecoration(
              color: on ? Colors.white : Colors.transparent,
              borderRadius: BorderRadius.circular(999),
            ),
            child: Column(mainAxisSize: MainAxisSize.min, children: [
              Icon(icon, size: 21, color: on ? Colors.black : const Color(0xff8d8e99)),
              const SizedBox(height: 2),
              Text(name,
                  style: TextStyle(
                      color: on ? Colors.black : const Color(0xff8d8e99),
                      fontSize: 11.5,
                      fontWeight: on ? FontWeight.w700 : FontWeight.w500)),
            ]),
          ),
        ),
      );

  Widget _bottom(P p, List<int> tabs) => Container(
        color: p.bg,
        child: SafeArea(
          top: false,
          child: Padding(
            padding: const EdgeInsets.fromLTRB(16, 8, 16, 10),
            child: Column(mainAxisSize: MainAxisSize.min, children: [
              // The Accueil has its own capture cards.
              if (!rec.running && kind != 'home' && kind != 'trash')
                // The voice of the Studio: the aurora, as on the PC and the website.
                Container(
                  width: double.infinity,
                  decoration: BoxDecoration(
                    gradient: P.auroraGradient,
                    borderRadius: BorderRadius.circular(999),
                    boxShadow: [BoxShadow(color: P.aurora[1].withValues(alpha: 0.35), blurRadius: 22, offset: const Offset(0, 8))],
                  ),
                  child: Material(
                    color: Colors.transparent,
                    shape: const StadiumBorder(),
                    clipBehavior: Clip.antiAlias,
                    child: InkWell(
                      onTap: record,
                      child: const Padding(
                        padding: EdgeInsets.symmetric(vertical: 16),
                        child: Row(mainAxisAlignment: MainAxisAlignment.center, children: [
                          Dot(size: 11, color: Colors.white),
                          SizedBox(width: 10),
                          Text('Enregistrer',
                              style: TextStyle(color: Colors.white, fontSize: 17, fontWeight: FontWeight.w700)),
                        ]),
                      ),
                    ),
                  ),
                ),
              if (!rec.running && kind != 'home' && kind != 'trash') const SizedBox(height: 10),
              // Floating black capsule, like the island; the open tab is white.
              Container(
                padding: const EdgeInsets.all(5),
                decoration: BoxDecoration(
                  color: P.island,
                  borderRadius: BorderRadius.circular(999),
                  border: p.dark ? Border.all(color: p.line) : null,
                  boxShadow: const [BoxShadow(color: Color(0x2e000000), blurRadius: 24, offset: Offset(0, 8))],
                ),
                child: Row(children: [
                  for (final i in tabs) _tab(_sections[i].$4, _sections[i].$2, tab == i, () => go(i)),
                  _tab(Icons.auto_awesome_rounded, 'Assistant', false, _assistant),
                ]),
              ),
            ]),
          ),
        ),
      );
}
