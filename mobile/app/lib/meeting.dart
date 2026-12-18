import 'dart:async';
import 'dart:io';

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';
import 'package:just_audio/just_audio.dart';
import 'package:path/path.dart' as path;
import 'package:path_provider/path_provider.dart';
import 'package:share_plus/share_plus.dart';
import 'package:video_player/video_player.dart';

import 'store.dart';
import 'theme.dart';
import 'transcribe.dart';
import 'widgets.dart';

/// Opens a meeting: player, transcript made on the phone, key points,
/// sharing. True when changed.
Future<bool> openMeeting(BuildContext context, Item item) async {
  final changed = await Navigator.of(context).push<bool>(
    MaterialPageRoute(builder: (_) => MeetingPage(item: item)),
  );
  return changed ?? false;
}

Future<void> shareMedia(BuildContext context, Item item) async {
  final file = Store.instance.media(item);
  if (!await file.exists()) {
    if (context.mounted) toast(context, 'Fichier introuvable sur le téléphone.');
    return;
  }
  // Shared under the meeting title rather than the timestamp of the file.
  final named = File(path.join((await getTemporaryDirectory()).path,
      '${item.title.replaceAll(RegExp(r'[\\/:*?"<>|]'), '_')}${path.extension(file.path)}'));
  await file.copy(named.path);
  await SharePlus.instance.share(ShareParams(files: [XFile(named.path)], title: item.title));
}

class MeetingPage extends StatefulWidget {
  const MeetingPage({super.key, required this.item});
  final Item item;
  @override
  State<MeetingPage> createState() => _MeetingPageState();
}

class _MeetingPageState extends State<MeetingPage> {
  final player = AudioPlayer();
  Duration position = Duration.zero, total = Duration.zero;
  bool ready = false, loading = false, changed = false;
  String? problem;
  final subs = <StreamSubscription<Object?>>[];

  Item get item => widget.item;

  @override
  void initState() {
    super.initState();
    subs
      ..add(player.positionStream.listen((d) => setState(() => position = d)))
      ..add(player.durationStream.listen((d) => setState(() => total = d ?? Duration.zero)))
      ..add(player.playerStateStream.listen((s) {
        if (s.processingState == ProcessingState.completed) {
          player.pause();
          player.seek(Duration.zero);
        }
        setState(() {});
      }));
    // A screen capture plays in its own video card.
    if (!item.video && item.playable) _load();
  }

  @override
  void dispose() {
    for (final s in subs) {
      s.cancel();
    }
    player.dispose();
    super.dispose();
  }

  Future<void> _load() async {
    setState(() => loading = true);
    try {
      await player.setFilePath(Store.instance.media(item).path);
      ready = true;
      await player.play();
    } catch (e) {
      problem = 'Lecture impossible : le fichier est absent ou dans un format non pris en charge.';
    } finally {
      if (mounted) setState(() => loading = false);
    }
  }

  Future<void> rename() async {
    final field = TextEditingController(text: item.title);
    final p = P.of(context);
    final name = await showDialog<String>(
      context: context,
      builder: (c) => AlertDialog(
        title: Text('Renommer', style: TextStyle(color: p.ink, fontWeight: FontWeight.w700)),
        content: TextField(controller: field, autofocus: true, textCapitalization: TextCapitalization.sentences),
        actionsPadding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
        actions: [
          Pill('Annuler', onTap: () => Navigator.pop(c)),
          Pill('Renommer', kind: 1, onTap: () => Navigator.pop(c, field.text.trim())),
        ],
      ),
    );
    if (name == null || name.isEmpty) return;
    item.title = name;
    await Store.instance.save(item);
    setState(() => changed = true);
  }

  Future<void> remove() async {
    item.trash = true;
    await player.stop();
    await Store.instance.save(item);
    if (mounted) Navigator.pop(context, true);
  }

  Future<void> transcribe() async {
    try {
      await Transcriber.instance.transcribe(item);
      changed = true;
      if (mounted) toast(context, 'Transcription terminée');
    } catch (e) {
      if (mounted) toast(context, e.toString().replaceFirst('Exception: ', ''));
    }
  }

  Future<void> addTask(String sentence) async {
    final title = sentence.length > 120 ? '${sentence.substring(0, 120)}…' : sentence;
    await Store.instance.save(Item(kind: 'task', title: title));
    changed = true;
    if (mounted) toast(context, 'Ajouté à Mes tâches');
  }

  Future<void> toNote(List<String> points) async {
    final summary = points.isEmpty ? '' : 'Points clés\n${points.map((x) => '• $x').join('\n')}\n\n';
    await Store.instance.save(Item(title: 'Compte rendu · ${item.title}', body: '${summary}Transcription\n${item.body.trim()}'));
    changed = true;
    if (mounted) toast(context, 'Note créée dans Mes notes');
  }

  Widget _heading(P p, String text) => Padding(
        padding: const EdgeInsets.only(bottom: 10),
        child: Text(text, style: TextStyle(color: p.ink, fontSize: 19, fontWeight: FontWeight.w800)),
      );

  /// Transcription made on the phone: progress, then key points and text.
  Widget _transcript(BuildContext context, P p) {
    final t = Transcriber.instance;
    final progress = t.working[item.id];
    if (progress != null) {
      final download = t.downloading[t.engine];
      final value = progress < 0 ? download : progress;
      return Container(
        padding: const EdgeInsets.all(18),
        decoration: BoxDecoration(color: P.island, borderRadius: BorderRadius.circular(24)),
        child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
          Row(children: [
            const Bars([0.45, 0.85, 0.6, 1, 0.5]),
            const SizedBox(width: 12),
            Expanded(
              child: Text(
                  progress < 0
                      ? 'Téléchargement du modèle · ${((download ?? 0) * 100).round()} %'
                      : 'Transcription sur le téléphone · ${(progress * 100).round()} %',
                  style: const TextStyle(color: Colors.white, fontSize: 15.5, fontWeight: FontWeight.w700)),
            ),
          ]),
          const SizedBox(height: 14),
          ClipRRect(
            borderRadius: BorderRadius.circular(99),
            child: LinearProgressIndicator(
                value: value, minHeight: 6, color: P.aurora[1], backgroundColor: const Color(0xff2c2c37)),
          ),
          const SizedBox(height: 10),
          Text(
              progress < 0
                  ? 'Une seule fois : ensuite tout se fait sans réseau.'
                  : 'Tu peux quitter cette page, la transcription continue tant que l’app reste ouverte.',
              style: const TextStyle(color: Color(0xffa1a1a6), fontSize: 13, height: 1.35)),
        ]),
      );
    }
    if (!item.transcribed) {
      return Container(
        padding: const EdgeInsets.all(18),
        decoration: BoxDecoration(color: p.card, borderRadius: BorderRadius.circular(24), boxShadow: p.lift),
        child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
          Row(children: [
            Container(
              width: 42,
              height: 42,
              decoration: const BoxDecoration(gradient: P.auroraGradient, shape: BoxShape.circle),
              child: const Icon(Icons.subtitles_outlined, color: Colors.white, size: 21),
            ),
            const SizedBox(width: 12),
            Expanded(
              child: Text('Transcrire sur ce téléphone',
                  style: TextStyle(color: p.ink, fontSize: 17, fontWeight: FontWeight.w800)),
            ),
          ]),
          const SizedBox(height: 10),
          Text(
              'Texte horodaté, points clés et tâches, sans PC ni Internet. '
              'Langue : ${languageName(t.language)} · modèle ${t.engine.label}'
              '${t.ready ? '' : ' (${t.engine.megabytes} à télécharger une fois)'}.',
              style: TextStyle(color: p.dim, fontSize: 14, height: 1.4)),
          const SizedBox(height: 14),
          Wrap(spacing: 10, runSpacing: 10, children: [
            Pill('Transcrire', kind: 4, icon: Icons.graphic_eq_rounded, onTap: transcribe),
            Pill('Langue et modèle', icon: Icons.tune_rounded, onTap: () => showSpeechSettings(context)),
          ]),
        ]),
      );
    }
    final points = keyPoints(item.body);
    return Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
      if (points.isNotEmpty) ...[
        _heading(p, 'Points clés'),
        for (final x in points)
          Panel(
            padding: const EdgeInsets.fromLTRB(14, 10, 6, 10),
            child: Row(children: [
              Container(
                  width: 7, height: 7, decoration: BoxDecoration(color: p.iris, shape: BoxShape.circle)),
              const SizedBox(width: 12),
              Expanded(child: Text(x, style: TextStyle(color: p.ink, fontSize: 15, height: 1.4))),
              if (soundsLikeTask(x))
                IconButton(
                  tooltip: 'Ajouter aux tâches',
                  icon: Icon(Icons.add_task_rounded, color: p.iris),
                  onPressed: () => addTask(x),
                ),
            ]),
          ),
        const SizedBox(height: 14),
      ],
      _heading(p, 'Transcription'),
      Container(
        padding: const EdgeInsets.all(16),
        decoration: BoxDecoration(color: p.card, borderRadius: BorderRadius.circular(20), boxShadow: p.lift),
        child: SelectableText(item.body.trim(), style: TextStyle(color: p.ink, fontSize: 15.5, height: 1.5)),
      ),
      const SizedBox(height: 14),
      Wrap(spacing: 10, runSpacing: 10, children: [
        Pill('Copier', icon: Icons.copy_rounded, onTap: () async {
          await Clipboard.setData(ClipboardData(text: item.body.trim()));
          if (context.mounted) toast(context, 'Transcription copiée');
        }),
        Pill('Partager le texte', icon: Icons.ios_share_rounded, onTap: () {
          SharePlus.instance.share(ShareParams(text: item.body.trim(), subject: item.title));
        }),
        Pill('Créer une note', icon: Icons.sticky_note_2_outlined, onTap: () => toNote(points)),
        Pill('Retranscrire', icon: Icons.refresh_rounded, onTap: () async {
          if (await confirm(context, 'Retranscrire ?',
              'La transcription actuelle sera remplacée (langue : ${languageName(t.language)}).',
              action: 'Retranscrire')) {
            await transcribe();
          }
        }),
      ]),
    ]);
  }

  @override
  Widget build(BuildContext context) {
    final p = P.of(context);
    final playing = player.playing;
    final max = total.inMilliseconds > 0 ? total.inMilliseconds.toDouble() : (item.duration > 0 ? item.duration.toDouble() : 1.0);
    return PopScope(
      canPop: false,
      onPopInvokedWithResult: (didPop, _) {
        if (!didPop) Navigator.pop(context, changed);
      },
      child: Scaffold(
        appBar: AppBar(
          backgroundColor: p.bg,
          surfaceTintColor: Colors.transparent,
          leading: IconButton(
              icon: Icon(Icons.arrow_back_ios_new_rounded, color: p.ink, size: 20),
              onPressed: () => Navigator.pop(context, changed)),
          actions: [
            IconButton(icon: Icon(Icons.edit_outlined, color: p.ink), tooltip: 'Renommer', onPressed: rename),
          ],
        ),
        body: SafeArea(
          child: ListView(
            padding: const EdgeInsets.fromLTRB(20, 0, 20, 40),
            children: [
              Text(item.title, style: TextStyle(color: p.ink, fontSize: 28, fontWeight: FontWeight.w800, letterSpacing: -0.4)),
              const SizedBox(height: 6),
              Wrap(spacing: 8, runSpacing: 6, crossAxisAlignment: WrapCrossAlignment.center, children: [
                Text(when(item.created), style: TextStyle(color: p.dim, fontSize: 14)),
                Tag(item.transcribed ? 'Transcrite' : 'Sur le téléphone', tone: item.transcribed ? 1 : 0),
              ]),
              const SizedBox(height: 20),
              // The player is a black card, like the capture island.
              Container(
                padding: const EdgeInsets.fromLTRB(18, 18, 18, 14),
                decoration: BoxDecoration(
                  color: P.island,
                  borderRadius: BorderRadius.circular(26),
                  border: p.dark ? Border.all(color: const Color(0xff2c2c2e)) : null,
                ),
                child: item.video
                    ? VideoCard(file: Store.instance.media(item))
                    : !item.playable
                    ? const Text('Aucun enregistrement pour cette réunion.',
                        style: TextStyle(color: Color(0xffa1a1a6), fontSize: 15))
                    : Column(children: [
                        Row(children: [
                          Material(
                            color: Colors.white,
                            shape: const CircleBorder(),
                            child: InkWell(
                              customBorder: const CircleBorder(),
                              onTap: loading
                                  ? null
                                  : () {
                                      if (!ready) {
                                        _load();
                                      } else if (playing) {
                                        player.pause();
                                      } else {
                                        player.play();
                                      }
                                    },
                              child: SizedBox.square(
                                dimension: 56,
                                child: loading
                                    ? const Padding(
                                        padding: EdgeInsets.all(17),
                                        child: CircularProgressIndicator(strokeWidth: 2.4, color: Colors.black))
                                    : Icon(playing ? Icons.pause_rounded : Icons.play_arrow_rounded,
                                        size: 32, color: Colors.black),
                              ),
                            ),
                          ),
                          const SizedBox(width: 16),
                          Expanded(
                            child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                              Text(clock(position.inMilliseconds),
                                  style: const TextStyle(
                                      color: Colors.white,
                                      fontSize: 30,
                                      fontWeight: FontWeight.w700,
                                      fontFeatures: [FontFeature.tabularFigures()])),
                              Text(
                                  ready || item.duration > 0 ? 'sur ${clock(max.toInt())}' : '',
                                  style: const TextStyle(color: Color(0xffa1a1a6), fontSize: 13)),
                            ]),
                          ),
                          IconButton(
                            onPressed: ready ? () => player.seek(position - const Duration(seconds: 10)) : null,
                            icon: const Icon(Icons.replay_10_rounded, color: Colors.white),
                          ),
                          IconButton(
                            onPressed: ready ? () => player.seek(position + const Duration(seconds: 10)) : null,
                            icon: const Icon(Icons.forward_10_rounded, color: Colors.white),
                          ),
                        ]),
                        const SizedBox(height: 12),
                        SliderTheme(
                          data: SliderTheme.of(context).copyWith(
                            activeTrackColor: Colors.white,
                            inactiveTrackColor: const Color(0xff3a3a3c),
                            thumbColor: Colors.white,
                          ),
                          child: Slider(
                            value: position.inMilliseconds.clamp(0, max.toInt()).toDouble(),
                            max: max,
                            onChanged: ready ? (v) => player.seek(Duration(milliseconds: v.toInt())) : null,
                          ),
                        ),
                      ]),
              ),
              if (problem != null)
                Padding(padding: const EdgeInsets.only(top: 12), child: Text(problem!, style: const TextStyle(color: P.red))),
              const SizedBox(height: 18),
              Wrap(spacing: 10, runSpacing: 10, children: [
                Pill('Partager', icon: Icons.ios_share_rounded, onTap: () => shareMedia(context, item)),
                Pill('Supprimer', kind: 3, icon: Icons.delete_outline_rounded, onTap: () async {
                  if (await confirm(context, 'Mettre à la corbeille ?', 'Tu pourras la restaurer depuis la Corbeille.',
                      action: 'Supprimer', danger: true)) {
                    await remove();
                  }
                }),
              ]),
              if (item.markers.isNotEmpty) ...[
                const SizedBox(height: 26),
                _heading(p, 'Repères'),
                for (final (at, label) in item.markers)
                  Panel(
                    // Plays the meeting from the marker (audio).
                    onTap: item.video
                        ? null
                        : () async {
                            if (!ready) await _load();
                            await player.seek(Duration(milliseconds: at));
                            await player.play();
                          },
                    padding: const EdgeInsets.fromLTRB(14, 12, 14, 12),
                    child: Row(children: [
                      Icon(Icons.flag_rounded, color: p.iris, size: 20),
                      const SizedBox(width: 12),
                      Text(clock(at), style: TextStyle(color: p.dim, fontSize: 14, fontFeatures: const [FontFeature.tabularFigures()])),
                      const SizedBox(width: 12),
                      Expanded(child: Text(label, style: TextStyle(color: p.ink, fontSize: 15.5, fontWeight: FontWeight.w600))),
                    ]),
                  ),
              ],
              const SizedBox(height: 26),
              ListenableBuilder(listenable: Transcriber.instance, builder: (context, _) => _transcript(context, p)),
            ],
          ),
        ),
      ),
    );
  }
}

