import 'package:material_ui/material_ui.dart';

/// Studio identity, shared with the Windows app and the website: ink for the
/// main action, "iris" for accents, the aurora gradient for everything voice,
/// red for capture.
class P {
  const P(this.dark);
  final bool dark;
  static P of(BuildContext c) => P(Theme.of(c).brightness == Brightness.dark);

  static const red = Color(0xffff3b30);
  static const green = Color(0xff22b357);
  static const orange = Color(0xffff9f0a);
  static const island = Color(0xff000000);

  /// Blue, violet, pink, orange: the voice of the Studio.
  static const aurora = [Color(0xff3e7bfa), Color(0xff7a5cfa), Color(0xffd95bd0), Color(0xffff8a4c)];
  static const auroraGradient = LinearGradient(colors: aurora);

  /// Colour of the aurora at [t] (0 to 1), for bars and dots.
  static Color auroraAt(double t) {
    final x = t.clamp(0.0, 1.0) * (aurora.length - 1);
    final i = x.floor().clamp(0, aurora.length - 2);
    return Color.lerp(aurora[i], aurora[i + 1], x - i)!;
  }

  Color get bg => dark ? const Color(0xff0a0a0f) : const Color(0xfff4f5f8);
  Color get card => dark ? const Color(0xff15151c) : const Color(0xffffffff);
  Color get soft => dark ? const Color(0xff22222b) : const Color(0xffeceef3);
  Color get ink => dark ? const Color(0xfff3f3f7) : const Color(0xff0f1015);
  Color get dim => dark ? const Color(0xff9c9dad) : const Color(0xff62646f);
  Color get line => dark ? const Color(0xff2c2c37) : const Color(0xffe4e6ee);
  Color get onInk => dark ? const Color(0xff0a0a0f) : const Color(0xffffffff);
  Color get iris => dark ? const Color(0xff8e80ff) : const Color(0xff5b4df5);
  Color get irisTint => dark ? const Color(0xff262242) : const Color(0xffeeedff);

  /// Soft lift of the cards in the light theme; a hairline in the dark one.
  List<BoxShadow> get lift => dark
      ? const []
      : const [
          BoxShadow(color: Color(0x0a0f1015), blurRadius: 2, offset: Offset(0, 1)),
          BoxShadow(color: Color(0x0d0f1015), blurRadius: 16, offset: Offset(0, 4)),
        ];
}

ThemeData studioTheme(Brightness b) {
  final p = P(b == Brightness.dark);
  final scheme = ColorScheme.fromSeed(seedColor: const Color(0xff5b4df5), brightness: b).copyWith(
    primary: p.ink,
    onPrimary: p.onInk,
    secondary: p.iris,
    surface: p.card,
    onSurface: p.ink,
    error: P.red,
  );
  final shape = RoundedRectangleBorder(borderRadius: BorderRadius.circular(26));
  return ThemeData(
    useMaterial3: true,
    brightness: b,
    colorScheme: scheme,
    scaffoldBackgroundColor: p.bg,
    canvasColor: p.bg,
    dividerColor: p.line,
    splashFactory: InkSparkle.splashFactory,
    dialogTheme: DialogThemeData(backgroundColor: p.card, surfaceTintColor: Colors.transparent, shape: shape),
    bottomSheetTheme: BottomSheetThemeData(
      backgroundColor: p.card,
      surfaceTintColor: Colors.transparent,
      showDragHandle: true,
      dragHandleColor: p.line,
      shape: const RoundedRectangleBorder(borderRadius: BorderRadius.vertical(top: Radius.circular(30))),
    ),
    snackBarTheme: SnackBarThemeData(
      behavior: SnackBarBehavior.floating,
      backgroundColor: P.island,
      contentTextStyle: const TextStyle(color: Colors.white, fontSize: 15),
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(999)),
    ),
    inputDecorationTheme: InputDecorationTheme(
      filled: true,
      fillColor: p.soft,
      hintStyle: TextStyle(color: p.dim),
      contentPadding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
      border: OutlineInputBorder(borderRadius: BorderRadius.circular(16), borderSide: BorderSide.none),
      focusedBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(16), borderSide: BorderSide(color: p.iris, width: 1.6)),
    ),
    textSelectionTheme: TextSelectionThemeData(cursorColor: p.iris, selectionColor: p.iris.withValues(alpha: 0.25)),
    switchTheme: SwitchThemeData(
      thumbColor: const WidgetStatePropertyAll(Colors.white),
      trackColor: WidgetStateProperty.resolveWith((s) => s.contains(WidgetState.selected) ? p.iris : p.line),
      trackOutlineColor: const WidgetStatePropertyAll(Colors.transparent),
    ),
    progressIndicatorTheme: ProgressIndicatorThemeData(color: p.iris),
    sliderTheme: SliderThemeData(
      activeTrackColor: p.ink,
      inactiveTrackColor: p.soft,
      thumbColor: p.ink,
      overlayShape: SliderComponentShape.noOverlay,
      trackHeight: 4,
    ),
  );
}
