import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';

/// Android-only features written in Kotlin (MainActivity, ScreenService,
/// Bubble): screen capture and the floating island over the other apps.
/// Elsewhere, and in the tests, every call is a harmless no-op.
class Native {
  static const _channel = MethodChannel('appel.studio/native');

  static bool get android => !kIsWeb && Platform.isAndroid && !_testing;
  static final _testing = Platform.environment.containsKey('FLUTTER_TEST');

  /// [on] receives "pause", "stop" and "ended" (screen sharing stopped by Android).
  static void listen(void Function(String event) on) {
    if (!android) return;
    _channel.setMethodCallHandler((call) async {
      if (call.method == 'event') on('${call.arguments}');
    });
  }

  /// Shows the Android dialog, then records the screen; false when refused.
  static Future<bool> screenStart(String path, String title, {required bool mic}) async =>
      android && (await _channel.invokeMethod<bool>('screenStart', {'path': path, 'title': title, 'mic': mic}) ?? false);

  static Future<bool> screenPause(bool on) async =>
      android && (await _channel.invokeMethod<bool>('screenPause', {'on': on}) ?? false);

  /// The finished file, or null when nothing was kept.
  static Future<String?> screenStop({bool keep = true}) async =>
      android ? await _channel.invokeMethod<String>('screenStop', {'keep': keep}) : null;

  static Future<double> screenLevel() async =>
      android ? (await _channel.invokeMethod<double>('screenLevel') ?? 0) : 0;

  static Future<bool> overlayAllowed() async =>
      android && (await _channel.invokeMethod<bool>('overlayAllowed') ?? false);

  static Future<void> overlayAsk() async {
    if (android) await _channel.invokeMethod('overlayAsk');
  }

  static Future<void> overlayShow({required int elapsed, required bool paused, required String source}) async {
    if (android) await _channel.invokeMethod('overlayShow', {'elapsed': elapsed, 'paused': paused, 'source': source});
  }

  static Future<void> overlayHide() async {
    if (android) await _channel.invokeMethod('overlayHide');
  }

  /// A system toast: visible even when the app is in the background.
  static Future<void> toast(String text) async {
    if (android) await _channel.invokeMethod('toast', {'text': text});
  }
}
