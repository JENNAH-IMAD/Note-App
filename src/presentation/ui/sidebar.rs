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
    // The selection itself is drawn by the sidebar, gliding from row to row.
    if hot && !active {
        c.round(8, y, side - 23, 30, 8, SOFT);
    }
    let compact = side < 80;
    let cx = if compact { side / 2 } else { 24 + indent };
    // The open page wears the iris accent, as on the site and the phone.
    c.symbol(
        icon,
        [cx, y + 15],
        18,
        if active {
            PINE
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
        c.round(0, 0, side, h, 0, SIDE);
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
                ("page:chat", "spark"),
                ("page:memory", "memory"),
                ("page:rec", "camera"),
                ("page:edit", "edit"),
                ("page:export", "export"),
                ("trash", "trash"),
            ]
            .into_iter()
            .enumerate()
            {
                row(c, side, BAR + 8 + 31 * i as i32, id, ic, "", false, 0);
            }
            row(c, side, h - 75, "mini", "mini", "", false, 0);
            row(c, side, h - 38, "page:prefs", "prefs", "", false, 0);
            self.side_max = 0;
            return self.view().info(self).1;
        }
        // Brand and search live in the title bar; the menu starts right under it.
        let mut y = BAR + 2;
        let step = if h < 650 { 30 } else { 33 };
        let items = [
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
                "page:chat",
                "spark",
                "Assistant IA",
                self.page == Page::Chat,
            ),
            (
                "memory-shortcut",
                "memory",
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
        ];
        // Named groups instead of bare dividers.
        let group = |id: &str| match id {
            "page:dashboard" => Some("Studio"),
            "page:all" => Some("Bibliothèque"),
            "page:tasks" => Some("Planifier"),
            "memory-shortcut" => Some("Outils"),
            _ => None,
        };
        let gap = if h < 650 { 22 } else { 28 };
        // The selection first, under the rows: it glides to the page just opened.
        let mut at = y;
        for (id, _, _, on) in &items {
            at += if group(id).is_some() { gap } else { 0 };
            if *on {
                let r = c.glide("sidebar", [8, at, side - 23, 30]);
                // A raised white card, with a soft shadow in the light theme.
                if !c.dark {
                    c.round(r[0], r[1] + 1, r[2], r[3] + 1, 9, 0xe3e5ee);
                }
                c.round(r[0], r[1], r[2], r[3], 8, WHITE);
                // A thin aurora stroke marks the open page, the colour of the voice.
                c.aurora_round(r[0] + 3, r[1] + 8, 3, r[3] - 16, 1);
            }
            at += step;
        }
        for (id, ic, label, on) in items {
            if let Some(group) = group(id) {
                c.txt(
                    18,
                    y + gap - 21,
                    side - 36,
                    &group.to_uppercase(),
                    11,
                    true,
                    DIM,
                );
                y += gap;
            }
            row(c, side, y, id, ic, label, on, 0);
            // Counts on the right, as in the preview: meetings, notes, open tasks.
            let count = match id {
                "page:all" => self.store.meetings.iter().filter(|m| !m.demo).count(),
                "pages" => self.store.pages.iter().filter(|p| !p.trashed).count(),
                "page:tasks" => self
                    .store
                    .meetings
                    .iter()
                    .chain([&self.store.personal])
                    .filter(|m| !m.demo)
                    .map(|m| m.actions().filter(|a| status(m, a) != "Terminé").count())
                    .sum(),
                _ => 0,
            };
            if count > 0 && side >= 150 {
                let n = count.to_string();
                let nw = c.width_of(&n, 12, false);
                c.txt(side - 26 - nw, y + 7, nw + 2, &n, 12, false, DIM);
            }
            y += step;
        }
        // While the voice launch listens, a quiet card says so, as on the site.
        let listening = !cfg!(test) && crate::platform::voice::enabled();
        let stop = h - if listening { 96 } else { 46 };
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
                            18,
                            y,
                            side - 36,
                            if favorites {
                                "FAVORIS"
                            } else {
                                "NOTES RÉCENTES"
                            },
                            11,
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
        if listening {
            let (lx, ly, lw) = (8, h - 88, side - 23);
            c.round(lx, ly, lw, 36, 12, SOFT);
            c.round(lx + 13, ly + 14, 8, 8, 4, 0x34c759);
            c.txt(
                lx + 30,
                ly + 9,
                lw - 38,
                "À l’écoute · dis « Appel Studio »",
                12,
                false,
                DIM,
            );
        }
        c.round(0, h - 46, side, 1, 0, FAINT);
        // Footer island: opens Mini Studio; during a capture, it is the live activity.
        let (ix, iy, iw, ih) = (8, h - 40, side - 54, 34);
        let hot = c.hit("mini", [ix, iy, iw, ih]);
        let theme = c.dark;
        c.dark = true;
        if theme {
            c.round(ix - 1, iy - 1, iw + 2, ih + 2, ih / 2 + 1, island::HOVER);
        }
        c.round(
            ix,
            iy,
            iw,
            ih,
            ih / 2,
            if hot { island::RAISED } else { island::BG },
        );
        let mid = iy + ih / 2;
        if let Some(ctrl) = &self.rec {
            self.capture_light(c, ix + 18, mid);
            c.txt(
                ix + 32,
                mid - 11,
                56,
                &clock(self.elapsed() as f64),
                13,
                true,
                island::TEXT,
            );
            let paused = ctrl.paused.load(Relaxed);
            let bars = ((iw - 104) / 4).clamp(0, 16);
            for (i, level) in self.meter.iter().rev().take(bars as usize).enumerate() {
                let height = if paused {
                    4
                } else {
                    (4 + (*level).clamp(0, 100) / 6).min(ih - 14)
                };
                c.round(
                    ix + iw - 16 - i as i32 * 4,
                    mid - height / 2,
                    2,
                    height,
                    1,
                    if paused {
                        island::HOLD
                    } else {
                        aurora(1. - i as f32 / (bars - 1).max(1) as f32)
                    },
                );
            }
        } else {
            c.round(ix + 13, mid - 5, 10, 10, 5, island::REC);
            c.txt(
                ix + 31,
                mid - 11,
                iw - 62,
                "Mini Studio",
                13,
                true,
                island::TEXT,
            );
            c.symbol("mini", [ix + iw - 19, mid], 15, island::MUTED);
        }
        c.dark = theme;
        c.tool("page:prefs", "prefs", side - 40, h - 38, DIM);
        self.view().info(self).1
    }
}
