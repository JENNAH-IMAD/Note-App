import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:just_audio/just_audio.dart';
import 'package:shared_preferences/shared_preferences.dart';

class UiSounds {
  static final enabled = ValueNotifier(true);
  static final duringCapture = ValueNotifier(false);
  static bool capturing = false;
  static AudioPlayer? _player;
  // Each new sound replaces the one playing: a tap right after an action is never lost.
  static int _turn = 0;
  static Future<SharedPreferences>? _preferences;

  static Future<void> load() async {
    if (_preferences != null) {
      await _preferences;
      return;
    }
    _preferences = SharedPreferences.getInstance();
    enabled.value = (await _preferences!).getBool('ui.sounds') ?? true;
    duringCapture.value = (await _preferences!).getBool('ui.captureSounds') ?? false;
  }

  static Future<void> setEnabled(bool value) async {
    await load();
    enabled.value = value;
    if (!value) await _player?.stop();
    await (await _preferences!).setBool('ui.sounds', value);
  }

  static void fire(String id) => unawaited(play(id));
  static void control(String id) => unawaited(play(id, control: true));

  static Future<void> setDuringCapture(bool value) async {
    await load();
    duringCapture.value = value;
    if (!value && capturing) await _player?.stop();
    await (await _preferences!).setBool('ui.captureSounds', value);
  }

  static Future<void> play(String id, {bool control = false}) async {
    bool canPlay() => enabled.value && (!capturing || (control && duringCapture.value));
    final turn = ++_turn;
    try {
      await load();
      if (!canPlay() || turn != _turn) return;
      final player = _player ??= AudioPlayer();
      await player.setAsset('assets/sounds/$id.wav').timeout(const Duration(seconds: 1));
      if (!canPlay() || turn != _turn) return;
      // The longest sound lasts 1.5 s; the limit only guards against a stuck device.
      await player.play().timeout(const Duration(seconds: 3), onTimeout: player.stop);
    } catch (_) {
      // A missing output device must never block the action itself.
      if (turn == _turn) {
        try {
          await _player?.stop();
        } catch (_) {}
      }
    }
  }

  static Future<void> beforeCapture() async {
    try {
      await _player?.stop();
    } catch (_) {}
    await play('04-reunion-demarrer');
    capturing = true;
  }
}
