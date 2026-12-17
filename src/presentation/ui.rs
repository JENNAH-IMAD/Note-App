mod editor;
mod exports;
mod meeting;
mod memory;
mod planning;
mod player;
mod record;
mod recordings;
mod settings;
mod tasks;
use crate::*;
mod dashboard;
mod desktop;
mod documents;
mod journal;
mod session;
fn lang(s: &str) -> &'static str {
    match s {
        "ary" => "الدارجة المغربية",
        "fr" => "Français",
        "en" => "English",
        "ar" => "العربية",
        "mix" => "Mixte",
        "ma" => "Mix Maroc",
        _ => "Auto",
    }
}
fn toggle(c: &mut Canvas, x: i32, y: i32, w: i32, id: &str, label: &str, on: bool) {
    let hot = c.hit(id, [x, y, w, 43]);
    c.txt(x, y + 9, w - 57, label, 14, true, INK);
    source_switch(c, x + w, y, on, hot);
}
fn source_switch(c: &mut Canvas, right: i32, y: i32, on: bool, hot: bool) {
    c.round(
        right - 45,
        y + 10,
        43,
        24,
        12,
        if on {
            if hot {
                0x145892
            } else {
                PINE
            }
        } else {
            if c.dark {
                0x636363
            } else {
                0x898985
            }
        },
    );
    c.round(
        right - 42 + if on { 19 } else { 0 },
        y + 13,
        18,
        18,
        9,
        ON_ACCENT,
    );
}
mod mini;
impl Studio {
    fn pick_box(&self, c: &mut Canvas, x: i32, y: i32, i: usize, j: usize) {
        let on = self.picked.contains(&(i, j));
        let hot = !self.busy && c.hit(&format!("bulk:pick:{i}:{j}"), [x, y, 30, 30]);
        if on {
            c.round(x + 6, y + 6, 18, 18, 5, PINE);
            c.symbol("tick", [x + 15, y + 15], 15, ON_ACCENT);
        } else {
            c.symbol("box", [x + 15, y + 15], 20, if hot { PINE } else { DIM });
        }
    }
    fn bulk_bar(&self, c: &mut Canvas, x: i32, y: i32, w: i32, total: usize) -> i32 {
        if total == 0 || self.busy {
            return 0;
        }
        let count = self.picked.len();
        let all = count == total;
        c.button(
            if all { "bulk:none" } else { "bulk:all" },
            [x, y, 137, 33],
            if all {
                "Désélectionner"
            } else {
                "Tout sélectionner"
            },
            2,
        );
        c.txt(
            x + 149,
            y + 5,
            104,
            &format!("{count} / {total}"),
            14,
            true,
            if count > 0 { PINE } else { DIM },
        );
        let mut right = x + w;
        let mut action = |id: &str, label: &str, bw: i32, kind: i32| {
            right -= bw;
            c.button(id, [right, y, bw, 33], label, kind);
            right -= 7;
        };
        if count > 0 {
            match self.page {
                Page::Trash => {
                    action("bulk:delete", "Supprimer", 106, 3);
                    action("bulk:restore", "Restaurer", 98, 0);
                }
                Page::Pages => {
                    action("bulk:delete", "Corbeille", 105, 3);
                    action("bulk:favorite", "Ajouter aux favoris", 151, 0);
                }
                Page::Tasks => {
                    action("bulk:delete", "Supprimer", 102, 3);
                    action("bulk:reopen", "Rouvrir", 82, 0);
                    action("bulk:done", "Terminer", 90, 1);
                }
                _ => (),
            }
            if !all {
                action("bulk:none", "Annuler", 79, 0);
            }
        } else if self.page == Page::Trash {
            action("bulk:empty", "Vider la corbeille", 150, 3);
        }
        46
    }
}
mod sidebar;
impl Studio {
    fn capture_light(&self, c: &mut Canvas, x: i32, y: i32) {
        let Some(ctrl) = &self.rec else { return };
        if !ctrl.started.load(Relaxed) || ctrl.stop.load(Relaxed) {
            c.round(x - 4, y - 4, 8, 8, 4, 0x969696);
        } else if ctrl.paused.load(Relaxed) {
            c.symbol("pause", [x, y], 16, 0x90561c);
        } else {
            // The solid core stays visible. Only the outer halo pulses.
            let radius = [6, 6, 7, 8, 9, 10, 10, 10, 9, 8, 7, 6][self.pulse_frame];
            c.round(
                x - radius,
                y - radius,
                radius * 2,
                radius * 2,
                radius,
                if c.dark { 0x542531 } else { 0xffdbe0 },
            );
            c.round(
                x - 5,
                y - 5,
                10,
                10,
                5,
                if c.dark { 0xff5267 } else { 0xd51b3d },
            );
        }
    }
    pub fn draw(&mut self, c: &mut Canvas) {
        let (w, h) = (c.w, c.h);
        c.dark = self.store.prefs.dark;
        let side = if self.compact {
            54
        } else if w < 1030 {
            206
        } else {
            262
        };
        let avail = w - side;
        let max_width = match self.page {
            Page::Home => 1250,
            Page::Tasks | Page::Edit => 1100,
            Page::Dashboard => 858,
            Page::Document if self.expanded_note || self.store.pages[self.doc].full_width => avail,
            Page::Document if self.in_session() => 866,
            Page::Document => 740,
            _ => 820,
        };
        let pad = if avail < 810 {
            26
        } else if matches!(self.page, Page::Tasks | Page::Home | Page::Edit) {
            38
        } else {
            64
        };
        let width = (avail - pad * 2).min(max_width);
        let x = side + (avail - width) / 2;
        let show_status =
            self.busy || (!self.status.starts_with("Prêt  ·") && !self.status.is_empty());
        let end = h - if show_status { 42 } else { 10 };
        c.round(0, 0, w, h, 0, WHITE);
        if self.deck.large
            && self.page == Page::Home
            && self.tab == 1
            && !self.busy
            && !self.deck.state.error
        {
            self.title_strip(c, 0);
            self.player_panel(c, 20, 43, w - 40, h - 12);
            return;
        }
        let title = self.sidebar(c, side).to_owned();
        self.title_strip(c, side);
        if self.in_session() {
            self.draw_session(c, x, width, end);
            if !show_status {
                return;
            }
        }
        if show_status {
            c.round(side, end + 3, avail, 1, 0, FAINT);
            c.hit("details", [side + 16, end + 3, avail - 150, 37]);
            c.txt(
                side + 20,
                end + 11,
                avail - if self.rec.is_some() { 300 } else { 165 },
                &self.status,
                13,
                false,
                DIM,
            );
            if self.busy {
                if let Some(ctrl) = &self.rec {
                    self.capture_light(c, w - 277, end + 22);
                    c.txt(
                        w - 260,
                        end + 10,
                        65,
                        &clock(self.elapsed() as f64),
                        14,
                        true,
                        if ctrl.paused.load(Relaxed) { DIM } else { INK },
                    );
                    c.tool(
                        "pause",
                        if ctrl.paused.load(Relaxed) {
                            "play"
                        } else {
                            "pause"
                        },
                        w - 172,
                        end + 6,
                        INK,
                    );
                }
                let recording = self.rec.is_some();
                c.button(
                    if recording { "record" } else { "cancel" },
                    [w - 128, end + 7, 108, 29],
                    if recording { "Arrêter" } else { "Annuler" },
                    3,
                );
            }
        }
        if self.in_session() {
            return;
        }
        let mut top = if h < 690 { 72 } else { 88 };
        let mut left = x;
        let mut size = width;
        if self.store.meetings.is_empty() && matches!(self.page, Page::Home | Page::Edit) {
            c.txt(x + 24, top + 42, width - 48, "Tes réunions", 27, true, INK);
            c.wrap(x+24,top+91,width-48,"Enregistre une conversation ou importe un fichier pour retrouver ici le média, les séquences et les tâches.",15,DIM);
            for (i, (cmd, label)) in [
                ("mini", "Enregistrer"),
                ("import", "Importer"),
                ("new", "Saisir un texte"),
            ]
            .into_iter()
            .enumerate()
            {
                c.button(
                    cmd,
                    [x + 24 + i as i32 * 150, top + 170, 142, 38],
                    label,
                    if i == 0 { 1 } else { 0 },
                );
            }
            return;
        }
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
            let rows = self.store.recording_matches(self.media_filter, &self.query);
            let n = rows.iter().filter(|(_, m)| !m.demo).count();
            let selecting = !self.picked.is_empty();
            if selecting {
                c.button(
                    "bulk:queue",
                    [x + 10, end - 52, lw - 125, 36],
                    "Transcrire",
                    2,
                );
                c.button(
                    "bulk:delete",
                    [x + lw - 108, end - 52, 98, 36],
                    "Supprimer",
                    3,
                );
            } else {
                c.button(
                    "enqueue",
                    [x + 12, end - 52, lw - 24, 39],
                    "Tout transcrire",
                    2,
                );
            }
            let fw = (lw - 24) / 3;
            for (i, label) in ["Tout", "Audio", "Vidéo"].into_iter().enumerate() {
                let r = [x + 12 + i as i32 * fw, top + 54, fw, 31];
                let on = self.media_filter == i as u8;
                if c.hit(&format!("media-filter:{i}"), r) || on {
                    c.round(r[0], r[1], fw, 31, 6, SOFT);
                }
                c.mid(r, label, 13, on, if on { INK } else { DIM });
            }
            let can_pick = n > 0 && !self.busy;
            let start = if can_pick {
                let all = self.picked.len() == n;
                c.button(
                    if all { "bulk:none" } else { "bulk:all" },
                    [x + 12, top + 93, 135, 30],
                    if all {
                        "Désélectionner"
                    } else {
                        "Tout sélectionner"
                    },
                    2,
                );
                c.mid(
                    [x + 148, top + 93, lw - 155, 30],
                    &format!("{} / {n}", self.picked.len()),
                    13,
                    true,
                    PINE,
                );
                top + 130
            } else {
                top + 94
            };
            c.clip(start, end - 60);
            let mut y = start - self.list_scroll;
            let any = !rows.is_empty();
            for (i, m) in rows {
                if y + 84 >= start && y < end - 60 {
                    let pick = can_pick && !m.demo;
                    let start_x = if pick { 40 } else { 8 };
                    let hot = c.hit(
                        &format!("select:{i}"),
                        [x + start_x, y, lw - start_x - 8, 79],
                    );
                    if self.index == i || hot {
                        c.round(
                            x + 8,
                            y,
                            lw - 16,
                            79,
                            8,
                            if self.index == i { SOFT } else { PAPER },
                        );
                    }
                    let accent = if c.dark { 0x69b5ff } else { PINE };
                    if pick {
                        self.pick_box(c, x + 10, y + 3, i, 0);
                    } else {
                        c.symbol(
                            if m.is_video() {
                                "camera"
                            } else if m.media.is_some() {
                                "audio"
                            } else {
                                "file"
                            },
                            [x + 26, y + 18],
                            16,
                            if i == self.index { accent } else { DIM },
                        );
                    }
                    c.txt(x + 42, y + 6, lw - 59, &m.title, 14, true, INK);
                    let time = if m.duration_ms > 0 {
                        format!(
                            "{}   ·   {}",
                            m.timestamp_label(),
                            clock(m.duration_ms as f64 / 1000.)
                        )
                    } else {
                        m.timestamp_label()
                    };
                    c.txt(x + 20, y + 29, lw - 36, &time, 12, false, DIM);
                    let label = if m.demo { "Exemple" } else { m.media_status() };
                    c.txt(
                        x + 20,
                        y + 51,
                        lw - 128,
                        label,
                        12,
                        true,
                        if m.state.starts_with("Échec") {
                            RED
                        } else if m.brief.is_some() {
                            if c.dark {
                                0x65d2ae
                            } else {
                                0x12634d
                            }
                        } else {
                            DIM
                        },
                    );
                    if m.media.is_some() {
                        c.txt(x + lw - 107, y + 51, 94, m.source_label(), 12, false, DIM);
                    }
                }
                y += 83;
            }
            if !any {
                c.wrap(
                    x + 17,
                    start + 13,
                    lw - 34,
                    "Aucun résultat dans cette vue.",
                    14,
                    DIM,
                );
            }
            self.list_max = (y + self.list_scroll - end + 60).max(0);
            if self.list_scroll > self.list_max {
                self.list_scroll = self.list_max;
                if !self.main.is_null() {
                    host::redraw(self.main);
                }
            }
            c.unclip();
            left += lw + 16;
            size -= lw + 16;
            if !any {
                c.panel(left, top, size, end - top);
                c.txt(
                    left + 21,
                    top + 24,
                    size - 42,
                    "Aucun résultat",
                    20,
                    true,
                    INK,
                );
                c.button(
                    "media-filter:0",
                    [left + 21, top + 77, 178, 35],
                    "Toutes les réunions",
                    2,
                );
                return;
            }
            c.panel(left, top, size, end - top);
            c.txt(
                left + 19,
                top + 12,
                size - if !self.m().demo && size >= 550 {
                    272
                } else {
                    150
                },
                &self.m().title,
                19,
                true,
                INK,
            );
            if !self.m().demo && size >= 550 {
                c.button(
                    "meeting-note",
                    [left + size - 238, top + 10, 116, 31],
                    "Créer une note",
                    2,
                );
            }
            c.button(
                if self.m().demo {
                    "new"
                } else {
                    "meeting-options"
                },
                [left + size - 114, top + 10, 98, 31],
                if self.m().demo {
                    "Nouvelle"
                } else {
                    "Options…"
                },
                0,
            );
            let m = self.m();
            let current = m.brief.as_ref().map(|b| b.language.as_str()).unwrap_or("");
            let target = self.store.prefs.lang.as_str();
            let changed = m.brief.is_some() && current != target;
            c.round(left + 1, top + 92, size - 2, 1, 0, FAINT);
            let tabs = [
                "Brief",
                "Séquences",
                "Actions",
                "Captures",
                "Chrono",
                "Médias",
                "Projet",
            ];
            let tw = (size - 12) / tabs.len() as i32;
            for (i, t) in tabs.iter().enumerate() {
                let bx = left + 6 + i as i32 * tw;
                let r = [bx, top + 50, tw, 42];
                let hot = c.hit(&format!("tab:{i}"), r);
                let on = self.tab == i;
                let label = if tw < 74 && i == 1 { "Lecture" } else { t };
                c.mid(
                    r,
                    label,
                    if tw < 82 { 12 } else { 14 },
                    on,
                    if on || hot { PINE } else { DIM },
                );
                if on {
                    c.round(bx + 4, top + 90, tw - 8, 3, 1, PINE);
                }
            }
            top += 104;
            if !m.demo && self.tab == 0 {
                c.button(
                    "analyze",
                    [left + 15, top, size - 30, 32],
                    if m.brief.is_none() {
                        "Générer le brief"
                    } else {
                        "Régénérer le brief"
                    },
                    1,
                );
                top += 40;
            }
            if !m.history.is_empty() && self.tab == 0 {
                c.button(
                    "restore",
                    [left + 15, top, size - 30, 32],
                    "Historique des briefs",
                    2,
                );
                top += 42;
            }
            if self.tab == 0 {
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
        if self.page == Page::Home && self.tab == 1 && self.m().media.is_some() && !self.busy {
            top = self.player_panel(c, left, top, size, end);
        }
        c.clip(top, end - 4);
        let mut y = top - self.scroll;
        if matches!(
            self.page,
            Page::Settings | Page::Tasks | Page::Record | Page::Memory | Page::Export | Page::Edit
        ) && self.detail.is_none()
        {
            c.txt(x, y, size, &title, if h < 690 { 29 } else { 35 }, true, INK);
            y += if h < 690 { 52 } else { 66 };
        }
        match self.page {
            Page::Document => y = self.document(c, x, y, size),
            Page::Search | Page::Trash | Page::Pages => y = self.directory(c, x, y, size, &title),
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
        if self.scroll > self.max_scroll {
            self.scroll = self.max_scroll;
            if !self.main.is_null() {
                host::redraw(self.main);
            }
        }
        if self.max_scroll > 0 {
            let bar = ((end - top) * (end - top) / (end - top + self.max_scroll)).max(18);
            c.round(
                w - 8,
                top + (end - top - bar) * self.scroll.min(self.max_scroll) / self.max_scroll,
                5,
                bar,
                2,
                0xbcbcb8,
            )
        }
    }
}
