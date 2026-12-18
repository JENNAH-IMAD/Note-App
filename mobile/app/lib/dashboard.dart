import 'package:material_ui/material_ui.dart';

import 'capture.dart';
import 'store.dart';
import 'theme.dart';
import 'widgets.dart';

const _days = ['lundi', 'mardi', 'mercredi', 'jeudi', 'vendredi', 'samedi', 'dimanche'];
const _months = [
  'janvier',
  'février',
  'mars',
  'avril',
  'mai',
  'juin',
  'juillet',
  'août',
  'septembre',
  'octobre',
  'novembre',
  'décembre',
];

/// "jeudi 18 décembre"
String longDay(DateTime d) => '${_days[d.weekday - 1]} ${d.day} ${_months[d.month - 1]}';

String today() {
  final n = DateTime.now();
  return '${n.year}-${n.month.toString().padLeft(2, '0')}-${n.day.toString().padLeft(2, '0')}';
}

/// Home of the app, like the Accueil of the PC: greeting, quick actions,
/// counters, the next tasks and the last recordings.
class Dashboard extends StatelessWidget {
  const Dashboard({
    super.key,
    required this.tasks,
    required this.meetings,
    required this.notes,
    required this.speechReady,
    required this.capture,
    required this.add,
    required this.open,
    required this.toggle,
    required this.go,
    required this.speech,
    required this.assistant,
  });

  final List<Item> tasks, meetings, notes;

  /// The transcription model is on the phone.
  final bool speechReady;
  final void Function(String source) capture;
  final void Function(String kind) add;
  final void Function(Item) open, toggle;
  final void Function(int tab) go;
  final VoidCallback speech, assistant;

