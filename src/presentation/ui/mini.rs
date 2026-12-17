//! The logo and status remain draggable. The toolbar shares the sidebar stroke set.
use super::*;
fn tool(c: &mut Canvas, id: &str, x: i32, symbol: &'static str, muted: bool) {
    let hot = c.hit(id, [x, 13, 32, 34]);
    let warn = muted || (hot && id == "exit");
    if hot || muted {
        c.round(x, 14, 32, 32, 7, if warn { 0xffe2df } else { SOFT });
    }
    c.symbol(
        symbol,
        [x + 16, 30],
        if id == "exit" { 17 } else { 19 },
        if warn { RED } else { INK },
    );
}
fn footer(c: &mut Canvas, id: &str, x: i32, symbol: &'static str, label: &str) {
    let hot = c.hit(id, [x, 221, 170, 37]);
    c.round(x, 221, 170, 37, 8, if hot { SOFT } else { PAPER });
    c.symbol(symbol, [x + 26, 239], 18, PINE);
    c.mid([x + 40, 221, 115, 37], label, 14, true, INK);
}
impl Studio {
    fn draw_island(&self, c: &mut Canvas, paused: bool, starting: bool) {
        c.dark = true;
        let mid = c.h / 2;
        let wide = c.w >= 285;
        c.round(0, 0, c.w, c.h, 0, 0x353537);
        c.round(1, 1, c.w - 2, c.h - 2, mid - 1, 0x080809);
        let left = if wide { 24 } else { c.w / 2 - 46 };
        self.capture_light(c, left, mid);
        let time = if starting {
            "···".to_string()
        } else {
            clock(self.elapsed() as f64)
        };
        c.mid([left + 10, 0, 52, c.h], &time, 14, true, ON_ACCENT);
        for (i, level) in self.meter[30..].iter().enumerate() {
            let height = if paused || starting {
                4
            } else {
                4 + ((*level).clamp(0, 100) / 12) * 2
            };
            c.round(
                left + 68 + i as i32 * 4,
                mid - height / 2,
                2,
                height,
                1,
                if paused { 0xffbd5e } else { 0xff5368 },
            );
        }
        if !wide {
            c.hit("more", [0, 0, c.w, c.h]);
            return;
        }
        for (id, x, icon) in [
            ("pause", 144, if paused { "play" } else { "pause" }),
            ("record", 184, ""),
            ("open", 224, "out"),
            ("more", 260, "down"),
        ] {
            let hot = c.hit(id, [x - 18, mid - 19, 36, 38]);
            if id == "record" {
                c.round(
                    x - 16,
                    mid - 16,
                    32,
                    32,
                    16,
                    if hot { 0xff485a } else { 0x571921 },
                );
                c.round(
                    x - 5,
                    mid - 5,
                    10,
                    10,
                    2,
                    if hot { ON_ACCENT } else { 0xff5368 },
                );
            } else {
                if hot || id == "pause" {
                    c.round(
                        x - 16,
                        mid - 16,
                        32,
                        32,
                        16,
                        if hot { 0x48484c } else { 0x252528 },
                    );
                }
                c.symbol(icon, [x, mid], 18, ON_ACCENT);
            }
        }
    }

