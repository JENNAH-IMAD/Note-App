//! Mini Studio drawn as a Dynamic Island: always black, a capsule at rest that
//! unfolds into a rounded panel. Command ids are unchanged, only the look differs.
//! The island stays anchored at the top centre of the screen; it does not move.
use super::island::*;
use super::*;

/// Round icon button of the island toolbar.
fn tool(c: &mut Canvas, id: &str, x: i32, symbol: &'static str, muted: bool) {
    let hot = c.hit(id, [x, 13, 34, 34]);
    let warn = muted || (hot && id == "exit");
    if hot || muted {
        c.round(x, 13, 34, 34, 17, if warn { WARN_BG } else { HOVER });
    }
    c.symbol(
        symbol,
        [x + 17, 30],
        if id == "exit" { 16 } else { 18 },
        if warn { WARN } else { TEXT },
    );
}

/// Capsule button of the expanded panel footer. "discard" is drawn in red.
fn footer(c: &mut Canvas, id: &str, x: i32, symbol: &'static str, label: &str) {
    let danger = id == "discard";
    let hot = c.hit(id, [x, 221, 112, 38]);
    let bg = match (hot, danger) {
        (true, true) => WARN_BG,
        (true, false) => HOVER,
        _ => RAISED,
    };
    c.round(x, 221, 112, 38, 19, bg);
    let text = c.width_of(label, 13, true);
    let start = x + (112 - 16 - 7 - text) / 2;
    c.symbol(
        symbol,
        [start + 8, 240],
        16,
        if danger { WARN } else { ACCENT },
    );
    c.txt(
        start + 23,
        229,
        text + 4,
        label,
        13,
        true,
        if danger { WARN } else { TEXT },
    );
}

/// Capsule with a centred label. `light` is the white "Enregistrer" capsule.
fn capsule(c: &mut Canvas, id: &str, r: [i32; 4], label: &str, light: bool) {
    let [x, y, w, h] = r;
    let hot = c.hit(id, r);
    let (bg, fg) = if light {
        (if hot { PILL_HOT } else { PILL }, PILL_TEXT)
    } else {
        (if hot { HOVER } else { RAISED }, TEXT)
    };
    if light {
        // The aurora halo of the main action, as on the site and the phone.
        c.aurora_round(x - 2, y - 2, w + 4, h + 4, (h + 4) / 2);
    }
    c.round(x, y, w, h, h / 2, bg);
    if light {
        // Red dot before the label, as on a recorder.
        let text = c.width_of(label, 13, true);
        let start = x + (w - text - 16) / 2;
        c.round(start, y + h / 2 - 5, 10, 10, 5, REC);
        c.txt(start + 16, y + h / 2 - 11, text + 4, label, 13, true, fg);
    } else {
        c.mid(r, label, 13, true, fg);
    }
}

impl Studio {
    /// Compact pill and unfolded panel sizes, in logical pixels.
    pub(crate) fn island_size(&self) -> ((f32, f32), (f32, f32)) {
        let rest = if self.rec.is_some() { 212. } else { 232. };
        // A notification widens the pill so that it is read whole: the answer
        // to a voice order is often only shown there.
        let wide = self.toast_text().map_or(rest, |text| {
            let extra = if self.rec.is_some() { 96. } else { 64. };
            (text.chars().count() as f32 * 6.6 + extra).clamp(rest, 480.)
        });
        let compact = (wide, 38.);
        (compact, (PANEL_W as f32, PANEL_H as f32))
    }
    /// Bottom corner radius for a morph progress: a full capsule, then a soft panel.
    pub(crate) fn island_radius(&self, t: f32) -> f32 {
        let ((_, ch), _) = self.island_size();
        ch / 2. + (30. - ch / 2.) * t.clamp(0., 1.)
    }

    /// Resting pill. Clicking it keeps the island unfolded.
    fn draw_compact(&self, c: &mut Canvas) {
        let mid = c.h / 2;
        c.round(0, 0, c.w, c.h, 0, BG);
        c.hit("more", [0, 0, c.w, c.h]);
        if let Some(ctrl) = &self.rec {
            let paused = ctrl.paused.load(Relaxed);
            // The answer to an order said during the meeting, beside the light.
            if let Some(text) = self.toast_text() {
                self.capture_light(c, 22, mid);
                c.txt(40, mid - 10, c.w - 52, text, 13, true, TEXT);
                return;
            }
            let starting = !ctrl.started.load(Relaxed);
            self.capture_light(c, 22, mid);
            let time = if starting {
                "···".to_string()
            } else {
                clock(self.elapsed() as f64)
            };
            c.txt(36, mid - 11, 60, &time, 14, true, TEXT);
            for (i, level) in self.meter.iter().rev().take(9).enumerate() {
                let height = if paused || starting {
                    4
                } else {
                    (4 + ((*level).clamp(0, 100) / 9) * 2).min(c.h - 14)
                };
                c.round(
                    c.w - 22 - i as i32 * 5,
                    mid - height / 2,
                    3,
                    height,
                    1,
                    if paused {
                        HOLD
                    } else {
                        aurora(1. - i as f32 / 8.)
                    },
                );
            }
            return;
        }
        c.mark(12, mid - 11, 22);
        // Notifications borrow the pill while the main window is hidden.
        if let Some(text) = self.toast_text() {
            c.txt(44, mid - 10, c.w - 58, text, 13, true, TEXT);
            return;
        }
        let (label, dot) = if self.busy {
            ("Traitement", ACCENT)
        } else if self.mic || self.pc {
            ("Prêt", READY)
        } else {
            ("Sources", WARN)
        };
        let width = c.width_of(label, 13, true);
        c.round(c.w - 20 - width - 13, mid - 4, 8, 8, 4, dot);
        c.txt(c.w - 18 - width, mid - 11, width + 4, label, 13, true, TEXT);
    }

