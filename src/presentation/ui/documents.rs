use super::*;
use sidebar::ICONS;

pub(super) fn item(
    c: &mut Canvas,
    [x, y, w]: [i32; 3],
    id: &str,
    icon: &'static str,
    title: &str,
    meta: &str,
) {
    if c.hit(id, [x - 7, y, w + 14, 39]) {
        c.round(x - 7, y, w + 14, 39, 5, SOFT);
    }
    c.symbol(icon, [x + 11, y + 19], 18, DIM);
    c.txt(
        x + 32,
        y + 7,
        w - if meta.is_empty() { 34 } else { 188 },
        title,
        15,
        false,
        INK,
    );
    c.txt(x + w - 150, y + 8, 148, meta, 13, false, DIM);
}
pub(super) fn section(c: &mut Canvas, [x, y, w]: [i32; 3], icon: &'static str, title: &str) {
    c.symbol(icon, [x + 9, y + 13], 16, DIM);
    c.txt(x + 25, y + 1, w - 26, title, 14, true, DIM);
}

fn templates(c: &mut Canvas, x: i32, y: i32, w: i32, scope: &str) {
    c.txt(x, y + 6, 78, "Modèles", 14, true, DIM);
    let cell = ((w - 80) / 3).min(176);
    for (i, label) in ["Notes de réunion", "Plan de projet", "Ma semaine"]
        .iter()
        .enumerate()
    {
        c.button(
            &format!("template:{scope}:{i}"),
            [x + 80 + i as i32 * cell, y, cell - 7, 34],
            label,
            2,
        );
    }
}
impl Studio {
    pub(super) fn directory(&self, c: &mut Canvas, x: i32, mut y: i32, w: i32, title: &str) -> i32 {
        c.txt(x, y, w - 310, title, 32, true, INK);
        if self.page == Page::Pages {
            c.button(
                "session:new:directory",
                [x + w - 304, y + 5, 154, 36],
                "+ Nouvelle réunion",
                0,
            );
            c.button(
                "new-page-directory",
                [x + w - 142, y + 5, 142, 36],
                "+ Nouvelle note",
                1,
            );
            templates(c, x, y + 59, w, "new");
            y += 54;
        }
        y += 62;
        let searching = self.page == Page::Search;
        if searching {
            let focus = c.hit("lookup", [x + 44, y + 8, w - 65, 28]);
            c.round(x, y, w, 44, 7, if focus { PINE } else { FAINT });
            c.round(x + 1, y + 1, w - 2, 42, 6, WHITE);
            c.symbol("search", [x + 21, y + 22], 19, DIM);
            let q = &self.search;
            c.txt(
                x + 44,
                y + 9,
                w - 65,
                if q.is_empty() {
                    "Pages, tâches et réunions…"
                } else {
                    q
                },
                16,
                false,
                if q.is_empty() { DIM } else { INK },
            );
            y += 68;
        }
        let query = if searching {
            self.search.trim().to_lowercase()
        } else {
            String::new()
        };
        let mut count = 0;
        if matches!(self.page, Page::Pages | Page::Trash) {
            y += self.bulk_bar(c, x, y, w, self.selectable().len());
        }
        if self.page == Page::Trash {
            for (i, p) in self
                .store
                .pages
                .iter()
                .enumerate()
                .filter(|(_, p)| p.trashed)
            {
                c.round(x, y, w, 1, 0, FAINT);
                self.pick_box(c, x, y + 17, i, 0);
                c.symbol(
                    if p.session.is_some() { "audio" } else { "file" },
                    [x + 46, y + 32],
                    19,
                    DIM,
                );
                c.txt(x + 67, y + 8, w - 370, &p.display_name(), 15, true, INK);
                c.txt(
                    x + 67,
                    y + 33,
                    w - 370,
                    if p.session.is_some() {
                        "Note de réunion"
                    } else {
                        "Note"
                    },
                    13,
                    false,
                    DIM,
                );
                c.button(
                    &format!("untrash:{i}"),
                    [x + w - 291, y + 15, 98, 34],
                    "Restaurer",
                    0,
                );
                c.button(
                    &format!("purge-note:{i}"),
                    [x + w - 184, y + 15, 184, 34],
                    "Supprimer définitivement",
                    3,
                );
                y += 65;
                count += 1;
            }
        } else {
            for (i, depth) in self.store.tree() {
                let p = &self.store.pages[i];
                if !p.matches(&query) {
                    continue;
                }
                let dx = if searching {
                    0
                } else {
                    depth.min(6) as i32 * 20
                };
                if !searching {
                    self.pick_box(c, x, y + 17, i, 0);
                    let xx = x + dx + 32;
                    let available = w - dx - 32;
                    let hot = c.hit(&format!("doc:{i}"), [xx, y, available - 302, 64]);
                    c.round(xx, y, available, 1, 0, FAINT);
                    if hot {
                        c.round(xx, y + 1, available - 302, 62, 7, PAPER);
                    }
                    c.symbol(
                        if p.session.is_some() {
                            "audio"
                        } else {
                            ICONS[p.icon % ICONS.len()]
                        },
                        [xx + 17, y + 31],
                        19,
                        DIM,
                    );
                    c.txt(
                        xx + 38,
                        y + 7,
                        available - 348,
                        &p.display_name(),
                        15,
                        true,
                        INK,
                    );
                    let subtitle = if let Some(room) = &p.session {
                        format!(
                            "Réunion · {} enregistrement{} · {}",
                            p.meetings.len(),
                            if p.meetings.len() > 1 { "s" } else { "" },
                            room.when.format("%d/%m/%Y")
                        )
                    } else {
                        let tasks = p.blocks.iter().filter(|b| b.kind == Kind::Todo).count();
                        let done = p
                            .blocks
                            .iter()
                            .filter(|b| b.kind == Kind::Todo && b.checked)
                            .count();
                        if tasks > 0 {
                            format!("Note · Tâches terminées  {done} / {tasks}")
                        } else {
                            "Note personnelle".into()
                        }
                    };
                    c.txt(xx + 38, y + 33, available - 348, &subtitle, 13, false, DIM);
                    c.tool(
                        &format!("note-action:favorite:{i}"),
                        "star",
                        x + w - 300,
                        y + 16,
                        if p.favorite { 0xd89c29 } else { DIM },
                    );
                    c.button(
                        &format!("note-action:edit:{i}"),
                        [x + w - 264, y + 16, 78, 31],
                        "Modifier",
                        2,
                    );
                    c.button(
                        &format!("note-action:duplicate:{i}"),
                        [x + w - 178, y + 16, 86, 31],
                        "Dupliquer",
                        0,
                    );
                    c.button(
                        &format!("note-action:archive:{i}"),
                        [x + w - 86, y + 16, 84, 31],
                        "Supprimer",
                        3,
                    );
                    count += 1;
                    y += 66;
                    continue;
                }
                item(
                    c,
                    [x + dx, y, w - dx],
                    &format!("doc:{i}"),
                    ICONS[p.icon % ICONS.len()],
                    &p.display_name(),
                    if p.favorite { "Favori" } else { "Page" },
                );
                count += 1;
                y += 40;
            }
        }
        if searching {
            for (i, m) in self
                .store
                .meetings
                .iter()
                .chain([&self.store.personal])
                .enumerate()
            {
                if i < self.store.meetings.len()
                    && (self.search_hits.contains(&i)
                        || m.title.to_lowercase().contains(&query)
                        || m.transcript.to_lowercase().contains(&query))
                {
                    item(
                        c,
                        [x, y, w],
                        &format!("select:{i}"),
                        "audio",
                        &m.title,
                        "Réunion",
                    );
                    y += 40;
                    count += 1;
                }
                if m.demo {
                    continue;
                }
                for (j, a) in m.actions().enumerate() {
                    let p = m.plan(a);
                    if [
                        &a.title,
                        &a.owner,
                        &p.category,
                        &p.notes.requirements,
                        &p.notes.log,
                    ]
                    .iter()
                    .any(|s| s.to_lowercase().contains(&query))
                    {
                        item(
                            c,
                            [x, y, w],
                            &format!("task:{i}:{j}"),
                            "tasks",
                            &a.title,
                            "Tâche",
                        );
                        y += 40;
                        count += 1;
                    }
                }
            }
        }
        if count == 0 {
            let msg = if searching {
                "Aucun résultat. Essaie un autre mot."
            } else if self.page == Page::Trash {
                "La corbeille est vide."
            } else {
                "Crée ta première page avec Ctrl + N."
            };
            c.txt(x, y, w, msg, 15, false, DIM);
            y += 39;
        }
        y
    }
    pub(super) fn document(&mut self, c: &mut Canvas, x: i32, mut y: i32, w: i32) -> i32 {
        let page = &self.store.pages[self.doc];
        let ic = ICONS[page.icon % ICONS.len()];
        if c.hit("icon", [x - 6, y, 55, 55]) {
            c.round(x - 6, y, 55, 55, 6, SOFT);
        }
        c.symbol(ic, [x + 21, y + 27], 45, INK);
        for (offset, id, label, bw, kind) in [
            (536, "new-page-directory", "+ Note", 78, 1),
            (450, "session:new:directory", "+ Réunion", 100, 0),
            (342, "title:edit", "Renommer", 102, 0),
            (232, "duplicate", "Dupliquer", 104, 0),
            (120, "archive", "Supprimer", 120, 3),
        ] {
            c.button(id, [x + w - offset, y + 10, bw, 34], label, kind);
        }
        y += 64;
        if c.hit("title", [x, y, w, 53]) {
            c.round(x - 4, y, w + 8, 52, 4, PAPER);
        }
        c.txt(
            x,
            y,
            w,
            page.name(),
            38,
            true,
            if page.title.trim().is_empty() {
                DIM
            } else {
                INK
            },
        );
        y += 70;
        for id in &page.meetings {
            if let Some((i, meeting)) = self
                .store
                .meetings
                .iter()
                .enumerate()
                .find(|(_, m)| &m.id == id)
            {
                item(
                    c,
                    [x, y, w],
                    &format!("select:{i}"),
                    "audio",
                    &meeting.title,
                    "Ouvrir la réunion",
                );
                y += 43;
            }
        }
        for (i, b) in page.blocks.iter().enumerate() {
            let id = format!("block:{i}");
            let offset = match b.kind {
                Kind::Bullet | Kind::Todo => 30,
                Kind::Quote => 18,
                _ => 0,
            };
            let size = b.kind.size();
            if size > 16 {
                y += 12;
            }
            let tx = x + offset;
            let ww = w - offset;
            let placeholder = if i == 0 && page.blocks.len() == 1 {
                "Écris ici ou tape / pour choisir un bloc…"
            } else {
                ""
            };
            let body = if b.text.is_empty() {
                if placeholder.is_empty() && page.blocks.len() > 1 {
                    "Écrire…"
                } else {
                    placeholder
                }
            } else {
                &b.text
            };
            let height = if b.kind == Kind::Rule {
                c.round(x, y + 11, w, 1, 0, FAINT);
                22
            } else if size > 16 && !b.text.is_empty() {
                c.heading(tx, y, ww, body, size)
            } else {
                c.wrap(
                    tx,
                    y,
                    ww,
                    body,
                    size,
                    if b.checked && b.kind == Kind::Todo || b.text.is_empty() {
                        DIM
                    } else {
                        INK
                    },
                )
            };
            let r = [tx, y - 2, ww, height + 5];
            if self.pending_edit.as_deref() == Some(&id) {
                self.pending_y = Some(y);
            }
            let hot = b.kind != Kind::Rule && c.hit(&id, r);
            let menu = c.hit(&format!("block-menu:{i}"), [x - 25, y - 2, 24, 26]);
            if let Some(from) = self
                .down
                .strip_prefix("block-menu:")
                .and_then(|v| v.parse::<usize>().ok())
            {
                if (menu || hot) && from != i {
                    c.round(x, y + if from < i { height + 4 } else { -5 }, w, 2, 0, PINE);
                }
            }
            if menu || hot {
                c.symbol("handle", [x - 13, y + 11], 18, DIM);
            }
            match b.kind {
                Kind::Todo => {
                    let check = c.hit(&format!("complete-block:{i}"), [x - 1, y - 1, 26, 24]);
                    if b.checked {
                        c.round(x + 2, y + 3, 17, 17, 3, PINE);
                        c.symbol("tick", [x + 10, y + 11], 16, WHITE);
                    } else {
                        c.symbol("box", [x + 11, y + 11], 21, if check { PINE } else { DIM });
                    }
                }
                Kind::Bullet => c.round(x + 7, y + 8, 6, 6, 3, INK),
                Kind::Quote => c.round(x, y, 3, height, 0, INK),
                Kind::Rule if !menu => {
                    c.symbol("handle", [x - 13, y + 11], 16, DIM);
                }
                _ => (),
            }
            y += height + 9;
        }
        y += 10;
        for (i, p) in self
            .store
            .pages
            .iter()
            .enumerate()
            .filter(|(_, d)| d.parent == Some(self.doc) && !d.trashed)
        {
            item(
                c,
                [x, y, w],
                &format!("doc:{i}"),
                ICONS[p.icon % ICONS.len()],
                p.name(),
                "Sous-page",
            );
            y += 39;
        }
        for (dx, id, label, icon) in [
            (0, "append", "Ajouter un bloc", "add"),
            (169, "subpage", "Sous-page", "file"),
        ] {
            if c.hit(id, [x + dx - 5, y, 153, 33]) {
                c.round(x + dx - 5, y, 153, 33, 4, SOFT);
            }
            c.symbol(icon, [x + dx + 9, y + 16], 16, DIM);
            c.txt(x + dx + 26, y + 4, 121, label, 14, false, DIM);
        }
        if page.blocks.len() == 1
            && page.blocks[0].text.is_empty()
            && page.blocks[0].kind == Kind::Text
        {
            y += 42;
            templates(c, x, y, w, "current");
        }
        y + 54
    }
}
