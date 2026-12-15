use super::*;

pub(super) const ICONS: [&str; 7] = ["file", "book", "tasks", "home", "audio", "memory", "tray"];

#[allow(
    clippy::too_many_arguments,
    reason = "Navigation rows specify position, action and document hierarchy"
)]
fn row(
    c: &mut Canvas,
    side: i32,
    y: i32,
    id: &str,
    icon: &'static str,
    label: &str,
    active: bool,
    indent: i32,
) {
    let hot = c.hit(id, [8, y, side - 23, 30]);
    if hot || active {
        c.round(8, y, side - 23, 30, 5, if active { 0xefefed } else { SOFT });
    }
    let compact = side < 80;
    let cx = if compact { side / 2 } else { 19 + indent };
    c.symbol(
        icon,
        [cx, y + 15],
        18,
        if active || hot { INK } else { DIM },
    );
    if !compact {
        c.txt(
            cx + 18,
            y + 3,
            side - cx - 38,
            label,
            14,
            active,
            if active || hot { INK } else { DIM },
        );
    }
}

impl Studio {
    pub(super) fn sidebar(&mut self, c: &mut Canvas, side: i32) -> &str {
        let h = c.h;
        self.side_width = side;
        c.round(0, 0, side, h, 0, PAPER);
        c.round(side - 1, 0, 1, h, 0, FAINT);
        if self.compact {
            c.tool("compact", "open", 12, 1, DIM);
            for (i, (id, ic)) in [
                ("search", "search"),
                ("page:dashboard", "dashboard"),
                ("new-page", "compose"),
                ("session:new", "rec"),
                ("pages", "book"),
                ("page:tasks", "tasks"),
                ("calendar", "calendar"),
                ("page:home", "audio"),
                ("page:memory", "chat"),
                ("page:rec", "prefs"),
                ("page:edit", "edit"),
                ("page:export", "export"),
                ("trash", "trash"),
            ]
            .into_iter()
            .enumerate()
            {
                row(c, side, 38 + 32 * i as i32, id, ic, "", false, 0);
            }
            row(c, side, h - 75, "mini", "mini", "", false, 0);
            row(c, side, h - 38, "page:prefs", "prefs", "", false, 0);
            self.side_max = 0;
            return self.view().info(self).1;
        }
        c.mark(10, 7, 16);
        c.hit("workspace", [4, 0, 27, 29]);
        c.tool("compact", "open", 35, 0, DIM);
        c.tool("page:home", "inbox", side - 67, 0, DIM);
        c.tool("new-page", "compose", side - 37, 0, DIM);
        let hot = c.hit("search", [4, 35, side - 16, 32]);
        c.round(
            4,
            35,
            side - 16,
            32,
            8,
            if hot {
                DIM
            } else {
                if c.dark {
                    0x3b3b3b
                } else {
                    0xe0e0de
                }
            },
        );
        c.round(5, 36, side - 18, 30, 7, PAPER);
        c.txt(
            13,
            40,
            side - 81,
            if side < 220 {
                "Rechercher"
            } else {
                "Rechercher ou demander"
            },
            14,
            false,
            DIM,
        );
        c.round(
            side - 61,
            42,
            43,
            19,
            4,
            if c.dark { 0x353535 } else { SOFT },
        );
        c.mid([side - 61, 42, 43, 19], "Ctrl K", 12, true, DIM);
        c.round(3, 79, 85, 32, 8, if c.dark { 0x343434 } else { 0xeaeae8 });
        c.hit("page:dashboard", [3, 79, 85, 32]);
        c.symbol("dashboard", [19, 95], 17, INK);
        c.txt(34, 83, 54, "Accueil", 14, true, INK);
        for (j, (id, ic)) in [
            ("page:memory", "chat"),
            ("calendar", "calendar"),
            ("page:rec", "rec"),
        ]
        .into_iter()
        .enumerate()
        {
            c.tool(
                id,
                ic,
                93 + j as i32 * 32,
                80,
                if id == "page:rec" && self.rec.is_some() {
                    RED
                } else {
                    DIM
                },
            );
        }
        let has_guide = h >= 755 && self.store.meetings.iter().any(|m| m.demo);
        let stop = h - if has_guide { 245 } else { 48 };
        c.clip(120, stop);
        self.side_scroll = self.side_scroll.clamp(0, self.side_max);
        let mut y = 123 - self.side_scroll;
        for (id, ic, label, on) in [
            ("blank", "compose", "Nouvelle note", false),
            ("session:new", "rec", "Nouvelle réunion", false),
            ("pages", "book", "Mes notes", self.page == Page::Pages),
        ] {
            row(c, side, y, id, ic, label, on, 0);
            y += 31;
        }
        y += 16;
        c.txt(8, y, side - 25, "Événements à venir", 12, true, DIM);
        y += 27;
        row(
            c,
            side,
            y,
            "planner:agenda",
            "calendar",
            "Mon horaire",
            self.page == Page::Tasks && self.planner == Planner::Agenda,
            0,
        );
        y += 55;
        let mut label = false;
        for (i, p) in self
            .store
            .pages
            .iter()
            .enumerate()
            .filter(|(i, d)| d.favorite && self.store.depth(*i).is_some())
        {
            if !label {
                c.txt(8, y, side - 26, "Favoris", 12, true, DIM);
                y += 26;
                label = true;
            }
            row(
                c,
                side,
                y,
                &format!("fav:{i}"),
                ICONS[p.icon % ICONS.len()],
                p.name(),
                false,
                0,
            );
            y += 31;
        }
        if label {
            y += 14;
        } else {
            c.txt(8, y, side - 25, "Espace de travail", 12, true, DIM);
            y += 26;
            row(
                c,
                side,
                y,
                "memory-shortcut",
                "chat",
                "Mémoire IA",
                self.page == Page::Memory,
                0,
            );
            y += 52;
        }
        c.txt(8, y, side - 60, "Privé", 12, true, DIM);
        if c.hit("add-doc", [side - 44, y - 4, 28, 25]) {
            c.symbol("add", [side - 30, y + 8], 16, DIM);
        }
        y += 25;
        let tree = self.store.tree();
        let mut inserted = false;
        for (i, depth) in tree {
            let p = &self.store.pages[i];
            let name = p
                .session
                .as_ref()
                .map(|a| format!("{} @{}", p.name(), a.date()))
                .unwrap_or_else(|| p.name().into());
            row(
                c,
                side,
                y,
                &format!("doc:{i}"),
                ICONS[p.icon % ICONS.len()],
                &name,
                self.page == Page::Document && self.doc == i,
                depth.min(4) as i32 * 13,
            );
            y += 31;
            if !inserted {
                row(
                    c,
                    side,
                    y,
                    "page:tasks",
                    "tasks",
                    "Tableau des tâches",
                    self.page == Page::Tasks && self.planner != Planner::Agenda,
                    0,
                );
                inserted = true;
                y += 31;
            }
        }
        if !inserted {
            row(
                c,
                side,
                y,
                "page:tasks",
                "tasks",
                "Tableau des tâches",
                self.page == Page::Tasks,
                0,
            );
            y += 31;
        }
        for (id, ic, name, page) in [
            ("page:all", "audio", "Mes réunions", Page::Home),
            ("page:edit", "edit", "Montage", Page::Edit),
            ("page:export", "export", "Exports", Page::Export),
            ("trash", "trash", "Corbeille", Page::Trash),
        ] {
            row(c, side, y, id, ic, name, self.page == page, 0);
            y += 31;
        }
        self.side_max = (y + self.side_scroll - stop + 4).max(0);
        if self.side_max > 0 {
            let len = ((stop - 120) * (stop - 120) / (stop - 120 + self.side_max)).max(15);
            c.round(
                side - 12,
                120 + (stop - 120 - len) * self.side_scroll / self.side_max,
                8,
                len,
                4,
                if c.dark { 0x4c4c4c } else { 0xc3c3c3 },
            );
        }
        c.unclip();
        if has_guide {
            let y = h - 235;
            let border = if c.dark { 0x393939 } else { 0xe2e2df };
            let tasks = self.store.personal.actions().next().is_some()
                || self
                    .store
                    .meetings
                    .iter()
                    .any(|m| !m.demo && m.actions().next().is_some());
            let checks = [
                ("guide:dashboard", "Ouvrir le Studio", true),
                (
                    "guide:prefs",
                    "Préparer les modèles",
                    self.installed.0 && self.installed.1,
                ),
                (
                    "guide:record",
                    "Enregistrer un appel",
                    self.store
                        .meetings
                        .iter()
                        .any(|m| !m.demo && m.media.is_some()),
                ),
                ("guide:tasks", "Organiser mes tâches", tasks),
            ];
            let done = checks.iter().filter(|t| t.2).count() as i32;
            c.round(8, y, side - 24, 177, 12, border);
            c.round(9, y + 1, side - 26, 175, 11, PAPER);
            c.txt(
                23,
                y + 11,
                side - 52,
                "Configurer mon espace",
                14,
                true,
                DIM,
            );
            c.round(23, y + 39, side - 54, 3, 1, FAINT);
            c.round(23, y + 39, (side - 54) * done / 4, 3, 1, DIM);
            for (i, (id, name, ok)) in checks.into_iter().enumerate() {
                let yy = y + 49 + i as i32 * 30;
                if c.hit(id, [15, yy, side - 40, 29]) {
                    c.round(15, yy, side - 40, 29, 4, SOFT);
                }
                if ok {
                    c.round(23, yy + 7, 15, 15, 8, if c.dark { 0x818181 } else { DIM });
                    c.symbol(
                        "tick",
                        [30, yy + 14],
                        11,
                        if c.dark { 0x222222 } else { WHITE },
                    );
                } else {
                    c.symbol("circle", [31, yy + 14], 17, DIM);
                }
                c.txt(44, yy + 3, side - 73, name, 14, false, DIM);
                if ok {
                    let width = c.width_of(name, 14, false);
                    c.round(44, yy + 15, width.min(side - 75), 1, 0, DIM);
                }
            }
        }
        c.round(0, h - 42, side, 1, 0, FAINT);
        if c.hit("workspace:footer", [5, h - 37, side - 89, 33]) {
            c.round(5, h - 37, side - 89, 32, 5, SOFT);
        }
        c.round(9, h - 29, 20, 20, 5, 0x008c95);
        c.mid([9, h - 30, 20, 20], "A", 13, true, WHITE);
        c.txt(37, h - 32, side - 118, "Appel Studio", 14, true, INK);
        c.symbol("down", [side - 86, h - 20], 13, DIM);
        c.tool("mini", "mini", side - 70, h - 35, DIM);
        c.tool("page:prefs", "prefs", side - 37, h - 35, DIM);
        self.view().info(self).1
    }
}
