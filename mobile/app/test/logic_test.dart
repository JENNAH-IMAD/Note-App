import 'package:appel_studio/store.dart';
import 'package:appel_studio/transcribe.dart';
import 'package:appel_studio/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('clock', () {
    expect(clock(0), '00:00');
    expect(clock(754000), '12:34');
    expect(clock(3723000), '1:02:03');
    expect(clock(-5), '00:00');
  });

  test('database row roundtrip', () {
    final i = Item(kind: 'task', title: 'Envoyer le devis', due: '2026-12-18', done: true);
    final back = Item.fromRow(i.toRow());
    expect(back.id, i.id);
    expect(back.title, 'Envoyer le devis');
    expect(back.done, isTrue);
  });

  test('a meeting with text is transcribed, a note never', () {
    expect(Item(kind: 'meeting', body: '[00:00] Bonjour').transcribed, isTrue);
    expect(Item(kind: 'meeting', body: '  ').transcribed, isFalse);
    expect(Item(kind: 'note', body: 'Texte').transcribed, isFalse);
  });

  test('languages of the PC, Darija through Arabic', () {
    expect(whisperLanguage('fr'), 'fr');
    expect(whisperLanguage('en'), 'en');
    expect(whisperLanguage('ar'), 'ar');
    expect(whisperLanguage('ary'), 'ar');
    expect(whisperLanguage('ma'), 'auto');
    for (final code in ['de', 'ru', 'uk', 'sq']) {
      expect(whisperLanguage(code), code);
    }
    expect(whisperLanguage('auto'), 'auto');
    expect(whisperLanguage('xx'), 'auto');
    expect(languageHint('ary'), contains('غادي'));
    expect(languageHint('auto'), isNull);
  });

  test('models: small downloads, checked by size and SHA-256', () {
    for (final e in Engine.values) {
      expect(e.sha256, matches(RegExp(r'^[0-9a-f]{64}$')));
      expect(e.uri.scheme, 'https');
      expect(e.uri.path, endsWith('ggml-${e.file}.bin'));
    }
    expect(Engine.fast.megabytes, '60 Mo');
    expect(Engine.precise.megabytes, '190 Mo');
    expect(Engine.turbo.megabytes, '574 Mo');
  });

  test('key points: the decisions, in spoken order, without time stamps', () {
    const text = '[00:00] Bonjour à tous.\n'
        '[00:04] Il fait beau aujourd’hui.\n'
        '[00:09] Nadia doit envoyer le devis demain.\n'
        '[00:15] On a décidé de valider le budget.\n'
        '[00:21] Merci.';
    final points = keyPoints(text);
    expect(points.first, 'Nadia doit envoyer le devis demain.');
    expect(points, contains('On a décidé de valider le budget.'));
    expect(points.every((p) => !p.startsWith('[')), isTrue);
    expect(points.length, lessThanOrEqualTo(4));
    expect(soundsLikeTask('Nadia doit envoyer le devis demain.'), isTrue);
    expect(soundsLikeTask('Il fait beau aujourd’hui.'), isFalse);
    expect(soundsLikeTask('Tu dois envoyer le devis ?'), isFalse);
  });

  test('key points and tasks in Arabic and Darija', () {
    const text = '[00:00] السلام عليكم.\n[00:03] خاصنا نصيفطو التقرير غدا.\n[00:08] الجو زوين.';
    final points = keyPoints(text);
    expect(points.first, 'خاصنا نصيفطو التقرير غدا.');
    expect(soundsLikeTask(points.first), isTrue);
    expect(keyPoints('khassna nsiftou rapport ghdda.'), isNotEmpty);
    expect(soundsLikeTask('khassna nsiftou rapport ghdda.'), isTrue);
  });
}
