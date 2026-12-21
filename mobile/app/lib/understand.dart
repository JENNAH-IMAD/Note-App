/// What a sentence said to the assistant asks for, in French, English, Arabic
/// or Moroccan Darija (Arabic or Latin letters). The same word lists as the
/// voice orders of the PC; the phone adds notes, tasks and questions.
library;

sealed class Ask {
  const Ask();
}

class StartMeeting extends Ask {
  const StartMeeting({this.screen = false, this.title});
  final bool screen;
  final String? title;
}

/// pause, resume, marker, stop, save, cancel
class Control extends Ask {
  const Control(this.what, [this.text = '']);
  final String what;

  /// Label of a marker, or title given when stopping.
  final String text;
}

class NewNote extends Ask {
  const NewNote(this.body);
  final String body;
}

class NewTask extends Ask {
  const NewTask(this.title, this.due);
  final String title;

  /// yyyy-mm-dd, or empty.
  final String due;
}

/// today, late, tasks, last, notes, search, help
class Query extends Ask {
  const Query(this.what, [this.text = '']);
  final String what, text;
}

class Unknown extends Ask {
  const Unknown();
}

/// Lowercase, without accents nor Arabic short vowels; punctuation becomes spaces.
String plain(String text) {
  final out = StringBuffer();
  for (final r in text.toLowerCase().runes) {
    var c = String.fromCharCode(r);
    c = switch (c) {
      'à' || 'â' || 'ä' => 'a',
      'é' || 'è' || 'ê' || 'ë' => 'e',
      'î' || 'ï' => 'i',
      'ô' || 'ö' => 'o',
      'ù' || 'û' || 'ü' => 'u',
      'ç' => 'c',
      'أ' || 'إ' || 'آ' || 'ٱ' => 'ا',
      'ى' || 'ئ' => 'ي',
      'ة' => 'ه',
      'ؤ' => 'و',
      _ => c,
    };
    if ((r >= 0x64b && r <= 0x65f) || r == 0x670 || r == 0x640) continue;
    out.write(RegExp(r'[\p{L}\p{N}]', unicode: true).hasMatch(c) ? c : ' ');
  }
  return out.toString();
}

/// Language of the reply: the one of the sentence.
String replyLanguage(String text) {
  if (RegExp(r'[\u0600-\u06ff]').hasMatch(text)) return 'ar';
  final w = plain(text).split(RegExp(r'\s+')).toSet();
  const en = {'the', 'start', 'stop', 'meeting', 'new', 'what', 'my', 'pause', 'resume', 'cancel', 'save', 'task', 'tasks', 'today', 'last', 'search', 'help', 'with', 'screen', 'note', 'record'};
  const fr = {'la', 'le', 'une', 'reunion', 'lance', 'mes', 'taches', 'tache', 'arrete', 'annule', 'nouvelle', 'ecran', 'aujourd', 'hui', 'derniere', 'cherche', 'aide', 'avec', 'reprends', 'enregistre'};
  return w.intersection(en).length > w.intersection(fr).length ? 'en' : 'fr';
}

const _wake = [
  'noteai', 'note ai', 'note ia', 'note a i', 'note i a', 'hey note ai', 'ok note ai', 'dis note ai',
  // What Whisper often writes for « Note AI ».
  'notre ai', 'notre ia', 'notre a i',
  'نوت اي اي', 'نوت ايه اي', 'نوت ai',
  // The old name still works.
  'appel studio', 'apple studio', 'appelle studio', 'appeul studio', 'hey apple studio', 'ok appel studio',
  'ابل ستوديو', 'ابل استوديو', 'اپل ستوديو',
];

/// The sentence without « NoteAI » in front.
String withoutWake(String text) {
  final words = text.trim().split(RegExp(r'\s+'));
  for (var n = 4; n >= 1; n--) {
    if (words.length < n) continue;
    if (_wake.contains(plain(words.take(n).join(' ')).trim().replaceAll(RegExp(r'\s+'), ' '))) {
      return words.skip(n).join(' ').replaceFirst(RegExp(r'^[\s,.:;!،]+'), '');
    }
  }
  return text.trim();
}

bool _hit(List<String> words, List<String> list) => words.any((w) => list.any((k) =>
    k.endsWith('*') ? w.startsWith(k.substring(0, k.length - 1)) : w == k));

