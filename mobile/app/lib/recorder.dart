import 'dart:async';
import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:flutter_foreground_task/flutter_foreground_task.dart';
import 'package:just_audio/just_audio.dart';
import 'sounds.dart';
import 'package:path/path.dart' as path;
import 'package:record/record.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'native.dart';
import 'store.dart';

/// Runs in the service isolate: only forwards the notification buttons.
@pragma('vm:entry-point')
void startCallback() => FlutterForegroundTask.setTaskHandler(_Buttons());

class _Buttons extends TaskHandler {
  @override
  Future<void> onStart(DateTime timestamp, TaskStarter starter) async {}
  @override
  void onRepeatEvent(DateTime timestamp) {}
  @override
  Future<void> onDestroy(DateTime timestamp, bool isTimeout) async {}
  @override
  void onNotificationButtonPressed(String id) => FlutterForegroundTask.sendDataToMain({'button': id});
  @override
  void onNotificationPressed() => FlutterForegroundTask.launchApp();
}

/// Choices of the capture sheet, kept between launches.
class CaptureOptions {
  /// 'mic' or 'screen'.
  String source = 'mic';

  /// The microphone with the screen.
  bool mic = true;

  /// 3-2-1 before a microphone capture, as on the PC.
  bool countdown = true;

  /// The floating island over the other apps during a capture (Android).
  bool bubble = true;

  Future<void> load() async {
    final p = await SharedPreferences.getInstance();
    source = p.getString('capture.source') ?? source;
    mic = p.getBool('capture.mic') ?? mic;
    countdown = p.getBool('capture.countdown') ?? countdown;
    bubble = p.getBool('capture.bubble') ?? bubble;
  }

  Future<void> save() async {
    final p = await SharedPreferences.getInstance();
    await p.setString('capture.source', source);
    await p.setBool('capture.mic', mic);
    await p.setBool('capture.countdown', countdown);
    await p.setBool('capture.bubble', bubble);
  }
}

/// One capture at a time, like the Studio of the PC: the microphone in AAC
/// (.m4a), or the screen with the microphone in MP4 (Android). A foreground
/// service keeps it running with the screen off or in another app, where the
/// floating island stays within reach.
class Recorder extends ChangeNotifier {
  Recorder._();
  static final instance = Recorder._();

  // Created on first use: the visual tests never touch the microphone.
  late final _mic = AudioRecorder();
  final options = CaptureOptions();
  bool running = false, paused = false;

  /// The capture in progress records the screen.
  bool screen = false;
  String? error;

  /// Increments each time a capture is saved.
  int saved = 0;
  final levels = List<double>.filled(9, 0);
  DateTime? _start, _pausedAt;
  Duration _pausedTotal = Duration.zero;
  StreamSubscription<Amplitude>? _amplitude;
  Timer? _tick, _screenLevel;
  String? _path;
  String _title = '';
  bool _background = false;
  final _marks = <(int, String)>[];

  /// Markers of the capture in progress.
  int get markCount => _marks.length;

  /// Marks the moment, with an optional label (said to the assistant).
  void mark([String label = '']) {
    if (!running) return;
    _marks.add((elapsed, label.trim().isEmpty ? 'Repère ${_marks.length + 1}' : label.trim()));
    UiSounds.control('08-reunion-repere');
    HapticFeedback.selectionClick();
    notifyListeners();
  }

  int get elapsed {
    final start = _start;
    if (!running || start == null) return 0;
    final now = paused ? (_pausedAt ?? DateTime.now()) : DateTime.now();
    return (now.difference(start) - _pausedTotal).inMilliseconds;
  }

  String get source => screen ? (options.mic ? 'Écran + micro' : 'Écran') : 'Micro';

  static Future<void> init() async {
    FlutterForegroundTask.initCommunicationPort();
    FlutterForegroundTask.init(
      androidNotificationOptions: AndroidNotificationOptions(
        channelId: 'capture',
        channelName: 'Capture en cours',
        channelDescription: 'Affichée pendant un enregistrement.',
        onlyAlertOnce: true,
        showWhen: true,
      ),
      iosNotificationOptions: const IOSNotificationOptions(showNotification: false),
      foregroundTaskOptions: ForegroundTaskOptions(
        eventAction: ForegroundTaskEventAction.nothing(),
        allowWakeLock: true,
        autoRunOnBoot: false,
      ),
    );
    FlutterForegroundTask.addTaskDataCallback((data) {
      if (data is Map) instance._event('${data['button']}');
    });
    Native.listen(instance._event);
    await instance.options.load();
  }