    /// Draws the island for the current window size. The size comes from the morph,
    /// so the content cross-fades: the pill fades out, then the panel fades in.
    pub(crate) fn draw_mini(&mut self, c: &mut Canvas) {
        c.dark = true;
        let ((cw, ch), (_, eh)) = self.island_size();
        let p = ((c.h as f32 - ch) / (eh - ch)).clamp(0., 1.);
        let r = self.island_radius(p).round() as i32;
        // Backdrop outside the shape. The window region hides it on screen; it only
        // shows the silhouette in previews.
        c.round(0, 0, c.w, c.h, 0, DESK);
        c.round(0, -r, c.w, c.h + r, r, BG);
        let (w, h, alpha, panel) = if p < 0.5 {
            (cw.round() as i32, ch.round() as i32, 1. - p / 0.5, false)
        } else {
            (PANEL_W, PANEL_H, (p - 0.5) / 0.4, true)
        };
        if alpha <= 0.01 {
            return;
        }
        let mut layer = Canvas::new(c.px(w), c.px(h), c.k);
        layer.hover = c.hover.clone();
        layer.focus = c.focus.clone();
        layer.dark = true;
        if panel {
            self.draw_panel(&mut layer);
        } else {
            self.draw_compact(&mut layer);
        }
        // While the panel still grows, keep a black margin above the bottom edge, so
        // controls are revealed by the shape instead of being cut in half.
        let reveal = panel && c.h < PANEL_H;
        if reveal {
            c.clip(0, c.h - 22);
        }
        c.blend_from(&layer, (c.w - w) / 2, 0, alpha, DESK);
        if reveal {
            c.unclip();
        }
    }

