import 'dart:math';
import 'dart:ui' show ImageFilter;

import 'package:material_ui/material_ui.dart';
import 'sounds.dart';

import 'theme.dart';

String clock(int ms) {
  final s = max(0, ms ~/ 1000);
  String two(int v) => v.toString().padLeft(2, '0');
  return s >= 3600 ? '${s ~/ 3600}:${two(s ~/ 60 % 60)}:${two(s % 60)}' : '${two(s ~/ 60)}:${two(s % 60)}';
}

/// "Aujourd'hui 14:05", "Hier 09:12" or "17/12/2026".
String when(int ms) {
  final d = DateTime.fromMillisecondsSinceEpoch(ms);
  final now = DateTime.now();
  String two(int v) => v.toString().padLeft(2, '0');
  final day = DateTime(d.year, d.month, d.day);
  final today = DateTime(now.year, now.month, now.day);
  final diff = today.difference(day).inDays;
  final hour = '${two(d.hour)}:${two(d.minute)}';
  if (diff == 0) return 'Aujourd’hui $hour';
  if (diff == 1) return 'Hier $hour';
  return '${two(d.day)}/${two(d.month)}/${d.year}';
}

/// Capsule button. 1: ink (main action), 2: soft grey, 3: red danger, 4: iris accent, 0: outline.
/// The mark of the Studio: an A whose bar is three voice levels, on the
/// dark square of the Windows and Android icons (src/brand.rs, 100-unit grid).
class Mark extends StatelessWidget {
  const Mark({super.key, this.size = 30});
  final double size;

  @override
  Widget build(BuildContext context) =>
      CustomPaint(size: Size.square(size), painter: const _MarkPainter());
}

class _MarkPainter extends CustomPainter {
  const _MarkPainter();

  @override
  void paint(Canvas canvas, Size size) {
    canvas.scale(size.width / 100);
    // NoteAI: a black square lit from the top left, two brackets around three
    // rising voice levels (same geometry as src/brand.rs and docs/images/logo.png).
    const square = Rect.fromLTWH(1, 1, 98, 98);
    canvas.drawRRect(
      RRect.fromRectAndRadius(square, const Radius.circular(26)),
      Paint()
        ..shader = const LinearGradient(
          begin: Alignment.topCenter,
          end: Alignment.bottomCenter,
          colors: [Color(0xFF262626), Color(0xFF0E0E0E)],
        ).createShader(square),
    );
    canvas.drawRRect(
      RRect.fromRectAndRadius(const Rect.fromLTWH(1.6, 1.6, 96.8, 96.8), const Radius.circular(25.4)),
      Paint()
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.2
        ..shader = const LinearGradient(
          begin: Alignment.topLeft,
          end: Alignment.bottomRight,
          colors: [Color(0x8CFFFFFF), Color(0x00FFFFFF)],
          stops: [0, 0.45],
        ).createShader(square),
    );
    final ink = Paint()
      ..color = Colors.white
      ..style = PaintingStyle.stroke
      ..strokeCap = StrokeCap.round
      ..strokeJoin = StrokeJoin.round
      ..strokeWidth = 6.8;
    canvas.drawPath(Path()..moveTo(34, 32.1)..lineTo(19.2, 49.2)..lineTo(34, 66.3), ink);
    canvas.drawPath(Path()..moveTo(66.2, 32.1)..lineTo(81, 49.2)..lineTo(66.2, 66.3), ink);
    ink.strokeWidth = 6;
    canvas.drawLine(const Offset(36.9, 53.8), const Offset(38.7, 48.7), ink);
    canvas.drawLine(const Offset(45, 57.4), const Offset(48.6, 45.2), ink);
    canvas.drawLine(const Offset(54.5, 57.9), const Offset(59.4, 36.8), ink);
  }

  @override
  bool shouldRepaint(_MarkPainter oldDelegate) => false;
}

class Pill extends StatelessWidget {
  const Pill(this.label, {super.key, this.onTap, this.kind = 2, this.icon, this.expand = false});
  final String label;
  final VoidCallback? onTap;
  final int kind;
  final IconData? icon;
  final bool expand;