const _cancel = [
  'الغ', 'الغي', 'الغاء', 'لغي*', 'احذف*', 'حذف*', 'امسح*', 'مسح*', 'حيد*', 'annul*', 'supprim*', 'effac*', 'jett*', 'poubelle', 'detrui*',
  'cancel*', 'discard*', 'delete*', 'trash*', 'throw', 'lghi*', 'l8i*', 'mse7*', 'msah*', '7ayed*', 'hayed*',
];
// Darija « wagaf », « وقف » : a pause, as people say it.
const _pause = [
  'موقت*', 'شوي*', 'تسن*', 'بوز', 'وقف*', 'pause*', 'pose', 'poser', 'suspend*', 'hold', 'chwi*', 'chouia', 'chouiya', 'tsen*',
  'wqef*', 'wqf', 'wag*', 'weg*', 'wa9*', 'w9ef*',
];
const _resume = [
  'تابع*', 'استانف*', 'كمل*', 'زيد', 'واصل*', 'repren*', 'repris', 'continu*', 'relanc*', 'unpaus*', 'carry', 'resum*',
  'kemm*', 'kamm*', 'kmel*', 'kamel*', 'kaml*', 'zid',
];
const _marker = ['علام*', 'مارك*', 'repere*', 'marqu*', 'marker*', 'mark', 'bookmark*', '3alam*', 'alama', 'marki*'];
const _screen = ['شاش*', 'ايكران', 'اكران', 'لايكران', 'ecran*', 'screen*', 'chach*', 'ikran*'];
const _start = ['ابدا*', 'بدا*', 'بدي', 'ابدي', 'شعل*', 'طلق', 'لانسي*', 'lanc*', 'demarr*', 'commenc*', 'start*', 'begin*', 'bda*', 'ebda*', 'tle9*'];
const _stop = [
  'اوقف*', 'توقف*', 'حبس*', 'سالي*', 'صالي*', 'كفي', 'انهي*', 'انهاء', 'اختم*', 'arret*', 'stop*', 'termin*', 'fini*', 'fin', 'coupe*',
  'end', 'finish*', '7bes*', 'hbes*', 'sali*',
];
const _save = [
  'سجل*', 'احفظ*', 'حفظ*', 'سيفي*', 'enregistr*', 'sauvegard*', 'sauve', 'garde*', 'conserv*', 'save*', 'keep', 'sejjel*', 'sajjel*',
  'sjel*', 'sayvi*',
];
// « ne supprime pas », « don’t delete it », « ma tmse7ch » : never a deletion.
const _not = ['pas', 'not', 'dont', 'don', 'never', 'jamais', 'لا', 'ماشي', 'machi'];
const _note = ['ملاحظ*', 'نوط*', 'note*', 'nouta*', 'noute*'];
// Not « rappel* »: « note : rappeler Karim » is a note.
const _task = ['tache*', 'task*', 'todo', 'مهم*', 'مهمه', 'مهام', 'tache', 'mouhim*'];
const _meeting = ['اجتماع*', 'ريونيون*', 'reunion*', 'meeting*', 'call', 'appel'];
const _new = ['nouvel*', 'nouveau*', 'new', 'جديد*', 'jdid*', 'cree*', 'creer', 'create', 'ajout*', 'add', 'زيد', 'دير', 'dir'];
const _naming = ['appelle*', 'nomm*', 'intitul*', 'titre', 'named', 'name', 'call', 'title*', 'سمي*', 'سميه*', 'smi*', 'semmi*', 'sammi*'];
const _today = ['aujourd', 'today', 'اليوم', 'lyoum', 'lyom', 'lyouma'];
const _late = ['retard*', 'late', 'overdue', 'متاخر*', 'تعطل*', 'm3atel*', 'retard'];
const _last = ['dernier*', 'last', 'recent*', 'اخر', 'لخر', 'lekher', 'akhir*', 'resum*', 'summar*', 'لخص*', 'ملخص*'];
const _search = ['cherch*', 'trouv*', 'search*', 'find', 'ابحث*', 'قلب*', '9elleb*', 'qalleb*'];
const _help = ['aide', 'help', 'commandes', 'commands', 'مساعد*', 'عاوني*', 'aweni*', '3aweni*', 'que', 'quoi'];
const _question = ['quoi', 'quel*', 'combien', 'what', 'which', 'how', 'chno', 'chnou', 'achno', 'شنو', 'اشنو', 'شحال', 'ما', 'ماذا', 'كم', 'mes', 'my', 'ديالي'];

/// Words that only place a date or join it to the rest.
const _dateWords = {
  'aujourd', 'hui', 'today', 'اليوم', 'lyoum', 'demain', 'tomorrow', 'غدا', 'غدوا', 'ghda', 'ghedda', 'gheda',
  'apres', 'after', 'بعد', 'pour', 'avant', 'le', 'for', 'by', 'on', 'قبل', 'نهار', 'nhar', 'ce', 'this',
};