    fn draw_panel(&mut self, c: &mut Canvas) {
        let rec = self.rec.is_some();
        let starting = self.rec.as_ref().is_some_and(|r| !r.started.load(Relaxed));
        let paused = self.rec.as_ref().is_some_and(|r| r.paused.load(Relaxed));
        let muted = !self.mic || self.rec.as_ref().is_some_and(|r| r.muted.load(Relaxed));
        // The island ignores the light theme on purpose, like the hardware it mimics.
        c.dark = true;
        c.round(0, 0, c.w, c.h, 0, BG);
        c.logo(13, 13);
        let hint = match if c.hover.is_empty() {
            c.focus.as_str()
        } else {
            c.hover.as_str()
        } {
            "open" => Some("Ouvrir NoteAI"),
            "more" if self.expanded => Some("Replier"),
            "more" => Some("Garder ouvert"),
            "exit" => Some("Quitter"),
            "return-studio" => Some("NoteAI"),
            "mic" if muted => Some("Micro coupé"),
            "mic" => Some("Micro actif"),
            "pause" if paused => Some("Reprendre"),
            "pause" => Some("Pause"),
            "discard" => Some("Sans sauvegarder"),
            "record" if rec => Some("Arrêter et garder"),
            _ => None,
        };
        if rec {
            self.capture_light(c, 64, 20);
            c.txt(79, 8, 56, &clock(self.elapsed() as f64), 15, true, TEXT);
        } else {
            c.txt(56, 8, 82, "NoteAI Mini", 14, true, TEXT);
        }
        if let Some(text) = hint {
            c.txt(56, 29, 80, text, 12, false, ACCENT);
        } else if starting {
            c.txt(56, 29, 80, "Démarrage…", 12, false, MUTED);
        } else if rec && !paused && self.store.prefs.snapshots > 0 {
            c.txt(56, 29, 80, "Images · actif", 12, true, WARN);
        } else if rec && !paused {
            for (i, level) in self.meter.iter().step_by(2).take(18).enumerate() {
                let ht = 3 + level / 10;
                c.round(
                    56 + i as i32 * 4,
                    40 - ht / 2,
                    2,
                    ht,
                    1,
                    aurora(i as f32 / 17.),
                );
            }
        } else {
            if !paused {
                c.round(56, 37, 7, 7, 4, if self.busy { ACCENT } else { READY });
            }
            c.txt(
                if paused { 56 } else { 68 },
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
                if paused { HOLD } else { MUTED },
            );
        }
        if rec {
            tool(c, "mic", 134, if muted { "mute" } else { "rec" }, muted);
            tool(
                c,
                "pause",
                168,
                if paused { "play" } else { "pause" },
                false,
            );
        }
        let ready = !self.busy && (self.mic || self.pc);
        if rec {
            let hot = c.hit("record", [206, 12, 64, 36]);
            c.round(206, 12, 64, 36, 18, if hot { REC_HOT } else { REC });
            c.round(217, 26, 8, 8, 2, ON_ACCENT);
            c.mid([227, 12, 39, 36], "Arrêt", 13, true, ON_ACCENT);
        } else {
            capsule(c, "mini-settings", [152, 13, 114, 34], "Réglages", false);
        }
        tool(c, "open", 276, "open", false);
        tool(
            c,
            "more",
            310,
            if self.expanded { "up" } else { "lock" },
            false,
        );
        tool(
            c,
            if rec { "return-studio" } else { "exit" },
            344,
            "exit",
            false,
        );
        c.round(20, 60, 350, 1, 0, LINE);
        if let Some(left) = self.countdown_left() {
            c.mid(
                [0, 70, c.w, 26],
                "L’enregistrement démarre dans",
                14,
                false,
                MUTED,
            );
            // The digit sits in a soft red ring, like a recorder about to start.
            c.round(c.w / 2 - 44, 100, 88, 88, 44, WARN_BG);
            c.round(c.w / 2 - 38, 106, 76, 76, 38, BG);
            c.mid([0, 106, c.w, 76], &left.to_string(), 44, true, TEXT);
            let hot = c.hit("discard", [19, 223, 352, 40]);
            c.round(19, 223, 352, 40, 20, if hot { WARN_BG } else { RAISED });
            c.mid([19, 223, 352, 40], "Annuler", 14, true, WARN);
            return;
        }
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
                    c.round(12, y, 366, 43, 14, RAISED);
                }
                c.round(22, y + 6, 31, 31, 16, if on { ACCENT_BG } else { RAISED });
                c.symbol(icon, [37, y + 21], 17, if on { ACCENT } else { MUTED });
                c.txt(
                    64,
                    y + 10,
                    240,
                    label,
                    15,
                    true,
                    if on { TEXT } else { MUTED },
                );
                source_switch(c, id, 371, y, on, hot);
            }
            let warn = self.store.prefs.snapshots > 0 || !ready;
            let hint = if self.busy {
                "Traitement en cours dans NoteAI…"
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
                22,
                196,
                350,
                hint,
                13,
                false,
                if warn { WARN } else { MUTED },
            );
            if ready {
                capsule(c, "record", [19, 223, 352, 40], "Enregistrer", true);
            } else {
                c.round(19, 223, 352, 40, 20, RAISED);
                c.mid([19, 223, 352, 40], "Enregistrer", 15, true, MUTED);
            }
            return;
        }
        c.txt(22, 67, 190, "Langue du brief", 15, true, TEXT);
        c.round(19, 96, 352, 39, 20, RAISED);
        for (i, id) in ["ary", "fr", "en", "mix"].into_iter().enumerate() {
            let x = 22 + 87 * i as i32;
            let selected = id == self.store.prefs.lang;
            let active = c.hit(&format!("lang:{id}"), [x, 99, 85, 33]);
            if selected || active {
                c.round(x, 99, 85, 33, 17, if selected { SELECTED } else { HOVER });
            }
            let label = if id == "ary" {
                "الدارجة"
            } else {
                lang(id)
            };
            c.mid(
                [x, 99, 85, 33],
                label,
                13,
                selected,
                if selected { TEXT } else { MUTED },
            );
        }
        let heading = if self.live_summary {
            "Brief en direct"
        } else {
            "Transcription en direct"
        };
        c.txt(22, 143, 348, heading, 15, true, TEXT);
        let text = if self.live.trim().is_empty() {
            "La transcription apparaîtra ici dès qu’un passage sera disponible."
        } else {
            &self.live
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
        c.wrap(22, 169, 348, &excerpt, 14, MUTED);
        c.unclip();
        if self.rec.as_ref().is_some_and(|r| r.stop.load(Relaxed)) {
            c.mid(
                [19, 221, 352, 38],
                if self.record_discard {
                    "Suppression…"
                } else {
                    "Finalisation du fichier…"
                },
                13,
                false,
                MUTED,
            );
            return;
        }
        footer(c, "snap", 19, "camera", "Capture");
        footer(c, "marker", 139, "add", "Repère");
        footer(c, "discard", 259, "trash", "Supprimer");
    }
}