  /// Buttons of the notification and of the floating island.
  void _event(String event) {
    switch (event) {
      case 'pause':
        togglePause();
      case 'stop':
        final before = saved;
        stop().then((_) => Native.toast(saved > before ? 'Capture enregistrée dans NoteAI' : 'Capture arrêtée'));
      case 'ended':
        // Screen sharing stopped from the status bar: keep what was recorded.
        stop();
    }
  }

  /// The app left or came back to the screen: the floating island follows.
  void background(bool away) {
    _background = away;
    _bubble();
  }

  void _bubble() {
    if (running && _background && options.bubble) {
      Native.overlayShow(elapsed: elapsed, paused: paused, source: source);
    } else {
      Native.overlayHide();
    }
  }

  List<NotificationButton> get _buttons => [
        NotificationButton(id: 'pause', text: paused ? 'Reprendre' : 'Pause'),
        const NotificationButton(id: 'stop', text: 'Arrêter et enregistrer'),
      ];

  static String _two(int v) => v.toString().padLeft(2, '0');

  /// Starts a capture of the microphone, or of the screen when [screen].
  /// [title] names the meeting (said to the assistant); else the date.
  Future<void> start({bool screen = false, String? title}) async {
    if (running) return;
    final withMic = !screen || options.mic;
    if (withMic && !await _mic.hasPermission()) {
      _fail('Autorise le micro dans les réglages du téléphone pour enregistrer.');
      return;
    }
    final now = DateTime.now();
    final when = '${_two(now.day)}/${_two(now.month)} à ${_two(now.hour)}h${_two(now.minute)}';
    _title = title?.trim().isNotEmpty == true ? title!.trim() : (screen ? 'Écran · $when' : 'Réunion · $when');
    final stamp = '${now.year}${_two(now.month)}${_two(now.day)}-${_two(now.hour)}${_two(now.minute)}${_two(now.second)}';
    _path = path.join(Store.instance.recordings.path, '$stamp.${screen ? 'mp4' : 'm4a'}');
    try {
      if (Platform.isAndroid &&
          await FlutterForegroundTask.checkNotificationPermission() != NotificationPermission.granted) {
        await FlutterForegroundTask.requestNotificationPermission();
      }
      await UiSounds.beforeCapture();
      if (screen) {
        if (!await Native.screenStart(_path!, _title, mic: options.mic)) {
          UiSounds.capturing = false;
          _fail('Capture de l’écran annulée.');
          return;
        }
      } else {
        if (Platform.isAndroid) {
          await FlutterForegroundTask.startService(
            serviceTypes: [ForegroundServiceTypes.microphone],
            notificationTitle: 'NoteAI enregistre',
            notificationText: _title,
            notificationButtons: _buttons,
            callback: startCallback,
          );
        }
        await _mic.start(
          const RecordConfig(encoder: AudioEncoder.aacLc, bitRate: 96000, sampleRate: 44100, numChannels: 1),
          path: _path!,
        );
      }
    } catch (e) {
      UiSounds.capturing = false;
      await _service(false);
      _fail(screen ? 'Capture de l’écran impossible : $e' : 'Micro indisponible : $e');
      return;
    }
    this.screen = screen;
    running = true;
    paused = false;
    _start = DateTime.now();
    _pausedTotal = Duration.zero;
    _marks.clear();
    HapticFeedback.mediumImpact();
    if (screen) {
      _screenLevel = Timer.periodic(const Duration(milliseconds: 120), (_) async {
        _level(await Native.screenLevel());
      });
    } else {
      _amplitude = _mic.onAmplitudeChanged(const Duration(milliseconds: 110)).listen((a) {
        _level(((a.current + 48) / 48).clamp(0.0, 1.0));
      });
    }
    _tick = Timer.periodic(const Duration(milliseconds: 500), (_) => notifyListeners());
    _bubble();
    notifyListeners();
  }

  void _level(double v) {
    levels
      ..removeAt(0)
      ..add(paused ? 0 : v);
    notifyListeners();
  }

