import 'dart:async';
import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import 'native.dart';
import 'recorder.dart';
import 'sounds.dart';
import 'theme.dart';
import 'widgets.dart';

/// Screen capture exists on Android only: iOS needs a broadcast extension.
bool get screenCapture => !kIsWeb && (Platform.isAndroid || debugScreenCapture);

/// The visual tests draw the Android sheet on the desktop.
@visibleForTesting
bool debugScreenCapture = false;

/// New capture, as on the Capture page of the PC: source, options, a large
/// button and the 3-2-1. [source] preselects 'mic' or 'screen'.
Future<void> openCapture(BuildContext context, {String? source}) async {
  final rec = Recorder.instance;
  if (rec.running) return;
  final o = rec.options;
  if (source != null) o.source = source;
  if (!screenCapture) o.source = 'mic';
  final screen = await showModalBottomSheet<bool>(
    context: context,
    isScrollControlled: true,
    builder: (_) => const CaptureSheet(),
  );
  if (screen == null) return;
  await o.save();
  await rec.start(screen: screen);
}

class CaptureSheet extends StatefulWidget {
  const CaptureSheet({super.key});
  @override
  State<CaptureSheet> createState() => _CaptureSheetState();
}

class _CaptureSheetState extends State<CaptureSheet> with WidgetsBindingObserver {
  final o = Recorder.instance.options;
  bool overlay = true;

  /// 3, 2, 1 while the countdown runs.
  int? count;
  Timer? _timer;

