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
    let cx = if compact { side / 2 } else { 24 + indent };
    c.symbol(
        icon,
        [cx, y + 15],
        18,
        if active {
            if c.dark {
                0x68b6ff
            } else {
                PINE
            }
        } else if hot {
            INK
        } else {
            DIM
        },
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
                ("planner:agenda", "clock"),
                ("calendar", "calendar"),
                ("page:home", "audio"),
                ("page:memory", "chat"),
                ("page:rec", "camera"),
                ("page:edit", "edit"),
                ("page:export", "export"),
                ("trash", "trash"),
            ]
            .into_iter()
            .enumerate()
            {
                row(c, side, 34 + 31 * i as i32, id, ic, "", false, 0);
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
        let mut y = 77;
        let step = if h < 650 { 30 } else { 33 };
        for (id, ic, label, on) in [
            (
                "page:dashboard",
                "dashboard",
                "Accueil",
                self.page == Page::Dashboard,
            ),
            ("blank", "compose", "Nouvelle note", false),
            ("session:new", "rec", "Nouvelle réunion", false),
            ("page:all", "audio", "Mes réunions", self.page == Page::Home),
            (
                "page:rec",
                "camera",
                "Capture audio et vidéo",
                self.page == Page::Record,
            ),
            ("pages", "book", "Mes notes", self.page == Page::Pages),
            (
                "page:tasks",
                "tasks",
                "Mes tâches",
                self.page == Page::Tasks
                    && !matches!(self.planner, Planner::Agenda | Planner::Calendar),
            ),
            (
                "planner:agenda",
                "clock",
                "Mon horaire",
                self.page == Page::Tasks && self.planner == Planner::Agenda,
            ),
            (
                "calendar",
                "calendar",
                "Calendrier",
                self.page == Page::Tasks && self.planner == Planner::Calendar,
            ),
            (
                "memory-shortcut",
                "chat",
                "Mémoire IA",
                self.page == Page::Memory,
            ),
            ("page:edit", "edit", "Montage", self.page == Page::Edit),
            (
                "page:export",
                "export",
                "Exports",
                self.page == Page::Export,
            ),
            ("trash", "trash", "Corbeille", self.page == Page::Trash),
        ] {
            if matches!(id, "page:all" | "memory-shortcut") {
                c.round(14, y + 5, side - 30, 1, 0, FAINT);
                y += 12;
            }
            row(c, side, y, id, ic, label, on, 0);
            y += step;
        }
        let stop = h - 46;
        let start = y + 9;
        self.side_scroll = self.side_scroll.clamp(0, self.side_max);
        if stop - start >= 44 {
            c.clip(start, stop);
            y = start - self.side_scroll;
            let recent = self.store.recent_pages();
            for favorites in [true, false] {
                let mut label = false;
                for &i in &recent {
                    let p = &self.store.pages[i];
                    if p.favorite != favorites {
                        continue;
                    }
                    if !label {
                        c.txt(
                            16,
                            y,
                            side - 32,
                            if favorites {
                                "Favoris"
                            } else {
                                "Notes récentes"
                            },
                            12,
                            true,
                            DIM,
                        );
                        label = true;
                        y += 25;
                    }
                    let name = p.display_name();
                    row(
                        c,
                        side,
                        y,
                        &format!("doc:{i}"),
                        if p.session.is_some() {
                            "audio"
                        } else {
                            ICONS[p.icon % ICONS.len()]
                        },
                        &name,
                        self.page == Page::Document && self.doc == i,
                        0,
                    );
                    y += 31;
                }
                if label {
                    y += 8;
                }
            }
            self.side_max = (y + self.side_scroll - stop).max(0);
            if self.side_max > 0 {
                let view = stop - start;
                let len = (view * view / (view + self.side_max)).max(15);
                c.round(
                    side - 8,
                    start + (view - len) * self.side_scroll / self.side_max,
                    4,
                    len,
                    2,
                    if c.dark { 0x555555 } else { 0xbdbdbd },
                );
            }
            c.unclip();
        } else {
            self.side_max = 0;
            self.side_scroll = 0;
        }
        c.round(0, h - 42, side, 1, 0, FAINT);
        if c.hit("workspace:footer", [5, h - 37, side - 89, 33]) {
            c.round(5, h - 37, side - 89, 32, 5, SOFT);
        }
        c.mark(10, h - 31, 22);
        c.txt(38, h - 32, side - 122, "Appel Studio", 13, true, INK);
        c.symbol("down", [side - 86, h - 20], 13, DIM);
        c.tool("mini", "mini", side - 70, h - 35, DIM);
        c.tool("page:prefs", "prefs", side - 37, h - 35, DIM);
        self.view().info(self).1
    }
}
