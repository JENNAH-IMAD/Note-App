import 'dart:io';
import 'dart:math';

import 'package:path/path.dart' as path;
import 'package:path_provider/path_provider.dart';
import 'package:sqflite/sqflite.dart';

/// One row of the library: a note, a task or a meeting. For a meeting, [body]
/// holds the transcript made on the phone.
class Item {
  Item({
    String? id,
    this.kind = 'note',
    this.title = '',
    this.body = '',
    this.due = '',
    this.file = '',
    this.done = false,
    this.trash = false,
    int? created,
    int? updated,
    this.duration = 0,
    this.playable = false,
    this.marks = '',
  })  : id = id ?? newId(),
        created = created ?? DateTime.now().millisecondsSinceEpoch,
        updated = updated ?? DateTime.now().millisecondsSinceEpoch;

  String id, kind, title, body, due, file;

  /// Markers of a meeting, one per line: "milliseconds|label".
  String marks;
  bool done, trash, playable;
  int created, updated, duration;

  /// A meeting with its transcript.
  bool get transcribed => kind == 'meeting' && body.trim().isNotEmpty;

  /// A screen capture or an imported video.
  bool get video => file.toLowerCase().endsWith('.mp4');

  static String newId() {
    final r = Random.secure();
    return List.generate(16, (_) => r.nextInt(256).toRadixString(16).padLeft(2, '0')).join();
  }

  Map<String, Object?> toRow() => {
        'id': id,
        'kind': kind,
        'title': title,
        'body': body,
        'due': due,
        'file': file,
        'done': done ? 1 : 0,
        'trash': trash ? 1 : 0,
        'created': created,
        'updated': updated,
        'duration': duration,
        'marks': marks,
      };

  /// The markers, in order: (milliseconds, label).
  List<(int, String)> get markers => [
        for (final line in marks.split('\n'))
          if (line.contains('|'))
            (int.tryParse(line.substring(0, line.indexOf('|'))) ?? 0, line.substring(line.indexOf('|') + 1)),
      ];

  static Item fromRow(Map<String, Object?> r) => Item(
        id: r['id'] as String,
        kind: r['kind'] as String,
        title: r['title'] as String,
        body: r['body'] as String,
        due: r['due'] as String,
        file: r['file'] as String,
        done: r['done'] == 1,
        trash: r['trash'] == 1,
        created: r['created'] as int,
        updated: r['updated'] as int,
        duration: r['duration'] as int,
        playable: (r['file'] as String).isNotEmpty,
        marks: (r['marks'] as String?) ?? '',
      );

}

/// The phone library, in a private SQLite database. Recordings are kept in the
/// app's documents folder and referenced by file name only: the folder moves on
/// iOS between updates.
class Store {
  Store._();
  static final instance = Store._();
  late Database _db;
  late Directory recordings;

  Future<void> open() async {
    final docs = await getApplicationDocumentsDirectory();
    recordings = Directory(path.join(docs.path, 'recordings'));
    await recordings.create(recursive: true);
    _db = await openDatabase(
      path.join(await getDatabasesPath(), 'studio.db'),
      version: 2,
      // 2: markers of the meetings; existing rows are kept.
      onUpgrade: (db, from, _) async {
        if (from < 2) await db.execute("ALTER TABLE items ADD COLUMN marks TEXT NOT NULL DEFAULT ''");
      },
      onCreate: (db, _) async {
        await db.execute('''CREATE TABLE items (
          id TEXT PRIMARY KEY, kind TEXT NOT NULL, title TEXT NOT NULL,
          body TEXT NOT NULL DEFAULT '', due TEXT NOT NULL DEFAULT '', file TEXT NOT NULL DEFAULT '',
          done INTEGER NOT NULL DEFAULT 0, trash INTEGER NOT NULL DEFAULT 0, sent INTEGER NOT NULL DEFAULT 0,
          created INTEGER NOT NULL, updated INTEGER NOT NULL, duration INTEGER NOT NULL DEFAULT 0,
          marks TEXT NOT NULL DEFAULT '')''');
        await db.execute('CREATE INDEX items_kind ON items(kind, trash, updated)');
      },
    );
  }

  File media(Item i) => File(path.join(recordings.path, i.file));

  Future<void> save(Item i) async {
    i.updated = DateTime.now().millisecondsSinceEpoch;
    await _db.insert('items', i.toRow(), conflictAlgorithm: ConflictAlgorithm.replace);
  }

  /// Deletes the row and its recording for good.
  Future<void> purge(Item i) async {
    if (i.file.isNotEmpty) {
      final f = media(i);
      if (await f.exists()) await f.delete();
    }
    await _db.delete('items', where: 'id = ?', whereArgs: [i.id]);
  }

  /// Names of the recordings the library refers to, trash included.
  Future<Set<String>> files() async {
    final rows = await _db.query('items', columns: ['file'], where: "file != ''");
    return {for (final r in rows) r['file'] as String};
  }

  /// [kind] null: everything in the trash.
  Future<List<Item>> list(String? kind) async {
    final rows = kind == null
        ? await _db.query('items', where: 'trash = 1', orderBy: 'updated DESC')
        : await _db.query('items',
            where: 'trash = 0 AND kind = ?',
            whereArgs: [kind],
            orderBy: kind == 'task'
                ? "done, CASE WHEN due = '' THEN 1 ELSE 0 END, due, updated DESC"
                : 'updated DESC');
    return rows.map(Item.fromRow).toList();
  }
}
