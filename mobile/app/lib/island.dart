import 'package:material_ui/material_ui.dart';

import 'recorder.dart';
import 'theme.dart';
import 'widgets.dart';

/// Dynamic Island of the capture: a black pill with the red dot, the clock and
/// the level; a touch unfolds Pause, Supprimer and Arrêter with a spring.
class Island extends StatefulWidget {
  const Island({super.key});
  @override
  State<Island> createState() => _IslandState();
}

class _IslandState extends State<Island> {
  final rec = Recorder.instance;
  bool open = false;

  @override
  void initState() {
    super.initState();
    rec.addListener(_update);
  }

  @override
  void dispose() {
    rec.removeListener(_update);
    super.dispose();
  }

  void _update() => setState(() {});

  Future<void> discard() async {
    if (await confirm(context, 'Supprimer la capture ?', 'L’enregistrement en cours sera effacé sans être sauvegardé.',
        action: 'Supprimer', danger: true)) {
      await rec.stop(keep: false);
      if (mounted) toast(context, 'Capture supprimée · rien n’a été sauvegardé');
    }
  }

  @override
  Widget build(BuildContext context) {
    final p = P.of(context);
    const white = Colors.white;
    const grey = Color(0xffa1a1a6);
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
      child: Center(
        child: GestureDetector(
          onTap: () => setState(() => open = !open),
          child: AnimatedContainer(
            duration: const Duration(milliseconds: 460),
            curve: Curves.easeOutBack,
            width: open ? MediaQuery.of(context).size.width - 32 : 236,
            padding: EdgeInsets.fromLTRB(16, open ? 16 : 11, 16, open ? 16 : 11),
            decoration: BoxDecoration(
              color: P.island,
              borderRadius: BorderRadius.circular(open ? 30 : 999),
              border: p.dark ? Border.all(color: const Color(0xff2c2c2e)) : null,
              boxShadow: const [BoxShadow(color: Color(0x33000000), blurRadius: 18, offset: Offset(0, 6))],
            ),
            child: AnimatedSize(
              duration: const Duration(milliseconds: 380),
              curve: Curves.easeOutBack,
              alignment: Alignment.topCenter,
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Row(children: [
                    Dot(size: 10, live: !rec.paused, color: rec.paused ? P.orange : P.red),
                    const SizedBox(width: 10),
                    Text(clock(rec.elapsed),
                        style: const TextStyle(
                            color: white,
                            fontSize: 17,
                            fontWeight: FontWeight.w700,
                            fontFeatures: [FontFeature.tabularFigures()])),
                    const SizedBox(width: 10),
                    // Shrinks to nothing while the pill is still narrow.
                    Expanded(
                      child: open
                          ? Text(rec.paused ? 'En pause' : rec.source,
                              maxLines: 1,
                              overflow: TextOverflow.clip,
                              softWrap: false,
                              style: const TextStyle(color: grey, fontSize: 14))
                          // Folded, a small icon still says what is recorded.
                          : Align(
                              alignment: Alignment.centerLeft,
                              child: Icon(rec.screen ? Icons.screenshot_monitor_rounded : Icons.mic_rounded,
                                  size: 16, color: grey),
                            ),
                    ),
                    Bars(rec.paused ? List.filled(rec.levels.length, 0.0) : rec.levels,
                        color: rec.paused ? grey : null),
                  ]),
                  if (open) ...[
                    const SizedBox(height: 16),
                    Row(children: [
                      Expanded(
                        child: _button(rec.paused ? Icons.play_arrow_rounded : Icons.pause_rounded,
                            rec.paused ? 'Reprendre' : 'Pause', const Color(0xff2c2c2e), white, rec.togglePause),
                      ),
                      const SizedBox(width: 8),
                      Expanded(
                        child: _button(Icons.delete_outline_rounded, 'Supprimer', const Color(0xff3a1d1f), P.red, discard),
                      ),
                      const SizedBox(width: 8),
                      Expanded(
                        child: _button(Icons.stop_rounded, 'Arrêter', white, Colors.black, () {
                          setState(() => open = false);
                          rec.stop();
                        }),
                      ),
                    ]),
                  ],
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }

  Widget _button(IconData icon, String label, Color bg, Color fg, VoidCallback onTap) => Material(
        color: bg,
        shape: const StadiumBorder(),
        clipBehavior: Clip.antiAlias,
        child: InkWell(
          onTap: onTap,
          child: Padding(
            padding: const EdgeInsets.symmetric(vertical: 12),
            child: Column(mainAxisSize: MainAxisSize.min, children: [
              Icon(icon, color: fg, size: 22),
              const SizedBox(height: 2),
              Text(label, style: TextStyle(color: fg, fontSize: 12.5, fontWeight: FontWeight.w600)),
            ]),
          ),
        ),
      );
}
