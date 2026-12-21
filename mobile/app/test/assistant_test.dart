import 'package:appel_studio/store.dart';
import 'package:appel_studio/understand.dart';
import 'package:flutter_test/flutter_test.dart';

// Thursday 18 December 2026: « demain » is the 19th, « lundi » the 21st.
final now = DateTime(2026, 12, 18, 10);

void main() {
  test('meetings: voice, screen, named, in four languages', () {
    expect(understand('Appel Studio, lance une réunion', now: now), isA<StartMeeting>().having((s) => s.screen, 'screen', false));
    expect(understand('Appel Studio, lance une réunion avec l’écran', now: now),
        isA<StartMeeting>().having((s) => s.screen, 'screen', true).having((s) => s.title, 'title', isNull));
    expect(understand('lance la réunion Point hebdo', now: now), isA<StartMeeting>().having((s) => s.title, 'title', 'Point hebdo'));
    expect(understand('Apple Studio, start a meeting', now: now), isA<StartMeeting>());
    expect(understand('آبل ستوديو، بدا الاجتماع', now: now), isA<StartMeeting>());
    expect(understand('NoteAI, lance une réunion', now: now), isA<StartMeeting>());
    expect(understand('Note AI, start a meeting', now: now), isA<StartMeeting>());
    expect(understand('Note IA, arrête la réunion', now: now), isA<Control>().having((c) => c.what, 'what', 'stop'));
    expect(understand('نوت إي آي، بدا الاجتماع', now: now), isA<StartMeeting>());
    expect(withoutWake('Note AI, quelle est la capitale du Maroc ?'), 'quelle est la capitale du Maroc ?');
    expect(understand('bda reunion m3a l ikran', now: now), isA<StartMeeting>().having((s) => s.screen, 'screen', true));
  });

  test('controls: pause, resume, marker with label, stop with dictated title, cancel', () {
    expect(understand('mets en pause', now: now), isA<Control>().having((c) => c.what, 'what', 'pause'));
    expect(understand('reprends', now: now), isA<Control>().having((c) => c.what, 'what', 'resume'));
    expect(understand('وقف شوية', now: now), isA<Control>().having((c) => c.what, 'what', 'pause'));
    expect(understand('kemmel', now: now), isA<Control>().having((c) => c.what, 'what', 'resume'));
    expect(understand('ajoute un repère : le client est d’accord', now: now),
        isA<Control>().having((c) => c.what, 'what', 'marker').having((c) => c.text, 'text', 'Le client est d’accord'));
    expect(understand('add a marker', now: now), isA<Control>().having((c) => c.text, 'text', ''));
    expect(understand('arrête et appelle-la Point hebdo', now: now),
        isA<Control>().having((c) => c.what, 'what', 'stop').having((c) => c.text, 'text', 'Point hebdo'));
    expect(understand('stop the meeting and call it Weekly sync', now: now),
        isA<Control>().having((c) => c.what, 'what', 'stop').having((c) => c.text, 'text', 'Weekly sync'));
    expect(understand('سالي الاجتماع', now: now), isA<Control>().having((c) => c.what, 'what', 'stop'));
    expect(understand('annule la réunion', now: now), isA<Control>().having((c) => c.what, 'what', 'cancel'));
    expect(understand('lghi', now: now), isA<Control>().having((c) => c.what, 'what', 'cancel'));
  });

  test('the words people use, in French, English and Darija', () {
    String? what(String said) => switch (understand(said, now: now)) {
          StartMeeting() => 'start',
          Control(:final what) => what,
          _ => null,
        };
    const cases = {
      'Notre AI, lance une réunion': 'start',
      'Note AI, pose réunion': 'pause',
      'Notre AI, enregistre la réunion': 'save',
      'Notre AI, annule la réunion': 'cancel',
      'Note AI, reprendre la réunion': 'resume',
      'Notre AI, stop the meeting': 'stop',
      'Note AI, start the meeting': 'start',
      'Note AI, pause the meeting': 'pause',
      'Note AI, save the meeting': 'save',
      'Note AI, resume the meeting': 'resume',
      'Note AI, cancel the meeting': 'cancel',
      'Note AI bda meeting': 'start',
      'Note AI bda la réunion': 'start',
      'Note AI wagaf meeting': 'pause',
      'Note AI wagef la réunion': 'pause',
      'Note AI save meeting': 'save',
      'Note AI enregistrée la réunion': 'save',
      'Note AI msah meeting': 'cancel',
      'Note AI kamel la réunion': 'resume',
      'وقف الريونيون': 'pause',
      'Supprime-la': 'cancel',
      'Mets l’enregistrement en pause': 'pause',
      'Enregistre-la': 'save',
      'Ne supprime pas, enregistre-la': 'save',
      'Fin de la pause': 'resume',
      'Stoppe l’enregistrement': 'stop',
      'Delete the recording': 'cancel',
      'Record the meeting': 'start',
      'Enregistre une réunion': 'start',
    };
    for (final e in cases.entries) {
      expect(what(e.key), e.value, reason: e.key);
    }
    expect(understand('Ne supprime pas la réunion', now: now), isA<Unknown>());
  });

  test('dictated notes and tasks, with their day', () {
    expect(understand('note : rappeler Karim pour le devis', now: now),
        isA<NewNote>().having((n) => n.body, 'body', 'Rappeler Karim pour le devis'));
    expect(understand('nouvelle note', now: now), isA<NewNote>().having((n) => n.body, 'body', ''));
    expect(understand('tâche : envoyer le devis demain', now: now),
        isA<NewTask>().having((t) => t.title, 'title', 'Envoyer le devis').having((t) => t.due, 'due', '2026-12-19'));
    expect(understand('task: send the quote on Monday', now: now),
        isA<NewTask>().having((t) => t.title, 'title', 'Send the quote').having((t) => t.due, 'due', '2026-12-21'));
    expect(understand('مهمة: نصيفط التقرير غدا', now: now), isA<NewTask>().having((t) => t.due, 'due', '2026-12-19'));
    expect(dueIn('après-demain', now), '2026-12-20');
    expect(dueIn('vendredi', now), '2026-12-25');
    expect(dueIn('rien', now), '');
  });

  test('local questions', () {
    expect(understand('mes tâches aujourd’hui', now: now), isA<Query>().having((q) => q.what, 'what', 'today'));
    expect(understand('quelles tâches sont en retard ?', now: now), isA<Query>().having((q) => q.what, 'what', 'late'));
    expect(understand('résume la dernière réunion', now: now), isA<Query>().having((q) => q.what, 'what', 'last'));
    expect(understand('cherche devis', now: now), isA<Query>().having((q) => q.text, 'text', 'devis'));
    expect(understand('aide', now: now), isA<Query>().having((q) => q.what, 'what', 'help'));
    expect(understand('شنو المهام ديال اليوم', now: now), isA<Query>().having((q) => q.what, 'what', 'today'));
  });

  test('ordinary speech triggers nothing', () {
    expect(understand('Bonjour à tous, il fait beau', now: now), isA<Unknown>());
    expect(understand('', now: now), isA<Unknown>());
    // Whisper repeating its hint names every order: not an order.
    expect(understand('lance pause reprends repère arrête enregistre annule', now: now), isA<Unknown>());
  });

  test('reply language follows the sentence', () {
    expect(replyLanguage('lance une réunion'), 'fr');
    expect(replyLanguage('start the meeting'), 'en');
    expect(replyLanguage('بدا الاجتماع'), 'ar');
  });

  test('markers survive the database row', () {
    final i = Item(kind: 'meeting', marks: '65000|Client d’accord\n120000|Budget');
    final back = Item.fromRow(i.toRow());
    expect(back.markers, [(65000, 'Client d’accord'), (120000, 'Budget')]);
    expect(Item(kind: 'meeting').markers, isEmpty);
  });
}