  @override
  Widget build(BuildContext context) {
    final p = P.of(context);
    final now = DateTime.now();
    final day = today();
    final pending = tasks.where((t) => !t.done).toList();
    final late = pending.where((t) => t.due.isNotEmpty && t.due.compareTo(day) < 0).length;
    final due = pending.where((t) => t.due == day).length;
    var n = 0;
    Widget appear(Widget child) => Appear(index: n++, child: child);
    return ListView(
      padding: const EdgeInsets.fromLTRB(16, 6, 16, 150),
      children: [
        // A faint aurora haze behind the greeting, as on the PC's Accueil.
        appear(
          Stack(
            clipBehavior: Clip.none,
            children: [
              const Positioned(right: 10, top: 6, child: Orb(size: 130, opacity: 0.2, blur: 40)),
              Padding(
                padding: const EdgeInsets.fromLTRB(4, 0, 4, 16),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      now.hour < 18 && now.hour >= 5 ? 'Bonjour' : 'Bonsoir',
                      style: TextStyle(color: p.ink, fontSize: 34, fontWeight: FontWeight.w800, letterSpacing: -0.8),
                    ),
                    const SizedBox(height: 2),
                    Text(longDay(now), style: TextStyle(color: p.dim, fontSize: 15)),
                  ],
                ),
              ),
            ],
          ),
        ),
        appear(_RecordCard(capture: capture)),
        const SizedBox(height: 10),
        appear(
          Row(
            children: [
              Expanded(
                child: _Quick(
                  icon: Icons.edit_note_rounded,
                  title: 'Nouvelle note',
                  detail: 'Idées et listes',
                  onTap: () => add('note'),
                ),
              ),
              const SizedBox(width: 10),
              Expanded(
                child: _Quick(
                  icon: Icons.add_task_rounded,
                  title: 'Nouvelle tâche',
                  detail: 'Avec une échéance',
                  onTap: () => add('task'),
                ),
              ),
            ],
          ),
        ),
        const SizedBox(height: 10),
        appear(
          Row(
            children: [
              Expanded(
                child: _Count(pending.length, 'À faire', Icons.radio_button_unchecked_rounded, onTap: () => go(2)),
              ),
              const SizedBox(width: 10),
              Expanded(child: _Count(due, 'Aujourd’hui', Icons.today_rounded, onTap: () => go(2))),
              const SizedBox(width: 10),
              Expanded(
                child: _Count(late, 'En retard', Icons.schedule_rounded, alert: late > 0, onTap: () => go(2)),
              ),
            ],
          ),
        ),
        const SizedBox(height: 10),
        appear(_AssistantCard(onTap: assistant)),
        const SizedBox(height: 10),
        appear(
          Panel(
            onTap: speech,
            child: Row(
              children: [
                Container(
                  width: 42,
                  height: 42,
                  decoration: const BoxDecoration(gradient: P.auroraGradient, shape: BoxShape.circle),
                  child: const Icon(Icons.subtitles_outlined, color: Colors.white, size: 21),
                ),
                const SizedBox(width: 14),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        'Transcription sur ce téléphone',
                        style: TextStyle(color: p.ink, fontSize: 15.5, fontWeight: FontWeight.w700),
                      ),
                      Text(
                        speechReady ? 'Prête · sans PC ni Internet' : 'Hors connexion · 99 langues',
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(color: p.dim, fontSize: 13),
                      ),
                    ],
                  ),
                ),
                if (speechReady) const Tag('Prête', tone: 1) else Icon(Icons.chevron_right_rounded, color: p.dim),
              ],
            ),
          ),
        ),
        appear(_Heading('Tâches à venir', Icons.check_circle_outline_rounded, () => go(2))),
        if (pending.isEmpty)
          appear(_quiet(p, 'Rien à faire pour l’instant.'))
        else
          for (final t in pending.take(3))
            appear(
              Panel(
                onTap: () => open(t),
                padding: const EdgeInsets.fromLTRB(6, 6, 14, 6),
                child: Row(
                  children: [
                    IconButton(
                      onPressed: () => toggle(t),
                      icon: Icon(Icons.radio_button_unchecked_rounded, color: p.dim),
                    ),
                    Expanded(
                      child: Text(
                        t.title.isEmpty ? 'Sans titre' : t.title,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(color: p.ink, fontSize: 15.5, fontWeight: FontWeight.w600),
                      ),
                    ),
                    if (t.due.isNotEmpty) Tag(shortDay(t.due), tone: t.due.compareTo(day) < 0 ? 3 : 0),
                  ],
                ),
              ),
            ),
        appear(_Heading('Derniers enregistrements', Icons.graphic_eq_rounded, () => go(3))),
        if (meetings.isEmpty)
          appear(_quiet(p, 'Tes captures terminées apparaîtront ici.'))
        else
          for (final m in meetings.take(3))
            appear(
              Panel(
                onTap: () => open(m),
                padding: const EdgeInsets.fromLTRB(12, 12, 12, 12),
                child: Row(
                  children: [
                    Container(
                      width: 42,
                      height: 42,
                      decoration: BoxDecoration(
                        color: m.video ? p.irisTint : p.soft,
                        borderRadius: BorderRadius.circular(13),
                      ),
                      child: Icon(
                        m.video ? Icons.smart_display_rounded : Icons.graphic_eq_rounded,
                        color: m.video ? p.iris : p.ink,
                        size: 21,
                      ),
                    ),
                    const SizedBox(width: 12),
                    Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text(
                            m.title.isEmpty ? 'Sans titre' : m.title,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: TextStyle(color: p.ink, fontSize: 15.5, fontWeight: FontWeight.w600),
                          ),
                          Text(
                            '${clock(m.duration)}  ·  ${when(m.created)}${m.transcribed ? '  ·  transcrite' : ''}',
                            style: TextStyle(color: p.dim, fontSize: 12.5),
                          ),
                        ],
                      ),
                    ),
                    if (m.playable)
                      Round(
                        Icons.play_arrow_rounded,
                        size: 36,
                        background: p.ink,
                        color: p.onInk,
                        onTap: () => open(m),
                      ),
                  ],
                ),
              ),
            ),
        if (notes.isNotEmpty) ...[
          appear(_Heading('Notes récentes', Icons.sticky_note_2_outlined, () => go(1))),
          appear(
            SizedBox(
              height: 112,
              child: ListView.separated(
                scrollDirection: Axis.horizontal,
                itemCount: notes.length.clamp(0, 6),
                separatorBuilder: (_, _) => const SizedBox(width: 10),
                itemBuilder: (_, i) {
                  final note = notes[i];
                  return SizedBox(
                    width: 180,
                    child: Panel(
                      onTap: () => open(note),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text(
                            note.title.isEmpty ? 'Sans titre' : note.title,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: TextStyle(color: p.ink, fontSize: 15, fontWeight: FontWeight.w700),
                          ),
                          const SizedBox(height: 4),
                          Text(
                            note.body.trim(),
                            maxLines: 2,
                            overflow: TextOverflow.ellipsis,
                            style: TextStyle(color: p.dim, fontSize: 13, height: 1.3),
                          ),
                        ],
                      ),
                    ),
                  );
                },
              ),
            ),
          ),
        ],
      ],
    );
  }
}