    pub(crate) fn draw_mini(&mut self, c: &mut Canvas) {
        let rec = self.rec.is_some();
        let starting = self.rec.as_ref().is_some_and(|r| !r.started.load(Relaxed));
        let paused = self.rec.as_ref().is_some_and(|r| r.paused.load(Relaxed));
        let muted = !self.mic || self.rec.as_ref().is_some_and(|r| r.muted.load(Relaxed));
        if rec && !self.expanded && c.h <= 57 {
            self.draw_island(c, paused, starting);
            return;
        }
        c.dark = self.store.prefs.dark;
        c.round(0, 0, c.w, c.h, 0, if c.dark { 0x494949 } else { 0xd5d5d2 });
        c.round(1, 1, c.w - 2, c.h - 2, 13, WHITE);
        c.logo(12, 13);
        let hint = match if c.hover.is_empty() {
            c.focus.as_str()
        } else {
            c.hover.as_str()
        } {
            "open" => Some("Ouvrir Studio"),
            "more" if self.expanded => Some("Replier"),
            "more" => Some("Développer"),
            "exit" => Some("Quitter"),
            "return-studio" => Some("Studio"),
            "mic" if muted => Some("Micro coupé"),
            "mic" => Some("Micro actif"),
            "pause" if paused => Some("Reprendre"),
            "pause" => Some("Pause"),
            _ => None,
        };
        let title = if rec {
            clock(self.elapsed() as f64)
        } else {
            "Mini Studio".into()
        };
        if rec {
            self.capture_light(c, 64, 20);
            c.txt(79, 8, 58, &title, 15, true, INK);
        } else {
            c.txt(55, 8, 82, &title, 14, true, INK);
        }
        if let Some(text) = hint {
            c.txt(55, 29, 84, text, 12, false, PINE);
        } else if starting {
            c.txt(55, 29, 84, "Démarrage…", 12, false, PINE);
        } else if rec && !paused && self.store.prefs.snapshots > 0 {
            c.txt(55, 29, 84, "Images · actif", 12, true, RED);
        } else if rec && !paused {
            for (i, level) in self.meter.iter().step_by(2).take(18).enumerate() {
                let ht = 3 + level / 10;
                c.round(55 + i as i32 * 4, 40 - ht / 2, 2, ht, 1, RED);
            }
        } else {
            if !paused {
                c.round(55, 37, 7, 7, 4, if self.busy { PINE } else { 0x169674 });
            }
            c.txt(
                if paused { 55 } else { 67 },
                29,
                70,
                if paused {
                    "En pause"
                } else if self.busy {
                    "Traitement"
                } else {
                    "Prêt"
                },
                12,
                false,
                DIM,
            );
        }
        if rec {
            tool(c, "mic", 137, if muted { "mute" } else { "rec" }, muted);
        }
        if rec {
            tool(
                c,
                "pause",
                170,
                if paused { "play" } else { "pause" },
                false,
            );
        }
        let ready = !self.busy && (self.mic || self.pc);
        if self.expanded && !rec {
            c.button("mini-settings", [170, 14, 98, 32], "Réglages", 0);
        } else if !rec && !ready {
            c.button(
                "more",
                [142, 12, 130, 36],
                if self.busy {
                    "Traitement…"
                } else {
                    "Sources"
                },
                2,
            );
        } else {
            let x = if rec { 204 } else { 142 };
            let width = 272 - x;
            let hot = c.hit("record", [x, 12, width, 36]);
            c.round(
                x,
                12,
                width,
                36,
                9,
                match (rec, hot) {
                    (true, true) => 0xa22337,
                    (true, false) => 0xc52a40,
                    (false, true) => 0x145892,
                    _ => PINE,
                },
            );
            c.round(x + 10, 26, 9, 9, if rec { 2 } else { 5 }, ON_ACCENT);
            c.mid(
                [x + 21, 12, width - 25, 36],
                if rec {
                    "Arrêt"
                } else if self.busy {
                    "En cours…"
                } else {
                    "Enregistrer"
                },
                13,
                true,
                ON_ACCENT,
            );
        }
        tool(c, "open", 279, "open", false);
        tool(
            c,
            "more",
            312,
            if self.expanded { "up" } else { "down" },
            false,
        );
        tool(
            c,
            if rec { "return-studio" } else { "exit" },
            345,
            "exit",
            false,
        );
        if !self.expanded {
            return;
        }
        c.round(16, 60, 358, 1, 0, FAINT);
        if !rec {
            for (i, (id, icon, label, on)) in [
                ("mic-source", "rec", "Microphone", self.mic),
                ("pc", "speaker", "Son du PC", self.pc),
                ("video", "monitor", "Vidéo de l’écran principal", self.video),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 66 + i as i32 * 43;
                let hot = c.hit(id, [12, y, 366, 43]);
                if hot {
                    c.round(12, y, 366, 43, 8, PAPER);
                }
                c.symbol(icon, [34, y + 22], 20, if on { PINE } else { DIM });
                c.txt(56, y + 10, 250, label, 15, true, INK);
                source_switch(c, 371, y, on, hot);
            }
            let hint = if self.busy {
                "Traitement en cours dans le Studio…"
            } else if !ready {
                "Active le micro ou le son du PC."
            } else if self.store.prefs.snapshots > 0 {
                "Captures d’écran automatiques activées"
            } else if !self.installed.0 {
                "Configure Whisper pour la transcription."
            } else if self.video {
                "Écran et audio · transcription locale"
            } else {
                "Audio · transcription locale"
            };
            c.txt(
                21,
                197,
                352,
                hint,
                13,
                false,
                if self.store.prefs.snapshots > 0 || !ready {
                    RED
                } else {
                    DIM
                },
            );
            if ready {
                let hot = c.hit("record", [19, 224, 352, 38]);
                c.round(19, 224, 352, 38, 9, if hot { 0x145892 } else { PINE });
                c.round(137, 238, 10, 10, 5, ON_ACCENT);
                c.mid([149, 224, 109, 38], "Enregistrer", 15, true, ON_ACCENT);
            } else {
                c.round(19, 224, 352, 38, 9, SOFT);
                c.mid([19, 224, 352, 38], "Enregistrer", 15, true, DIM);
            }
            return;
        }
        c.txt(21, 67, 190, "Langue du brief", 15, true, INK);
        c.round(19, 96, 352, 39, 12, SOFT);
        for (i, id) in ["ary", "fr", "en", "mix"].into_iter().enumerate() {
            let x = 21 + 87 * i as i32;
            let selected = id == self.store.prefs.lang;
            let active = c.hit(&format!("lang:{id}"), [x, 98, 87, 35]);
            if selected || active {
                c.round(x, 98, 87, 35, 10, if selected { PINE } else { WHITE });
            }
            let label = if id == "ary" {
                "الدارجة"
            } else {
                lang(id)
            };
            c.mid(
                [x, 98, 87, 35],
                label,
                13,
                selected,
                if selected { WHITE } else { INK },
            );
        }
        let heading = if rec {
            if self.live_summary {
                "Brief en direct"
            } else {
                "Transcription en direct"
            }
        } else {
            "Avant de démarrer"
        };
        c.txt(21, 143, 348, heading, 15, true, INK);
        let text = if rec && self.live.trim().is_empty() {
            "La transcription apparaîtra ici dès qu’un passage sera disponible."
        } else if rec {
            &self.live
        } else {
            "Préviens les participants avant de démarrer. Les fichiers restent sur ton ordinateur."
        };
        c.clip(169, 214);
        let mut excerpt = text
            .chars()
            .take(86)
            .collect::<String>()
            .replace(['\r', '\n'], " ");
        if excerpt.len() < text.len() {
            excerpt.push('…');
        }
        c.wrap(21, 169, 348, &excerpt, 14, DIM);
        c.unclip();
        footer(c, "snap", 19, "camera", "Capture PNG");
        footer(c, "marker", 201, "add", "Repère");
    }
}