  bool get screen => o.source == 'screen';

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    _overlay();
  }

  // Back from the system settings: read the permission again.
  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.resumed) _overlay();
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    _timer?.cancel();
    super.dispose();
  }

  Future<void> _overlay() async {
    if (!Native.android) return;
    final allowed = await Native.overlayAllowed();
    if (mounted) setState(() => overlay = allowed);
  }

  Future<void> bubble(bool on) async {
    setState(() => o.bubble = on);
    if (on && !await Native.overlayAllowed()) {
      await Native.overlayAsk();
    }
  }

  void go() {
    HapticFeedback.lightImpact();
    // The screen first shows the Android dialog, which already gives time.
    if (screen || !o.countdown) {
      Navigator.pop(context, screen);
      return;
    }
    setState(() => count = 3);
    _timer = Timer.periodic(const Duration(seconds: 1), (t) {
      if (count == 1) {
        t.cancel();
        Navigator.pop(context, false);
        return;
      }
      HapticFeedback.selectionClick();
      setState(() => count = count! - 1);
    });
  }

  @override
  Widget build(BuildContext context) {
    final p = P.of(context);
    return SafeArea(
      child: Padding(
        padding: const EdgeInsets.fromLTRB(20, 0, 20, 16),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text('Nouvelle capture', style: TextStyle(color: p.ink, fontSize: 26, fontWeight: FontWeight.w800, letterSpacing: -0.4)),
            const SizedBox(height: 4),
            Text(screen ? 'Ce qui s’affiche sur le téléphone, avec ta voix.' : 'Le micro du téléphone : réunion, appel, mémo vocal.',
                style: TextStyle(color: p.dim, fontSize: 14.5)),
            const SizedBox(height: 18),
            Row(children: [
              Expanded(
                child: _source(p, 'mic', Icons.mic_rounded, 'Micro', 'Voix et réunions'),
              ),
              const SizedBox(width: 10),
              Expanded(
                child: _source(p, 'screen', Icons.screenshot_monitor_rounded, 'Écran',
                    screenCapture ? 'Vidéo + micro' : 'Android uniquement'),
              ),
            ]),
            const SizedBox(height: 14),
            Container(
              decoration: BoxDecoration(color: p.soft, borderRadius: BorderRadius.circular(20)),
              child: Column(children: [
                AnimatedSize(
                  duration: const Duration(milliseconds: 240),
                  curve: Curves.easeOutCubic,
                  child: screen
                      ? _option(p, Icons.mic_none_rounded, 'Inclure le micro', 'Ta voix sur la vidéo', o.mic,
                          (v) {
                            setState(() => o.mic = v);
                            UiSounds.control(v ? '02-interrupteur-actif' : '03-interrupteur-inactif');
                          })
                      : _option(p, Icons.timer_outlined, 'Décompte 3-2-1', 'Avant de démarrer, comme sur le PC',
                          o.countdown, (v) => setState(() => o.countdown = v)),
                ),
                if (Native.android || debugScreenCapture) ...[
                  Divider(height: 1, indent: 56, color: p.line),
                  _option(
                    p,
                    Icons.picture_in_picture_alt_rounded,
                    'Bulle flottante',
                    o.bubble && !overlay ? 'Autorisation requise : touche pour l’accorder' : 'Pause et arrêt depuis les autres applis',
                    o.bubble && overlay,
                    bubble,
                  ),
                ],
              ]),
            ),
            const SizedBox(height: 12),
            Row(children: [
              Icon(Icons.info_outline_rounded, size: 16, color: p.dim),
              const SizedBox(width: 6),
              Expanded(
                child: Text('Préviens les personnes enregistrées. Tout reste sur le téléphone.',
                    style: TextStyle(color: p.dim, fontSize: 12.5)),
              ),
            ]),
            const SizedBox(height: 16),
            _start(p),
          ],
        ),
      ),
    );
  }

  Widget _source(P p, String id, IconData icon, String title, String detail) {
    final on = o.source == id;
    final enabled = id == 'mic' || screenCapture;
    return Opacity(
      opacity: enabled ? 1 : 0.45,
      child: GestureDetector(
        onTap: !enabled || count != null
            ? null
            : () {
                HapticFeedback.selectionClick();
                setState(() => o.source = id);
              },
        child: AnimatedContainer(
          duration: const Duration(milliseconds: 260),
          curve: Curves.easeOutCubic,
          padding: const EdgeInsets.all(16),
          decoration: BoxDecoration(
            color: on ? P.island : p.soft,
            borderRadius: BorderRadius.circular(22),
            border: on && p.dark ? Border.all(color: p.line) : null,
            boxShadow: [
              if (on && !p.dark) const BoxShadow(color: Color(0x18000000), blurRadius: 18, offset: Offset(0, 4)),
            ],
          ),
          child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
            Row(children: [
              Container(
                width: 38,
                height: 38,
                decoration: BoxDecoration(
                  color: on ? const Color(0xff2c2c2e) : p.card,
                  shape: BoxShape.circle,
                ),
                child: Icon(icon, size: 20, color: on ? Colors.white : p.ink),
              ),
              const Spacer(),
              AnimatedOpacity(
                duration: const Duration(milliseconds: 200),
                opacity: on ? 1 : 0,
                child: const Dot(size: 9),
              ),
            ]),
            const SizedBox(height: 14),
            Text(title,
                style: TextStyle(color: on ? Colors.white : p.ink, fontSize: 17, fontWeight: FontWeight.w700)),
            const SizedBox(height: 2),
            Text(detail,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(color: on ? const Color(0xffa1a1a6) : p.dim, fontSize: 13)),
          ]),
        ),
      ),
    );
  }

  Widget _option(P p, IconData icon, String title, String detail, bool value, ValueChanged<bool> changed) => Padding(
        key: ValueKey(title),
        padding: const EdgeInsets.fromLTRB(16, 8, 10, 8),
        child: Row(children: [
          Icon(icon, color: p.ink, size: 22),
          const SizedBox(width: 18),
          Expanded(
            child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
              Text(title, style: TextStyle(color: p.ink, fontSize: 15.5, fontWeight: FontWeight.w600)),
              Text(detail, style: TextStyle(color: p.dim, fontSize: 12.5)),
            ]),
          ),
          Switch(value: value, onChanged: count == null ? changed : null),
        ]),
      );

  Widget _start(P p) => DecoratedBox(
        decoration: BoxDecoration(
          borderRadius: BorderRadius.circular(999),
          boxShadow: [
            BoxShadow(color: P.aurora[1].withValues(alpha: p.dark ? 0.45 : 0.35), blurRadius: 26, offset: const Offset(-24, 8)),
            BoxShadow(color: P.aurora[3].withValues(alpha: p.dark ? 0.35 : 0.28), blurRadius: 26, offset: const Offset(24, 8)),
          ],
        ),
        child: Material(
        color: P.island,
        shape: StadiumBorder(side: p.dark ? BorderSide(color: p.line) : BorderSide.none),
        clipBehavior: Clip.antiAlias,
        child: InkWell(
          onTap: count == null ? go : null,
          child: SizedBox(
            height: 60,
            child: AnimatedSwitcher(
              duration: const Duration(milliseconds: 280),
              transitionBuilder: (child, a) => ScaleTransition(
                scale: Tween(begin: 0.6, end: 1.0).animate(CurvedAnimation(parent: a, curve: Curves.easeOutBack)),
                child: FadeTransition(opacity: a, child: child),
              ),
              child: count != null
                  ? Text('$count',
                      key: ValueKey(count),
                      style: const TextStyle(color: Colors.white, fontSize: 30, fontWeight: FontWeight.w800, height: 2))
                  : Row(key: const ValueKey('go'), mainAxisAlignment: MainAxisAlignment.center, children: [
                      Container(
                        width: 22,
                        height: 22,
                        decoration: BoxDecoration(
                          shape: BoxShape.circle,
                          border: Border.all(color: Colors.white, width: 2),
                        ),
                        alignment: Alignment.center,
                        child: const Dot(size: 11),
                      ),
                      const SizedBox(width: 12),
                      Text(screen ? 'Enregistrer l’écran' : 'Démarrer',
                          style: const TextStyle(color: Colors.white, fontSize: 17, fontWeight: FontWeight.w700)),
                    ]),
            ),
          ),
        ),
        ),
      );
}