/// Player of a screen capture: the video, then the same controls as the audio card.
class VideoCard extends StatefulWidget {
  const VideoCard({super.key, required this.file});
  final File file;
  @override
  State<VideoCard> createState() => _VideoCardState();
}

class _VideoCardState extends State<VideoCard> {
  late final VideoPlayerController video = VideoPlayerController.file(widget.file);
  String? problem;

  @override
  void initState() {
    super.initState();
    video.addListener(_changed);
    video.initialize().then((_) {
      if (mounted) setState(() {});
    }).catchError((Object _) {
      if (mounted) setState(() => problem = 'Lecture impossible : le fichier est absent ou abîmé.');
    });
  }

  void _changed() {
    if (mounted) setState(() {});
  }

  @override
  void dispose() {
    video.removeListener(_changed);
    video.dispose();
    super.dispose();
  }

  void seek(int seconds) => video.seekTo(video.value.position + Duration(seconds: seconds));

  @override
  Widget build(BuildContext context) {
    final v = video.value;
    if (problem != null) {
      return Text(problem!, style: const TextStyle(color: Color(0xffa1a1a6), fontSize: 15));
    }
    final total = v.duration.inMilliseconds.toDouble();
    return Column(children: [
      ClipRRect(
        borderRadius: BorderRadius.circular(16),
        child: ConstrainedBox(
          // A phone screen is tall: the video never takes the whole page.
          constraints: BoxConstraints(maxHeight: MediaQuery.of(context).size.height * 0.5),
          child: AspectRatio(
            aspectRatio: v.isInitialized && v.aspectRatio > 0 ? v.aspectRatio : 9 / 16,
            child: v.isInitialized
                ? GestureDetector(
                    onTap: () => v.isPlaying ? video.pause() : video.play(),
                    child: VideoPlayer(video),
                  )
                : const ColoredBox(
                    color: Color(0xff1c1c1e),
                    child: Center(child: CircularProgressIndicator(strokeWidth: 2.4, color: Colors.white)),
                  ),
          ),
        ),
      ),
      const SizedBox(height: 14),
      Row(children: [
        Material(
          color: Colors.white,
          shape: const CircleBorder(),
          child: InkWell(
            customBorder: const CircleBorder(),
            onTap: v.isInitialized ? () => v.isPlaying ? video.pause() : video.play() : null,
            child: SizedBox.square(
              dimension: 52,
              child: Icon(v.isPlaying ? Icons.pause_rounded : Icons.play_arrow_rounded, size: 30, color: Colors.black),
            ),
          ),
        ),
        const SizedBox(width: 14),
        Expanded(
          child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
            Text(clock(v.position.inMilliseconds),
                style: const TextStyle(
                    color: Colors.white,
                    fontSize: 26,
                    fontWeight: FontWeight.w700,
                    fontFeatures: [FontFeature.tabularFigures()])),
            Text('sur ${clock(v.duration.inMilliseconds)}',
                style: const TextStyle(color: Color(0xffa1a1a6), fontSize: 13)),
          ]),
        ),
        IconButton(
          onPressed: v.isInitialized ? () => seek(-10) : null,
          icon: const Icon(Icons.replay_10_rounded, color: Colors.white),
        ),
        IconButton(
          onPressed: v.isInitialized ? () => seek(10) : null,
          icon: const Icon(Icons.forward_10_rounded, color: Colors.white),
        ),
      ]),
      const SizedBox(height: 8),
      SliderTheme(
        data: SliderTheme.of(context).copyWith(
          activeTrackColor: Colors.white,
          inactiveTrackColor: const Color(0xff3a3a3c),
          thumbColor: Colors.white,
        ),
        child: Slider(
          value: v.position.inMilliseconds.clamp(0, total > 0 ? total.toInt() : 0).toDouble(),
          max: total > 0 ? total : 1,
          onChanged: v.isInitialized ? (x) => video.seekTo(Duration(milliseconds: x.toInt())) : null,
        ),
      ),
    ]);
  }
}
