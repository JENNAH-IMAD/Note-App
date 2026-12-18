import 'package:flutter/services.dart';
import 'package:flutter_foreground_task/flutter_foreground_task.dart';
import 'package:flutter_localizations/flutter_localizations.dart' show GlobalWidgetsLocalizations;
import 'package:material_ui/material_ui.dart';

import 'home.dart';
import 'recorder.dart';
import 'store.dart';
import 'theme.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await Store.instance.open();
  await Recorder.init();
  // A capture cut short last time comes back in Réunions.
  try {
    await Recorder.recover();
  } catch (_) {}
  SystemChrome.setEnabledSystemUIMode(SystemUiMode.edgeToEdge);
  runApp(const AppelStudio());
}

class AppelStudio extends StatelessWidget {
  const AppelStudio({super.key});

  @override
  Widget build(BuildContext context) => WithForegroundTask(
        child: MaterialApp(
          title: 'Appel Studio',
          debugShowCheckedModeBanner: false,
          theme: studioTheme(Brightness.light),
          darkTheme: studioTheme(Brightness.dark),
          themeMode: ThemeMode.system,
          locale: const Locale('fr'),
          supportedLocales: const [Locale('fr'), Locale('en'), Locale('ar')],
          localizationsDelegates: const [
            GlobalMaterialLocalizations.delegate,
            GlobalWidgetsLocalizations.delegate,
          ],
          home: const Home(),
        ),
      );
}
