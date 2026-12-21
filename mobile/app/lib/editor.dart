import 'package:material_ui/material_ui.dart';

import 'store.dart';
import 'sounds.dart';
import 'theme.dart';
import 'widgets.dart';

/// Opens a note or a task in full screen. True when something was saved.
Future<bool> openEditor(BuildContext context, Item item) async {
  final saved = await Navigator.of(context).push<bool>(
    MaterialPageRoute(fullscreenDialog: true, builder: (_) => Editor(item: item)),
  );
  return saved ?? false;
}

class Editor extends StatefulWidget {
  const Editor({super.key, required this.item});
  final Item item;
  @override
  State<Editor> createState() => _EditorState();
}

class _EditorState extends State<Editor> {
  late final title = TextEditingController(text: widget.item.title);
  late final body = TextEditingController(text: widget.item.body);
  late String due = widget.item.due;
  bool saving = false;

  Item get item => widget.item;
  bool get task => item.kind == 'task';
  bool get isNew => title.text.isEmpty && body.text.isEmpty && item.title.isEmpty;

  Future<void> save() async {
    final t = title.text.trim();
    if (t.isEmpty) {
      toast(context, task ? 'Indique la tâche.' : 'Donne un titre à la note.');
      return;
    }
    setState(() => saving = true);
    final creating = item.title.isEmpty;
    try {
      item
        ..title = t
        ..body = body.text
        ..due = due;
      await Store.instance.save(item);
      UiSounds.fire(creating ? '09-note-ajouter' : '10-note-modifier');
      if (mounted) Navigator.pop(context, true);
    } catch (e) {
      if (mounted) toast(context, e.toString().replaceFirst('Exception: ', ''));
    } finally {
      if (mounted) setState(() => saving = false);
    }
  }

  Future<void> pickDay() async {
    final now = DateTime.now();
    final day = await showDatePicker(
      context: context,
      initialDate: DateTime.tryParse(due) ?? now,
      firstDate: DateTime(now.year - 1),
      lastDate: DateTime(now.year + 5),
      locale: const Locale('fr'),
    );
    if (day != null) {
      setState(() => due =
          '${day.year}-${day.month.toString().padLeft(2, '0')}-${day.day.toString().padLeft(2, '0')}');
    }
  }

  @override
  Widget build(BuildContext context) {
    final p = P.of(context);
    return Scaffold(
      appBar: AppBar(
        backgroundColor: p.bg,
        surfaceTintColor: Colors.transparent,
        leading: IconButton(icon: Icon(Icons.close_rounded, color: p.ink), onPressed: () => Navigator.pop(context)),
        title: Text(
          (item.title.isEmpty ? (task ? 'Nouvelle tâche' : 'Nouvelle note') : (task ? 'Tâche' : 'Note')),
          style: TextStyle(color: p.ink, fontSize: 17, fontWeight: FontWeight.w700),
        ),
        centerTitle: true,
        actions: [
          Padding(
              padding: const EdgeInsets.only(right: 12),
              child: Pill(saving ? '…' : 'Enregistrer', kind: 1, onTap: saving ? null : save),
            ),
        ],
      ),
      body: SafeArea(
        child: ListView(
          padding: const EdgeInsets.fromLTRB(20, 8, 20, 40),
          children: [
            TextField(
              controller: title,
              autofocus: item.title.isEmpty,
              textCapitalization: TextCapitalization.sentences,
              style: TextStyle(color: p.ink, fontSize: 26, fontWeight: FontWeight.w800),
              decoration: InputDecoration(
                hintText: task ? 'Que faut-il faire ?' : 'Titre',
                filled: false,
                contentPadding: EdgeInsets.zero,
                border: InputBorder.none,
              ),
            ),
            const SizedBox(height: 12),
            if (task) ...[
              Row(children: [
                Pill(due.isEmpty ? 'Ajouter une échéance' : 'Échéance · ${due.substring(8)}/${due.substring(5, 7)}/${due.substring(0, 4)}',
                    icon: Icons.event_rounded, onTap: pickDay),
                if (due.isNotEmpty) ...[
                  const SizedBox(width: 8),
                  Round(Icons.close_rounded, onTap: () => setState(() => due = '')),
                ],
              ]),
            ] else
              TextField(
                controller: body,
                maxLines: null,
                minLines: 12,
                keyboardType: TextInputType.multiline,
                textCapitalization: TextCapitalization.sentences,
                style: TextStyle(color: p.ink, fontSize: 17, height: 1.45),
                decoration: const InputDecoration(
                  hintText: 'Écris ici…',
                  filled: false,
                  contentPadding: EdgeInsets.zero,
                  border: InputBorder.none,
                ),
              ),
          ],
        ),
      ),
    );
  }
}