  Future<void> togglePause() async {
    if (!running) return;
    final pausing = !paused;
    try {
      if (screen) {
        if (!await Native.screenPause(pausing)) throw StateError('pause');
      } else if (pausing) {
        await _mic.pause();
      } else {
        await _mic.resume();
      }
      if (pausing) {
        _pausedAt = DateTime.now();
        levels.fillRange(0, levels.length, 0);
      } else {
        _pausedTotal += DateTime.now().difference(_pausedAt!);
      }
      paused = pausing;
      UiSounds.control(pausing ? '06-reunion-pause' : '07-reunion-reprendre');
    } catch (_) {
      _fail('Pause impossible sur ce téléphone.');
    }
    if (Platform.isAndroid && !screen) {
      await FlutterForegroundTask.updateService(
        notificationTitle: paused ? 'Capture en pause' : 'NoteAI enregistre',
        notificationText: _title,
        notificationButtons: _buttons,
      );
    }
    HapticFeedback.selectionClick();
    _bubble();
    notifyListeners();
  }

  /// Ends the capture; [keep] false throws the recording away. [title]
  /// renames the meeting as it is saved (« arrête et appelle-la … »).
  Future<void> stop({bool keep = true, String? title}) async {
    if (!running) return;
    if (title != null && title.trim().isNotEmpty) _title = title.trim();
    final duration = elapsed;
    running = false;
    paused = false;
    _bubble();
    await _amplitude?.cancel();
    _screenLevel?.cancel();
    _tick?.cancel();
    String? out;
    try {
      if (screen) {
        out = await Native.screenStop(keep: keep);
      } else if (keep) {
        out = await _mic.stop();
      } else {
        await _mic.cancel();
      }
    } catch (_) {}
    await _service(false);
    UiSounds.capturing = false;
    final file = File(out ?? _path ?? '');
    if (keep && out != null && await file.exists() && await file.length() > 0) {
      await Store.instance.save(Item(
        kind: 'meeting',
        title: _title,
        file: path.basename(file.path),
        duration: duration,
        playable: true,
        marks: _marks.map((m) => '${m.$1}|${m.$2.replaceAll('\n', ' ')}').join('\n'),
      ));
      saved++;
      UiSounds.fire('05-reunion-arreter');
    } else {
      if (await file.exists()) await file.delete();
      if (!keep) UiSounds.fire('22-capture-supprimee');
      if (keep) error = 'Capture trop courte : rien n’a été enregistré.';
    }
    HapticFeedback.mediumImpact();
    levels.fillRange(0, levels.length, 0);
    notifyListeners();
  }

  Future<void> _service(bool on) async {
    if (!on && Platform.isAndroid && await FlutterForegroundTask.isRunningService) {
      await FlutterForegroundTask.stopService();
    }
  }

  /// A capture in progress without the microphone, for the visual tests.
  @visibleForTesting
  void demo(bool on, {bool screen = false}) {
    running = on;
    paused = false;
    this.screen = screen;
    _start = DateTime.now().subtract(const Duration(minutes: 12, seconds: 34));
    _pausedTotal = Duration.zero;
    for (var i = 0; i < levels.length; i++) {
      levels[i] = on ? [0.3, 0.6, 0.9, 0.5, 0.75, 0.4, 0.85, 0.55, 0.35][i % 9] : 0;
    }
    notifyListeners();
  }

  void _fail(String message) {
    error = message;
    notifyListeners();
  }

  /// Length of a file, in milliseconds (0 when unknown or unreadable).
  static Future<int> durationOf(File file) async {
    final player = AudioPlayer();
    try {
      return (await player.setFilePath(file.path))?.inMilliseconds ?? 0;
    } catch (_) {
      return 0;
    } finally {
      await player.dispose();
    }
  }

  /// Captures cut short (app closed from the task list, phone switched off)
  /// whose file is readable come back in the library; returns how many.
  static Future<int> recover() async {
    final store = Store.instance;
    final known = await store.files();
    var found = 0;
    await for (final entry in store.recordings.list()) {
      if (entry is! File || known.contains(path.basename(entry.path))) continue;
      if (await entry.length() < 1024) continue;
      final duration = await durationOf(entry);
      if (duration <= 0) continue;
      final at = await entry.lastModified();
      final video = entry.path.toLowerCase().endsWith('.mp4');
      await store.save(Item(
        kind: 'meeting',
        title: '${video ? 'Écran' : 'Réunion'} récupérée · ${_two(at.day)}/${_two(at.month)} à ${_two(at.hour)}h${_two(at.minute)}',
        file: path.basename(entry.path),
        duration: duration,
        playable: true,
        created: at.millisecondsSinceEpoch,
      ));
      found++;
    }
    return found;
  }
}