const _weekdays = {
  'lundi': 1, 'monday': 1, 'الاثنين': 1, 'الاتنين': 1, 'tnin': 1, 'letnin': 1,
  'mardi': 2, 'tuesday': 2, 'الثلاثاء': 2, 'التلات': 2, 'tlat': 2, 'tlata': 2,
  'mercredi': 3, 'wednesday': 3, 'الاربعاء': 3, 'لاربع': 3, 'larb3': 3, 'arb3a': 3,
  'jeudi': 4, 'thursday': 4, 'الخميس': 4, 'lkhmis': 4, 'khmis': 4,
  'vendredi': 5, 'friday': 5, 'الجمعه': 5, 'jem3a': 5, 'jom3a': 5, 'ljem3a': 5,
  'samedi': 6, 'saturday': 6, 'السبت': 6, 'sebt': 6, 'ssebt': 6,
  'dimanche': 7, 'sunday': 7, 'الاحد': 7, 'lhed': 7, 'l7ed': 7,
};

String _iso(DateTime d) =>
    '${d.year}-${d.month.toString().padLeft(2, '0')}-${d.day.toString().padLeft(2, '0')}';

/// The day a sentence names, from [now]: aujourd'hui, demain, après-demain, a weekday.
String dueIn(String text, DateTime now) {
  final w = plain(text).split(RegExp(r'\s+')).where((x) => x.isNotEmpty).toList();
  final day = DateTime(now.year, now.month, now.day);
  for (var i = 0; i < w.length; i++) {
    final x = w[i];
    final after = i > 0 && (w[i - 1] == 'apres' || w[i - 1] == 'بعد' || w[i - 1] == 'after' || w[i - 1] == 'ba3d');
    if (['demain', 'tomorrow', 'غدا', 'غدوا', 'ghda', 'ghedda', 'gheda'].contains(x)) {
      return _iso(day.add(Duration(days: after ? 2 : 1)));
    }
    if (_today.contains(x)) return _iso(day);
    final wd = _weekdays[x];
    if (wd != null) {
      var ahead = (wd - day.weekday) % 7;
      if (ahead == 0) ahead = 7;
      return _iso(day.add(Duration(days: ahead)));
    }
  }
  return '';
}

/// The original words, each with its plain form.
List<(String, String)> _tokens(String text) => [
      for (final o in text.trim().split(RegExp(r'\s+')))
        if (o.isNotEmpty) (o, plain(o).trim()),
    ];

/// What follows the first word of [list], in the original letters.
String _after(String text, List<String> list) {
  final t = _tokens(text);
  final colon = text.indexOf(RegExp(r'[:：]'));
  if (colon >= 0 && colon < text.length - 1) return text.substring(colon + 1).trim();
  for (var i = 0; i < t.length; i++) {
    final parts = t[i].$2.split(' ');
    if (_hit(parts, list)) {
      return t.skip(i + 1).map((x) => x.$1).join(' ').replaceFirst(RegExp(r'^[\s,.:;!،]+'), '').trim();
    }
  }
  return '';
}

/// [text] without the date at its end: « envoyer le devis demain » → « envoyer le devis ».
String _undated(String text) {
  final t = _tokens(text);
  bool dated(String p) => p.split(' ').every((w) => _dateWords.contains(w) || _weekdays.containsKey(w));
  while (t.isNotEmpty && dated(t.last.$2)) {
    t.removeLast();
  }
  return t.map((x) => x.$1).join(' ').replaceAll(RegExp(r'[\s,.;:]+$'), '').trim();
}

/// A title said after « appelle-la », « call it »: without the pronoun.
String _title(String text) =>
    _capital(text.replaceFirst(RegExp(r'^(?:it|la|le|her|him|ha|ه|ها)\s+', caseSensitive: false), '').trim());

String _capital(String s) => s.isEmpty ? s : s[0].toUpperCase() + s.substring(1);