  @override
  Widget build(BuildContext context) {
    final p = P.of(context);
    final (bg, fg) = switch (kind) {
      1 => (p.ink, p.onInk),
      3 => (p.dark ? const Color(0xff3a1d1f) : const Color(0xffffeceb), P.red),
      4 => (p.iris, Colors.white),
      0 => (p.card, p.ink),
      _ => (p.soft, p.ink),
    };
    final disabled = onTap == null;
    return Opacity(
      opacity: disabled ? 0.4 : 1,
      child: Material(
        color: bg,
        shape: StadiumBorder(side: kind == 0 ? BorderSide(color: p.line) : BorderSide.none),
        clipBehavior: Clip.antiAlias,
        child: InkWell(
          onTap: onTap,
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 12),
            child: Row(
              mainAxisSize: expand ? MainAxisSize.max : MainAxisSize.min,
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                if (icon != null) ...[Icon(icon, size: 19, color: fg), const SizedBox(width: 8)],
                Flexible(
                  child: Text(label,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(color: fg, fontSize: 15, fontWeight: FontWeight.w600)),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

/// Round icon button on a soft disc.
class Round extends StatelessWidget {
  const Round(this.icon, {super.key, this.onTap, this.size = 40, this.color, this.background, this.tooltip});
  final IconData icon;
  final VoidCallback? onTap;
  final double size;
  final Color? color, background;
  final String? tooltip;

  @override
  Widget build(BuildContext context) {
    final p = P.of(context);
    final button = Material(
      color: background ?? p.soft,
      shape: const CircleBorder(),
      clipBehavior: Clip.antiAlias,
      child: InkWell(
        onTap: onTap,
        child: SizedBox.square(
            dimension: size, child: Icon(icon, size: size * 0.5, color: color ?? p.ink)),
      ),
    );
    return tooltip == null ? button : Tooltip(message: tooltip!, child: button);
  }
}

/// Rounded card of the lists.
class Panel extends StatelessWidget {
  const Panel({super.key, required this.child, this.onTap, this.onLongPress, this.padding});
  final Widget child;
  final VoidCallback? onTap, onLongPress;
  final EdgeInsets? padding;

  @override
  Widget build(BuildContext context) {
    final p = P.of(context);
    return Padding(
      padding: const EdgeInsets.only(bottom: 10),
      child: DecoratedBox(
        decoration: BoxDecoration(borderRadius: BorderRadius.circular(22), boxShadow: p.lift),
        child: Material(
          color: p.card,
          borderRadius: BorderRadius.circular(22),
          clipBehavior: Clip.antiAlias,
          child: InkWell(
            onTap: onTap,
            onLongPress: onLongPress,
            child: Padding(padding: padding ?? const EdgeInsets.all(16), child: child),
          ),
        ),
      ),
    );
  }
}

/// Rises and fades in the first time it is built; [index] staggers a list.
class Appear extends StatelessWidget {
  const Appear({super.key, required this.child, this.index = 0});
  final Widget child;
  final int index;

  @override
  Widget build(BuildContext context) {
    final delay = min(index, 8) * 45;
    final total = 320 + delay;
    return TweenAnimationBuilder<double>(
      tween: Tween(begin: 0, end: 1),
      duration: Duration(milliseconds: total),
      curve: Interval(delay / total, 1, curve: Curves.easeOutCubic),
      builder: (_, v, child) => Opacity(
        opacity: v,
        child: Transform.translate(offset: Offset(0, (1 - v) * 14), child: child),
      ),
      child: child,
    );
  }
}

/// Small rounded label: 0 neutral, 1 success, 2 warning, 3 error, 4 iris.
class Tag extends StatelessWidget {
  const Tag(this.label, {super.key, this.tone = 0});
  final String label;
  final int tone;

  @override
  Widget build(BuildContext context) {
    final p = P.of(context);
    final fg = switch (tone) { 1 => P.green, 2 => P.orange, 3 => P.red, 4 => p.iris, _ => p.dim };
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 9, vertical: 3),
      decoration: BoxDecoration(
          color: fg.withValues(alpha: p.dark ? 0.2 : 0.12), borderRadius: BorderRadius.circular(999)),
      child: Text(label, style: TextStyle(color: fg, fontSize: 12, fontWeight: FontWeight.w600)),
    );
  }
}

/// Red dot; while [live] it breathes with a glow, as during a capture.
class Dot extends StatefulWidget {
  const Dot({super.key, this.size = 10, this.live = false, this.color = P.red});
  final double size;
  final bool live;
  final Color color;
  @override
  State<Dot> createState() => _DotState();
}

class _DotState extends State<Dot> with SingleTickerProviderStateMixin {
  late final _c = AnimationController(vsync: this, duration: const Duration(milliseconds: 1100));

  @override
  void initState() {
    super.initState();
    _animate();
  }

  @override
  void didUpdateWidget(Dot old) {
    super.didUpdateWidget(old);
    _animate();
  }

  void _animate() {
    if (widget.live && !_c.isAnimating) {
      _c.repeat(reverse: true);
    } else if (!widget.live) {
      _c.stop();
    }
  }

  @override
  void dispose() {
    _c.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => AnimatedBuilder(
        animation: _c,
        builder: (_, _) => Container(
          width: widget.size,
          height: widget.size,
          decoration: BoxDecoration(
            shape: BoxShape.circle,
            color: widget.color,
            boxShadow: [
              if (widget.live)
                BoxShadow(color: widget.color.withValues(alpha: 0.55 * _c.value), blurRadius: 8, spreadRadius: 1),
            ],
          ),
        ),
      );
}

/// Level bars of the island: [levels] from 0 to 1, flat when paused.
/// Without [color], each bar takes its colour along the aurora.
class Bars extends StatelessWidget {
  const Bars(this.levels, {super.key, this.color, this.height = 18});
  final List<double> levels;
  final Color? color;
  final double height;

  @override
  Widget build(BuildContext context) => SizedBox(
        height: height,
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            for (var i = 0; i < levels.length; i++)
              AnimatedContainer(
                duration: const Duration(milliseconds: 120),
                margin: const EdgeInsets.symmetric(horizontal: 1.5),
                width: 3,
                height: max(3, levels[i] * height),
                decoration: BoxDecoration(
                    color: color ?? P.auroraAt(levels.length < 2 ? 0 : i / (levels.length - 1)),
                    borderRadius: BorderRadius.circular(2)),
              ),
          ],
        ),
      );
}

/// Aurora glow that turns slowly behind a capture action, like the PC record button.
class Orb extends StatefulWidget {
  const Orb({super.key, this.size = 220, this.opacity = 0.55, this.blur = 40});
  final double size, opacity, blur;
  @override
  State<Orb> createState() => _OrbState();
}

class _OrbState extends State<Orb> with SingleTickerProviderStateMixin {
  late final _c = AnimationController(vsync: this, duration: const Duration(seconds: 10))..repeat();

  @override
  void dispose() {
    _c.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => IgnorePointer(
        child: ImageFiltered(
          imageFilter: ImageFilter.blur(sigmaX: widget.blur, sigmaY: widget.blur),
          child: RotationTransition(
            turns: _c,
            child: Opacity(
              opacity: widget.opacity,
              child: Container(
                width: widget.size,
                height: widget.size,
                decoration: const BoxDecoration(
                  shape: BoxShape.circle,
                  gradient: SweepGradient(colors: [...P.aurora, Color(0xff3e7bfa)]),
                ),
              ),
            ),
          ),
        ),
      );
}

Future<bool> confirm(BuildContext context, String title, String text,
    {String action = 'Confirmer', bool danger = false}) async {
  if (danger) UiSounds.fire('16-alerte');
  final p = P.of(context);
  final ok = await showDialog<bool>(
    context: context,
    builder: (c) => AlertDialog(
      title: Text(title, style: TextStyle(color: p.ink, fontWeight: FontWeight.w700, fontSize: 20)),
      content: Text(text, style: TextStyle(color: p.dim, fontSize: 15, height: 1.35)),
      actionsPadding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
      actions: [
        Pill('Annuler', onTap: () => Navigator.pop(c, false)),
        Pill(action, kind: danger ? 3 : 1, onTap: () => Navigator.pop(c, true)),
      ],
    ),
  );
  return ok ?? false;
}

void toast(BuildContext context, String text) {
  final m = ScaffoldMessenger.of(context);
  m.hideCurrentSnackBar();
  m.showSnackBar(SnackBar(content: Text(text), duration: const Duration(seconds: 3)));
}

/// Choice of actions from the bottom of the screen, as on iOS.
Future<void> actions(BuildContext context, String title, List<(IconData, String, bool, VoidCallback)> items) {
  final p = P.of(context);
  return showModalBottomSheet<void>(
    context: context,
    builder: (c) => SafeArea(
      child: Padding(
        padding: const EdgeInsets.fromLTRB(16, 0, 16, 12),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(8, 0, 8, 12),
              child: Text(title,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(color: p.ink, fontSize: 17, fontWeight: FontWeight.w700)),
            ),
            for (final (icon, label, danger, run) in items)
              ListTile(
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
                leading: Icon(icon, color: danger ? P.red : p.dim),
                title: Text(label,
                    style: TextStyle(
                        color: danger ? P.red : p.ink, fontSize: 16, fontWeight: FontWeight.w500)),
                onTap: () {
                  Navigator.pop(c);
                  run();
                },
              ),
          ],
        ),
      ),
    ),
  );
}