/// 2026-12-17 → 17/12
String shortDay(String iso) {
  final d = DateTime.tryParse(iso);
  if (d == null) return iso;
  return '${d.day.toString().padLeft(2, '0')}/${d.month.toString().padLeft(2, '0')}';
}

class _Quick extends StatelessWidget {
  const _Quick({required this.icon, required this.title, required this.detail, this.onTap});
  final IconData icon;
  final String title, detail;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final p = P.of(context);
    return Opacity(
      opacity: onTap == null ? 0.45 : 1,
      child: DecoratedBox(
        decoration: BoxDecoration(borderRadius: BorderRadius.circular(24), boxShadow: p.lift),
        child: Material(
          color: p.card,
          clipBehavior: Clip.antiAlias,
          borderRadius: BorderRadius.circular(24),
          child: InkWell(
            onTap: onTap,
            child: Padding(
              padding: const EdgeInsets.all(14),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Container(
                    width: 38,
                    height: 38,
                    decoration: BoxDecoration(color: p.irisTint, borderRadius: BorderRadius.circular(13)),
                    child: Icon(icon, size: 20, color: p.iris),
                  ),
                  const SizedBox(height: 16),
                  Text(
                    title,
                    style: TextStyle(color: p.ink, fontSize: 16, fontWeight: FontWeight.w700),
                  ),
                  const SizedBox(height: 2),
                  Text(
                    detail,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(color: p.dim, fontSize: 12.5),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// The main action of the Accueil: a black card with the aurora, as on the PC.
class _RecordCard extends StatelessWidget {
  const _RecordCard({required this.capture});
  final void Function(String source) capture;

  @override
  Widget build(BuildContext context) {
    final p = P.of(context);
    Widget source(IconData icon, String label, VoidCallback? tap) => Opacity(
      opacity: tap == null ? 0.45 : 1,
      child: Material(
        color: Colors.white.withValues(alpha: 0.12),
        shape: const StadiumBorder(),
        clipBehavior: Clip.antiAlias,
        child: InkWell(
          onTap: tap,
          child: Padding(
            padding: const EdgeInsets.symmetric(vertical: 11, horizontal: 10),
            child: Row(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                Icon(icon, size: 18, color: Colors.white),
                const SizedBox(width: 7),
                Flexible(
                  child: Text(
                    label,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: const TextStyle(color: Colors.white, fontSize: 14, fontWeight: FontWeight.w600),
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
    return Material(
      color: P.island,
      clipBehavior: Clip.antiAlias,
      // Black on black in the dark theme: a hairline keeps the card visible.
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(30),
        side: p.dark ? BorderSide(color: p.line) : BorderSide.none,
      ),
      child: InkWell(
        onTap: () => capture('mic'),
        child: Stack(
          children: [
            const Positioned(right: -80, top: -100, child: Orb(size: 250)),
            Padding(
              padding: const EdgeInsets.fromLTRB(20, 20, 20, 18),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Row(
                    children: [
                      Container(
                        width: 52,
                        height: 52,
                        decoration: BoxDecoration(color: Colors.white.withValues(alpha: 0.12), shape: BoxShape.circle),
                        alignment: Alignment.center,
                        child: const Dot(size: 18),
                      ),
                      const Spacer(),
                      Container(
                        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
                        decoration: BoxDecoration(
                          color: Colors.white.withValues(alpha: 0.12),
                          borderRadius: BorderRadius.circular(999),
                        ),
                        child: const Text(
                          '3-2-1',
                          style: TextStyle(color: Colors.white, fontSize: 12, fontWeight: FontWeight.w700),
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(height: 22),
                  const Text(
                    'Enregistrer',
                    style: TextStyle(
                      color: Colors.white,
                      fontSize: 25,
                      fontWeight: FontWeight.w800,
                      letterSpacing: -0.5,
                    ),
                  ),
                  const SizedBox(height: 2),
                  const Text(
                    'Réunion, appel ou mémo vocal',
                    style: TextStyle(color: Color(0xffb4b4bd), fontSize: 13.5),
                  ),
                  const SizedBox(height: 16),
                  Row(
                    children: [
                      Expanded(child: source(Icons.mic_rounded, 'Micro', () => capture('mic'))),
                      const SizedBox(width: 8),
                      Expanded(
                        child: source(
                          Icons.screenshot_monitor_rounded,
                          screenCapture ? 'Écran' : 'Écran · Android',
                          screenCapture ? () => capture('screen') : null,
                        ),
                      ),
                    ],
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _Count extends StatelessWidget {
  const _Count(this.value, this.label, this.icon, {this.alert = false, this.onTap});
  final int value;
  final String label;
  final IconData icon;
  final bool alert;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final p = P.of(context);
    return DecoratedBox(
      decoration: BoxDecoration(borderRadius: BorderRadius.circular(20), boxShadow: p.lift),
      child: Material(
        color: p.card,
        borderRadius: BorderRadius.circular(20),
        clipBehavior: Clip.antiAlias,
        child: InkWell(
          onTap: onTap,
          child: Padding(
            padding: const EdgeInsets.fromLTRB(14, 12, 10, 12),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    // Counts up when the page opens.
                    TweenAnimationBuilder<double>(
                      tween: Tween(begin: 0, end: value.toDouble()),
                      duration: const Duration(milliseconds: 700),
                      curve: Curves.easeOutCubic,
                      builder: (_, v, _) => Text(
                        '${v.round()}',
                        style: TextStyle(
                          color: alert ? P.red : p.ink,
                          fontSize: 26,
                          fontWeight: FontWeight.w800,
                          fontFeatures: const [FontFeature.tabularFigures()],
                        ),
                      ),
                    ),
                    const Spacer(),
                    Icon(icon, size: 17, color: alert ? P.red : p.dim),
                  ],
                ),
                Text(
                  label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(color: p.dim, fontSize: 12.5),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

class _Heading extends StatelessWidget {
  const _Heading(this.title, this.icon, this.more);
  final String title;
  final IconData icon;
  final VoidCallback more;

  @override
  Widget build(BuildContext context) {
    final p = P.of(context);
    return Padding(
      padding: const EdgeInsets.fromLTRB(4, 18, 0, 8),
      child: Row(
        children: [
          Icon(icon, size: 18, color: p.dim),
          const SizedBox(width: 8),
          Expanded(
            child: Text(
              title,
              style: TextStyle(color: p.ink, fontSize: 17, fontWeight: FontWeight.w700),
            ),
          ),
          TextButton(
            onPressed: more,
            style: TextButton.styleFrom(foregroundColor: p.iris, visualDensity: VisualDensity.compact),
            child: const Text('Tout voir'),
          ),
        ],
      ),
    );
  }
}

Widget _quiet(P p, String text) => Container(
  margin: const EdgeInsets.only(bottom: 10),
  padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 18),
  decoration: BoxDecoration(
    borderRadius: BorderRadius.circular(20),
    border: Border.all(color: p.line),
  ),
  child: Text(text, style: TextStyle(color: p.dim, fontSize: 14)),
);

/// The assistant is the voice of the app: a black island card with a slow aurora
/// orb and a microphone ringed by the aurora, like the PC's Mémoire IA.
class _AssistantCard extends StatelessWidget {
  const _AssistantCard({required this.onTap});
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final p = P.of(context);
    return Material(
      color: P.island,
      clipBehavior: Clip.antiAlias,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(24),
        side: p.dark ? BorderSide(color: p.line) : BorderSide.none,
      ),
      child: InkWell(
        onTap: onTap,
        child: Stack(
          children: [
            const Positioned(left: -70, bottom: -120, child: Orb(size: 200, opacity: 0.45)),
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 16, 14, 16),
              child: Row(
                children: [
                  Container(
                    width: 46,
                    height: 46,
                    padding: const EdgeInsets.all(2),
                    decoration: const BoxDecoration(gradient: P.auroraGradient, shape: BoxShape.circle),
                    child: Container(
                      decoration: const BoxDecoration(color: P.island, shape: BoxShape.circle),
                      child: const Icon(Icons.mic_rounded, color: Colors.white, size: 21),
                    ),
                  ),
                  const SizedBox(width: 14),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        const Text(
                          'Parle à Appel Studio',
                          style: TextStyle(color: Colors.white, fontSize: 15.5, fontWeight: FontWeight.w700),
                        ),
                        const SizedBox(height: 2),
                        Text(
                          '« Lance une réunion » · « tâche : … » · « mes tâches »',
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(color: Colors.white.withValues(alpha: 0.62), fontSize: 13),
                        ),
                      ],
                    ),
                  ),
                  Icon(Icons.chevron_right_rounded, color: Colors.white.withValues(alpha: 0.7)),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}
