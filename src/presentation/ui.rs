mod editor;
mod exports;
mod meeting;
mod memory;
mod planning;
mod record;
mod settings;
mod tasks;
use crate::*;
mod dashboard;
fn lang(s: &str) -> &'static str {
    match s {
        "ary" => "الدارجة المغربية",
        "fr" => "Français",
        "en" => "English",
        "ar" => "العربية",
        "mix" => "Mixte",
        _ => "Auto",
    }
}
fn toggle(c: &mut Canvas, x: i32, y: i32, w: i32, id: &str, label: &str, on: bool) {
    let hot = c.hit(id, [x, y, w, 43]);
    c.txt(x, y + 9, w - 57, label, 14, true, INK);
    c.round(
        x + w - 45,
        y + 10,
        43,
        24,
        12,
        if on {
            if hot {
                0x059889
            } else {
                PINE
            }
        } else {
            0xa3b3ba
        },
    );
    c.round(
        x + w - 42 + if on { 19 } else { 0 },
        y + 13,
        18,
        18,
        9,
        ON_ACCENT,
    );
}
mod mini;
mod sidebar;
impl Studio {
    pub fn draw(&mut self, c: &mut Canvas) {
        let (w, h) = (c.w, c.h);
        c.dark = self.store.prefs.dark;
        let compact = self.compact;
        let side = if compact {
            76
        } else if w < 1030 {
            198
        } else {
            224
        };
        let x = side + 25;
        let width = w - x - 25;
        let end = h - 58;
        c.round(0, 0, w, h, 0, PAPER);
        let title = self.sidebar(c, side);
        c.round(side, 0, w - side, 82, 0, WHITE);
        c.round(side, 81, w - side, 1, 0, FAINT);
        c.txt(x, 20, width - 312, title, 29, true, INK);
        let subtitle = match self.page {
            Page::Dashboard => "Vue d’ensemble de ton espace de travail",
            Page::Home => "Transcriptions et comptes rendus",
            Page::Record => "Son et vidéo de l’écran principal",
            Page::Settings => "Préférences enregistrées automatiquement",
            Page::Tasks => "Priorités, échéances et rappels locaux",
            Page::Memory => "Recherche dans tes réunions personnelles",
            _ => &self.m().title,
        };
        c.txt(x, 58, width - 278, subtitle, 14, false, DIM);
        if self.page == Page::Record {
            c.button("import", [w - 145, 28, 120, 39], "Importer", 0)
        } else {
            c.button("import", [w - 280, 28, 106, 39], "Importer", 0);
            c.button(
                "page:record",
                [w - 165, 28, 140, 39],
                if self.rec.is_some() {
                    "●   En direct"
                } else {
                    "●   Enregistrer"
                },
                1,
            )
        }
        c.round(x, h - 45, width, 1, 0, FAINT);
        c.hit("details", [x, h - 43, width - 112, 39]);
        c.round(x, h - 26, 8, 8, 4, if self.busy { PINE } else { 0x159a79 });
        let hint = match if c.hover.is_empty() {
            c.focus.as_str()
        } else {
            c.hover.as_str()
        } {
            "mini" => "Afficher Mini Studio en fenêtre flottante    Ctrl + M",
            "compact" if self.compact => "Développer le menu",
            "page:rec" => "Configurer le son et démarrer une capture",
            "page:dashboard" => "Accueil",
            "page:home" => "Réunions",
            "page:edit" => "Montage",
            "page:tasks" => "Mes tâches",
            "page:memory" => "Mémoire IA",
            "page:export" => "Exports",
            "page:prefs" => "Réglages",
            _ => &self.status,
        };
        c.txt(
            x + 17,
            h - 36,
            width - 131,
            if self.busy { &self.status } else { hint },
            13,
            false,
            DIM,
        );
        if self.busy {
            c.button(
                if self.rec.is_some() {
                    "record"
                } else {
                    "cancel"
                },
                [w - 128, h - 39, 103, 31],
                if self.rec.is_some() {
                    "Arrêter"
                } else {
                    "Annuler"
                },
                3,
            )
        }
        let mut top = 94;
        let mut left = x;
        let mut size = width;
        if self.page == Page::Home {
            let lw = if width < 810 { 231 } else { 264 };
            self.list_bounds = (x, x + lw);
            c.panel(x, top, lw, end - top);
            c.button(
                "find",
                [x + 12, top + 13, lw - 24, 34],
                if self.query.is_empty() {
                    "Rechercher…"
                } else {
                    &self.query
                },
                0,
            );
            c.button(
                "new",
                [x + 12, end - 52, lw - 24, 39],
                "+   Nouvelle réunion",
                2,
            );
            c.clip(top + 59, end - 60);
            let mut y = top + 59 - self.list_scroll;
            for (i, m) in self.store.meetings.iter().enumerate() {
                if !self.query.is_empty()
                    && !format!("{} {}", m.title, m.transcript)
                        .to_lowercase()
                        .contains(&self.query.to_lowercase())
                {
                    continue;
                }
                if y + 66 >= top + 59 && y < end - 60 {
                    let hot = c.hit(&format!("select:{i}"), [x + 9, y, lw - 18, 62]);
                    if self.index == i || hot {
                        c.round(
                            x + 9,
                            y,
                            lw - 18,
                            62,
                            9,
                            if self.index == i { SOFT } else { PAPER },
                        )
                    }
                    c.txt(x + 21, y + 8, lw - 42, &m.title, 14, true, INK);
                    c.txt(x + 21, y + 33, 85, &m.date, 12, false, DIM);
                    let (label, color) = if m.demo {
                        ("Exemple", DIM)
                    } else if m.brief.is_some() {
                        ("Brief prêt", 0x16755d)
                    } else if m.transcript.is_empty() {
                        ("À transcrire", 0x90561c)
                    } else {
                        ("Texte prêt", PINE)
                    };
                    c.round(x + lw - 109, y + 40, 6, 6, 3, color);
                    c.txt(x + lw - 96, y + 33, 84, label, 12, false, color);
                }
                y += 67;
            }
            self.list_max = (y + self.list_scroll - end + 60).max(0);
            c.unclip();
            left += lw + 16;
            size -= lw + 16;
            c.panel(left, top, size, end - top);
            c.txt(
                left + 19,
                top + 12,
                size - 150,
                &self.m().title,
                19,
                true,
                INK,
            );
            c.button(
                if self.m().demo { "new" } else { "rename" },
                [left + size - 114, top + 10, 98, 31],
                if self.m().demo {
                    "Nouvelle"
                } else {
                    "Renommer"
                },
                0,
            );
            let m = self.m();
            let current = m.brief.as_ref().map(|b| b.language.as_str()).unwrap_or("");
            let target = self.store.prefs.lang.as_str();
            let changed = m.brief.is_some() && current != target;
            c.round(left + 1, top + 92, size - 2, 1, 0, FAINT);
            for (i, t) in ["Brief", "Texte", "Actions"].iter().enumerate() {
                let bx = left + 14 + i as i32 * 74;
                let r = [bx, top + 52, 70, 40];
                let hot = c.hit(&format!("tab:{i}"), r);
                let active = self.tab == i;
                c.mid(r, t, 14, active, if active || hot { PINE } else { DIM });
                if active {
                    c.round(bx + 7, top + 90, 56, 3, 1, PINE)
                }
            }
            if !m.demo {
                c.button(
                    "analyze",
                    [left + size - 147, top + 51, 130, 33],
                    if m.brief.is_none() {
                        "Générer le brief"
                    } else {
                        "Régénérer"
                    },
                    1,
                );
            }
            top += 104;
            if !m.history.is_empty() {
                c.button(
                    "restore",
                    [left + 15, top, size - 30, 32],
                    "Historique des briefs",
                    2,
                );
                top += 42;
            }
            if self.tab != 1 {
                let bw = ((size - 132) / 4).min(92);
                c.txt(left + 18, top + 4, 88, "Langue", 13, true, DIM);
                c.round(left + size - 22 - 4 * bw, top - 2, bw * 4 + 6, 36, 9, PAPER);
                for (i, (id, label)) in [
                    ("ary", "الدارجة"),
                    ("fr", "Français"),
                    ("en", "English"),
                    ("mix", "Mixte"),
                ]
                .into_iter()
                .enumerate()
                {
                    let r = [left + size - 19 - bw * (4 - i as i32), top + 1, bw, 30];
                    let hot = c.hit(&format!("lang:{id}"), r);
                    if id == target || hot {
                        c.round(
                            r[0],
                            r[1],
                            bw,
                            30,
                            7,
                            if id == target { PINE } else { SOFT },
                        );
                    }
                    c.mid(
                        r,
                        label,
                        13,
                        id == target,
                        if id == target { WHITE } else { INK },
                    );
                }
                top += 46;
                if changed && !m.demo {
                    c.txt(
                        left + 19,
                        top,
                        size - 38,
                        &format!(
                            "Régénère le brief pour appliquer le choix · {}",
                            lang(target)
                        ),
                        13,
                        false,
                        DIM,
                    );
                    top += 30;
                }
            }
            left += 19;
            size -= 38;
        }
        c.clip(top, end - 4);
        let mut y = top - self.scroll;
        match self.page {
            Page::Dashboard => y = self.dashboard(c, x, y, size),
            Page::Home => y = self.meeting(c, left, y, size),
            Page::Record => y = self.draw_record(c, x, y, size),

            Page::Settings => y = self.settings(c, x, y, size),
            Page::Tasks => y = self.tasks(c, x, y, size),
            Page::Memory => y = self.memory(c, x, y, size),
            Page::Export => y = self.exports(c, x, y, size),
            Page::Edit => y = self.editor(c, x, y, size, top, end),
        }
        c.unclip();
        self.max_scroll = (y + self.scroll - end + 18).max(0);
        if self.max_scroll > 0 {
            let bar = ((end - top) * (end - top) / (end - top + self.max_scroll)).max(18);
            c.round(
                w - 18,
                top + (end - top - bar) * self.scroll.min(self.max_scroll) / self.max_scroll,
                5,
                bar,
                2,
                0xaabfc3,
            )
        }
    }
}
