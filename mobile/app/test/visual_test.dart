// Renders the main screens to PNG files (test/goldens) with the real Roboto
// font, on a 390×844 phone, in light and dark. Sample data only.
import 'dart:io';

import 'package:appel_studio/capture.dart';
import 'package:appel_studio/home.dart';
import 'package:appel_studio/meeting.dart';
import 'package:appel_studio/recorder.dart';
import 'package:appel_studio/store.dart';
import 'package:appel_studio/theme.dart';
import 'package:flutter/painting.dart' show debugDisableShadows;
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:shared_preferences/shared_preferences.dart';

Future<void> _fonts() async {
  final cache = Platform.environment['FLUTTER_ROOT'] ??
      '${Platform.environment['LOCALAPPDATA']}/flutter';
  final dir = '$cache/bin/cache/artifacts/material_fonts';
  final roboto = FontLoader('Roboto');
  for (final w in ['regular', 'medium', 'bold', 'black']) {
    final f = File('$dir/roboto-$w.ttf');
    if (f.existsSync()) roboto.addFont(Future.value(ByteData.sublistView(f.readAsBytesSync())));
  }
  await roboto.load();
  final icons = FontLoader('MaterialIcons')
    ..addFont(Future.value(ByteData.sublistView(File('$dir/materialicons-regular.otf').readAsBytesSync())));
  await icons.load();
}

Map<String, List<Item>> _sample() {
  final now = DateTime.now();
  int ago(int minutes) => now.subtract(Duration(minutes: minutes)).millisecondsSinceEpoch;
  String day(int d) {
    final x = now.add(Duration(days: d));
    return '${x.year}-${x.month.toString().padLeft(2, '0')}-${x.day.toString().padLeft(2, '0')}';
  }

  return {
    'note': [
      Item(title: 'Point hebdomadaire', body: 'Valider le budget et confirmer la date de présentation avec Nadia.', updated: ago(12)),
      Item(title: 'Idées produit', body: 'Mode hors ligne, partage rapide, résumé automatique après chaque appel.', updated: ago(60 * 26)),
      Item(title: 'Courses du bureau', body: '', updated: ago(60 * 24 * 4)),
    ],
    'task': [
      Item(kind: 'task', title: 'Envoyer le devis', due: day(-1)),
      Item(kind: 'task', title: 'Vérifier les dates avec Karim', due: day(2)),
      Item(kind: 'task', title: 'Préparer la démonstration'),
      Item(kind: 'task', title: 'Écrire le brief', done: true, due: day(-3)),
    ],
    'meeting': [
      Item(kind: 'meeting', title: 'Écran · démonstration client', file: 'c.mp4', playable: true, duration: 312000, created: ago(15)),
      Item(kind: 'meeting', title: 'Réunion · 17/12 à 14h19', file: 'a.m4a', playable: true, duration: 754000, created: ago(40)),
      Item(kind: 'meeting', title: 'Lancement Atlas', file: 'b.m4a', playable: true, body: '[00:00] Bonjour à tous. Nadia doit envoyer le devis demain.', duration: 2840000, created: ago(60 * 24 * 2)),
    ],
    'trash': [Item(title: 'Ancien compte rendu', body: 'Version remplacée.', trash: true)],
  };
}

Future<void> _shot(WidgetTester t, String name, Widget home, {required bool dark}) async {
  await t.binding.setSurfaceSize(const Size(390, 844));
  // Real blurred shadows, as on a phone; the test framework turns them into hard bands.
  debugDisableShadows = false;
  t.view.devicePixelRatio = 2;
  t.view.physicalSize = const Size(780, 1688);
  await t.pumpWidget(MaterialApp(
    debugShowCheckedModeBanner: false,
    theme: studioTheme(Brightness.light),
    darkTheme: studioTheme(Brightness.dark),
    themeMode: dark ? ThemeMode.dark : ThemeMode.light,
    home: home,
  ));
  await t.pump(const Duration(milliseconds: 900));
  await expectLater(find.byType(MaterialApp), matchesGoldenFile('goldens/$name.png'));
  debugDisableShadows = true;
}

void main() {
  // Renders for review, rewritten on every run: the sample dates follow today.
  // A layout overflow or an exception still fails the test.
  autoUpdateGoldenFiles = true;
  setUpAll(() async {
    TestWidgetsFlutterBinding.ensureInitialized();
    SharedPreferences.setMockInitialValues({});
    await _fonts();
  });

  for (final dark in [false, true]) {
    final suffix = dark ? 'sombre' : 'clair';
    for (final (tab, name) in [(0, 'accueil'), (1, 'notes'), (2, 'taches'), (3, 'reunions'), (4, 'corbeille')]) {
      testWidgets('$name $suffix', (t) async {
        await _shot(t, '$name-$suffix', Home(seed: _sample(), tab: tab), dark: dark);
      });
    }
    testWidgets('capture $suffix', (t) async {
      Recorder.instance.demo(true);
      await _shot(t, 'capture-$suffix', Home(seed: _sample(), tab: 3), dark: dark);
      await t.tap(find.text('12:34'));
      for (var i = 0; i < 12; i++) {
        await t.pump(const Duration(milliseconds: 80));
      }
      await expectLater(find.byType(MaterialApp), matchesGoldenFile('goldens/capture-ouverte-$suffix.png'));
      Recorder.instance.demo(false);
    });
    testWidgets('capture ecran $suffix', (t) async {
      Recorder.instance.demo(true, screen: true);
      await _shot(t, 'capture-ecran-$suffix', Home(seed: _sample(), tab: 0), dark: dark);
      Recorder.instance.demo(false);
    });
    testWidgets('feuille $suffix', (t) async {
      debugScreenCapture = true;
      Recorder.instance.options.source = 'mic';
      await _shot(t, 'feuille-micro-$suffix', Home(seed: _sample(), tab: 1), dark: dark);
      await t.tap(find.text('Enregistrer'));
      for (var i = 0; i < 12; i++) {
        await t.pump(const Duration(milliseconds: 80));
      }
      await expectLater(find.byType(MaterialApp), matchesGoldenFile('goldens/feuille-micro-$suffix.png'));
      await t.tap(find.text('Écran').last);
      for (var i = 0; i < 8; i++) {
        await t.pump(const Duration(milliseconds: 80));
      }
      await expectLater(find.byType(MaterialApp), matchesGoldenFile('goldens/feuille-ecran-$suffix.png'));
      debugScreenCapture = false;
    });
    testWidgets('transcription $suffix', (t) async {
      const text = '[00:00] Bonjour à tous, on commence le point sur le lancement.\n'
          '[00:06] On a décidé de valider le budget de la campagne.\n'
          '[00:12] Nadia doit envoyer le devis au client demain.\n'
          '[00:19] خاصنا نصيفطو التقرير قبل الجمعة.\n'
          '[00:25] Merci à tous.';
      await _shot(t, 'reunion-transcrite-$suffix',
          MeetingPage(item: Item(kind: 'meeting', title: 'Lancement Atlas', body: text)), dark: dark);
      await _shot(t, 'reunion-a-transcrire-$suffix',
          MeetingPage(key: const ValueKey('vierge'), item: Item(kind: 'meeting', title: 'Réunion · 17/12 à 14h19')),
          dark: dark);
    });
    testWidgets('vide $suffix', (t) async {
      await _shot(t, 'vide-$suffix', Home(seed: const {}, tab: 1), dark: dark);
      await _shot(t, 'accueil-vide-$suffix', Home(key: const ValueKey('accueil'), seed: const {}, tab: 0), dark: dark);
    });
  }
}