/// The request in [said], « NoteAI » or not in front.
Ask understand(String said, {DateTime? now}) {
  final text = withoutWake(said);
  final words = <String>[];
  for (final w in plain(text).split(RegExp(r'\s+')).where((w) => w.isNotEmpty)) {
    words.add(w);
    var rest = w;
    if (rest.startsWith('و') && rest.length > 3) words.add(rest = rest.substring(1));
    if (rest.startsWith('ال') && rest.length > 2) words.add(rest.substring(2));
  }
  if (words.isEmpty) return const Unknown();
  bool any(List<String> l) => _hit(words, l);
  final first = words.take(3).toList();

  // Dictation first: « note : … », « tâche : … » keep every word.
  // « mes tâches aujourd’hui », « quelles tâches… » are questions, not tasks.
  if ((_hit(first, _task) || (any(_task) && any(_new))) && !any(_question)) {
    final body = _after(text, _task);
    final title = _undated(body);
    if (title.isNotEmpty) return NewTask(_capital(title), dueIn(body, now ?? DateTime.now()));
    if (body.isEmpty) return const NewTask('', '');
  }
  if (_hit(first, _note) || (any(_note) && any(_new))) {
    final body = _after(text, _note);
    if (!any(_question) || body.isNotEmpty) return NewNote(_capital(body));
  }

  // Questions on the library.
  if (any(_search)) return Query('search', _after(text, _search));
  if ((any(_task) || any(_question)) && any(_late)) return const Query('late');
  if ((any(_task) || any(_question)) && any(_today)) return const Query('today');
  // « résume la dernière réunion » is a summary; « resume the meeting » goes on recording.
  final goesOn = any(['the', 'recording', 'it']) && !any(['last', 'summar*']);
  if (!goesOn && any(_last) && (any(_meeting) || any(['resum*', 'summar*', 'لخص*', 'ملخص*']))) return const Query('last');
  if (any(_task) && any(_question)) return const Query('tasks');
  if (any(_note) && any(_question)) return const Query('notes');
  if (any(_help) && words.length <= 4) return const Query('help');

  // Orders, as on the PC. A sentence naming most of them is a prompt echo.
  final found = [_cancel, _pause, _resume, _marker, _screen, _start, _stop, _save].map(any).toList();
  if (found.where((f) => f).length >= 4) return const Unknown();
  final [cancelSaid, pause, resume, marker, screenSaid, start, stop, save] = found;
  final denied = any(_not) ||
      words.any((w) => (w.startsWith('ما') && w.endsWith('ش') && w.length > 4) || (w.startsWith('ma') && w.endsWith('ch') && w.length > 5));
  final cancel = cancelSaid && !denied;
  // « lance une réunion avec capture » : the capture of the screen.
  final screen = screenSaid || [for (var i = 0; i + 1 < words.length; i++) '${words[i]} ${words[i + 1]}'].contains('avec capture');
  // « arrête la pause », « fin de la pause », « end the pause » : it goes on.
  String at(int i) => i < words.length ? words[i] : '';
  final pauseEnds = pause &&
      !cancel &&
      [
        for (var i = 0; i < words.length; i++)
          ['fin', 'end', 'enleve', 'arrete', 'stop', 'termine'].contains(words[i]) &&
              (at(i + 1) == 'pause' || (['la', 'de', 'the'].contains(at(i + 1)) && at(i + 2) == 'pause') ||
                  (at(i + 1) == 'de' && at(i + 2) == 'la' && at(i + 3) == 'pause'))
      ].any((x) => x);
  if (pauseEnds) return const Control('resume');
  // « record the meeting » starts one; « enregistre une réunion » is a new one.
  final record = any(['record*']);
  final fresh = save && any(_meeting) && any(['une', 'un', 'nouvelle', 'nouveau']);
  if (cancel) return const Control('cancel');
  if (pause) return const Control('pause');
  if (resume) return const Control('resume');
  if (marker) return Control('marker', _capital(_after(text, _marker)));
  if (start || fresh || screen && !stop || (any(_new) && any(_meeting) && !stop && !save) || (record && !stop && !save)) {
    // « lance la réunion Point hebdo » : the words after « réunion » name it.
    final after = _after(text, _meeting);
    final name = _tokens(after)
        .where((t) => !_hit(t.$2.split(' '), [
              ..._screen, 'avec', 'with', 'مع', 'm3a', 'l', 'la', 'le', 'de', 'du', 'the', 'a', 'une', 'un',
              'vocal*', 'audio', 'voice', 'micro*', 'صوت*', 'sawt*', 'seulement', 'only', 'juste', 'just', 'غير', 'ghir',
            ]))
        .map((t) => t.$1)
        .join(' ')
        .trim();
    return StartMeeting(screen: screen, title: name.isEmpty ? null : _capital(name));
  }
  // « arrête et appelle-la Point hebdo » : the meeting is saved under that title.
  final named = _title(_after(text, _naming));
  if (stop || (words.contains('انه') && any(_meeting))) return Control('stop', named);
  if (save) return Control('save', named);
  if (any(_note)) return const NewNote('');
  return const Unknown();
}
