use super::*;

/// Capsule on the black capture card, in the island style. `tone`: 0 neutral,
/// 1 red stop, 2 light start, 3 destructive. "stop" and "dot" draw recorder glyphs.
fn card_button(
    c: &mut Canvas,
    id: &str,
    r: [i32; 4],
    symbol: Option<&'static str>,
    label: &str,
    tone: u8,
) {
    let [x, y, w, h] = r;
    let hot = c.hit(id, r);
    let (bg, fg, icon) = match tone {
        1 => (
            if hot { island::REC_HOT } else { island::REC },
            ON_ACCENT,
            ON_ACCENT,
        ),
        2 => (
            if hot { island::PILL_HOT } else { island::PILL },
            island::PILL_TEXT,
            island::REC,
        ),
        3 => (
            if hot { island::WARN_BG } else { island::RAISED },
            island::WARN,
            island::WARN,
        ),
        _ => (
            if hot { island::HOVER } else { island::RAISED },
            island::TEXT,
            island::TEXT,
        ),
    };
    if id == c.focus {
        c.round(x - 3, y - 3, w + 6, h + 6, (h + 6) / 2, island::ACCENT);
        c.round(x - 1, y - 1, w + 2, h + 2, (h + 2) / 2, island::BG);
    } else if tone == 2 {
        // The start of a capture wears the aurora, as on the site and the phone.
        c.aurora_round(x - 2, y - 2, w + 4, h + 4, (h + 4) / 2);
    }
    c.round(x, y, w, h, h / 2, bg);
    let text = if label.is_empty() {
        0
    } else {
        c.width_of(label, 14, true)
    };
    let icon_w = if symbol.is_some() { 16 } else { 0 };
    let gap = if icon_w > 0 && text > 0 { 9 } else { 0 };
    let start = x + (w - icon_w - gap - text) / 2;
    let mid = y + h / 2;
    match symbol {
        Some("stop") => c.round(start + 3, mid - 5, 10, 10, 2, icon),
        Some("dot") => c.round(start + 2, mid - 6, 12, 12, 6, icon),
        Some(s) => c.symbol(s, [start + 8, mid], 17, icon),
        None => {}
    }
    if text > 0 {
        c.txt(
            start + icon_w + gap,
            mid - 11,
            text + 4,
            label,
            14,
            true,
            fg,
        );
    }
}

/// Source chip on the capture card: lit when the source is on. Returns its width.
fn source_chip(
    c: &mut Canvas,
    id: &str,
    right: i32,
    y: i32,
    icon: &'static str,
    label: &str,
    on: bool,
) -> i32 {
    let w = c.width_of(label, 13, true) + 44;
    let r = [right - w, y, w, 30];
    let hot = c.hit(id, r);
    if c.focus == id {
        c.round(r[0] - 2, y - 2, w + 4, 34, 17, island::ACCENT);
        c.round(r[0], y, w, 30, 15, island::BG);
    }
    let bg = match (on, hot) {
        (true, true) => island::SELECTED,
        (true, false) => island::HOVER,
        (false, true) => island::RAISED,
        (false, false) => island::BG,
    };
    if !on {
        c.round(r[0], y, w, 30, 15, island::LINE);
        c.round(r[0] + 1, y + 1, w - 2, 28, 14, bg);
    } else {
        c.round(r[0], y, w, 30, 15, bg);
    }
    let fg = if on { island::TEXT } else { island::MUTED };
    c.symbol(icon, [r[0] + 19, y + 15], 14, fg);
    c.txt(r[0] + 32, y + 4, w - 36, label, 13, true, fg);
    w
}

/// Row of the "Options" list: icon tile, title, detail, value and chevron.
#[allow(
    clippy::too_many_arguments,
    reason = "Row geometry and content stay explicit"
)]
fn option_row(
    c: &mut Canvas,
    id: Option<&str>,
    [x, y, w]: [i32; 3],
    icon: &'static str,
    title: &str,
    detail: &str,
    value: &str,
) {
    let hot = id.is_some_and(|id| c.hit(id, [x, y, w, 60]));
    if hot {
        c.round(x, y + 2, w, 56, 12, PAPER);
    }
    c.round(x + 12, y + 12, 36, 36, 11, if hot { WHITE } else { SOFT });
    c.symbol(icon, [x + 30, y + 30], 17, INK);
    let vw = if value.is_empty() {
        0
    } else {
        c.width_of(value, 13, false) + 8
    };
    let room = w - 96 - vw;
    c.txt(x + 62, y + 9, room, title, 14, true, INK);
    c.txt(x + 62, y + 31, room, detail, 13, false, DIM);
    if !value.is_empty() {
        c.txt(x + w - 34 - vw, y + 19, vw, value, 13, false, DIM);
    }
    if id.is_some() {
        c.symbol("expand", [x + w - 20, y + 30], 13, DIM);
    }
}

impl Studio {
    pub(super) fn draw_record(&mut self, c: &mut Canvas, x: i32, mut y: i32, size: i32) -> i32 {
        let a = size;
        let rec = self.rec.is_some();
        let starting = self
            .rec
            .as_ref()
            .is_some_and(|ctrl| !ctrl.started.load(Relaxed));
        let paused = self.rec.as_ref().is_some_and(|c| c.paused.load(Relaxed));
        let stopping = self.rec.as_ref().is_some_and(|r| r.stop.load(Relaxed));
        let muted = self.rec.as_ref().is_some_and(|v| v.muted.load(Relaxed));
        let capture = rec && !paused && !starting && !stopping;
        let countdown = self.countdown_left();
        let status = if countdown.is_some() {
            "Démarrage imminent"
        } else if stopping {
            "Finalisation…"
        } else if starting {
            "Démarrage des sources…"
        } else if paused {
            "En pause"
        } else if rec {
            "Enregistrement en cours"
        } else {
            "Prêt à enregistrer"
        };
        // The capture card is a black Live Activity, like the island: status, sources,
        // clock, waveform and every capture control live together on it, in both themes.
        let theme = c.dark;
        c.dark = true;
        let card = 236;
        if theme {
            // A hairline keeps the black card distinct from the dark window.
            c.round(x - 1, y - 1, a + 2, card + 2, 25, island::HOVER);
        }
        c.round(x, y, a, card, 24, island::BG);
        // The aurora rises from the top-right corner, brighter while capturing.
        c.glow(
            [x, y, a, card],
            x + a - 40,
            y - 30,
            320,
            if capture { 0.6 } else { 0.42 },
            island::BG,
        );
        if rec {
            self.capture_light(c, x + 30, y + 35);
        } else {
            let ready = self.mic || self.pc;
            c.round(
                x + 26,
                y + 31,
                8,
                8,
                4,
                if ready { island::READY } else { island::WARN },
            );
        }
        let mut right = x + a - 22;
        for (id, icon, label, on) in [
            ("video", "monitor", "Écran", self.video),
            ("pc", "speaker", "Son du PC", self.pc),
            (
                "mic",
                if muted { "mute" } else { "rec" },
                "Micro",
                self.mic && !muted,
            ),
        ] {
            right -= source_chip(c, id, right, y + 20, icon, label, on) + 8;
        }
        c.txt(
            x + 46,
            y + 23,
            right - x - 54,
            status,
            14,
            true,
            if paused { island::HOLD } else { island::TEXT },
        );
        c.txt(
            x + 24,
            y + 66,
            210,
            &countdown.map_or_else(|| clock(self.elapsed() as f64), |n| format!("{n}…")),
            44,
            true,
            if countdown.is_some() {
                island::LIVE
            } else {
                island::TEXT
            },
        );
        // Waveform: live bars while capturing, a flat line at rest.
        let (wx, ww, mid) = (x + 236, a - 264, y + 92);
        if ww > 80 {
            if rec && !self.meter.is_empty() {
                let n = self.meter.len() as i32;
                let step = ww as f32 / n as f32;
                for (i, level) in self.meter.iter().enumerate() {
                    let height = if capture {
                        4 + (*level).clamp(0, 100) * 56 / 100
                    } else {
                        4
                    };
                    c.round(
                        wx + (i as f32 * step) as i32,
                        mid - height / 2,
                        3,
                        height,
                        2,
                        if capture {
                            aurora(i as f32 / (n - 1).max(1) as f32)
                        } else if paused {
                            island::HOLD
                        } else {
                            island::HOVER
                        },
                    );
                }
            } else {
                c.round(wx, mid - 1, ww, 2, 1, island::LINE);
            }
        }
        let detail = if rec {
            let n = self.pending_items.len();
            let count = match n {
                0 => "aucun repère".to_string(),
                1 => "1 repère ou capture".to_string(),
                _ => format!("{n} repères et captures"),
            };
            format!(
                "{} · {count}",
                if self.video {
                    "Audio et vidéo"
                } else {
                    "Audio uniquement"
                },
            )
        } else if self.video {
            "Audio et vidéo de l’écran principal".to_string()
        } else {
            "Audio uniquement · active Écran pour filmer".to_string()
        };
        c.txt(x + 24, y + 126, a - 48, &detail, 13, false, island::MUTED);
        c.round(x + 24, y + card - 80, a - 48, 1, 0, island::LINE);
        let row = y + card - 62;
        if countdown.is_some() {
            card_button(
                c,
                "discard",
                [x + 20, row, 236, 44],
                Some("exit"),
                "Annuler le démarrage",
                3,
            );
        } else if stopping {
            c.txt(
                x + 24,
                row + 12,
                a - 48,
                if self.record_discard {
                    "Suppression de l’enregistrement…"
                } else {
                    "Finalisation du fichier…"
                },
                14,
                false,
                island::MUTED,
            );
        } else if rec {
            let wide = a >= 660;
            let stop_w = if wide { 224 } else { 122 };
            card_button(
                c,
                "pause",
                [x + 20, row, 44, 44],
                Some(if paused { "play" } else { "pause" }),
                "",
                0,
            );
            card_button(
                c,
                "marker",
                [x + 72, row, 128, 44],
                Some("add"),
                "Repère",
                0,
            );
            card_button(
                c,
                "discard",
                [x + 208, row, 138, 44],
                Some("trash"),
                "Supprimer",
                3,
            );
            card_button(
                c,
                "record",
                [x + a - 20 - stop_w, row, stop_w, 44],
                Some("stop"),
                if wide {
                    "Arrêter et enregistrer"
                } else {
                    "Arrêter"
                },
                1,
            );
        } else {
            card_button(
                c,
                "record",
                [x + 20, row, 236, 44],
                Some("dot"),
                "Démarrer la capture",
                2,
            );
            card_button(
                c,
                "diagnose",
                [x + 266, row, 190, 44],
                Some("speaker"),
                "Tester les sources",
                0,
            );
            let hint = if self.store.prefs.countdown {
                "Décompte de 3 s · Ctrl+Maj+Fin pour arrêter"
            } else {
                "Ctrl+Maj+Fin pour arrêter"
            };
            let hw = c.width_of(hint, 12, false);
            if a - 500 >= hw {
                c.txt(
                    x + a - 24 - hw,
                    row + 12,
                    hw + 4,
                    hint,
                    12,
                    false,
                    island::MUTED,
                );
            }
        }
        c.dark = theme;
        y += card + 28;

        // Options: one list of rows instead of loose buttons.
        c.txt(x, y, a, "Options de capture", 17, true, INK);
        y += 36;
        let images = ["Manuelles", "Périodiques", "Scènes", "Fenêtre active"]
            [self.store.prefs.snapshots.min(3)];
        let micro = if self.store.prefs.microphone_name.is_empty() {
            "Micro par défaut".to_string()
        } else {
            self.store.prefs.microphone_name.clone()
        };
        let mut rows: Vec<(Option<&str>, &'static str, &str, &str, &str)> = vec![];
        rows.push((
            (!rec).then_some("snap-settings"),
            "camera",
            "Images pendant la capture",
            if rec && self.store.prefs.snapshots > 0 {
                "Images automatiques actives"
            } else {
                "Captures d’écran jointes à la réunion"
            },
            images,
        ));
        rows.push((
            Some("snap"),
            "monitor",
            "Capture PNG maintenant",
            "Image de l’écran · Ctrl+Maj+P",
            "",
        ));
        rows.push((
            Some("folder"),
            "open",
            "Dossier des médias",
            "Fichiers audio, vidéo et images",
            "",
        ));
        if !rec {
            rows.push((
                Some("page:prefs"),
                "prefs",
                "Réglages de capture",
                "Micro, décompte et arrêt automatique",
                &micro,
            ));
        }
        let h = rows.len() as i32 * 60 + 12;
        c.panel(x, y, a, h);
        for (k, (id, icon, title, detail, value)) in rows.into_iter().enumerate() {
            let ry = y + 6 + k as i32 * 60;
            if k > 0 {
                c.round(x + 68, ry, a - 84, 1, 0, FAINT);
            }
            option_row(c, id, [x + 6, ry, a - 12], icon, title, detail, value);
        }
        y += h + 18;

        if rec && !self.live_transcript.is_empty() {
            let inner = a - 40;
            let mut h = 22;
            let summary = self.live_summary && !self.live.is_empty();
            if summary {
                h += 30 + c.measure(inner, &self.live, 14) + 16;
            }
            h += 30 + c.measure(inner, &self.live_transcript, 14) + 14;
            c.panel(x, y, a, h);
            let mut ty = y + 18;
            if summary {
                c.txt(x + 20, ty, inner, "Brief en direct", 14, true, INK);
                ty += 30 + c.wrap(x + 20, ty + 30, inner, &self.live, 14, DIM) + 16;
            }
            c.txt(
                x + 20,
                ty,
                inner,
                "Transcription en direct · provisoire",
                14,
                true,
                INK,
            );
            c.wrap(x + 20, ty + 30, inner, &self.live_transcript, 14, INK);
            y += h + 18;
        } else {
            let note = if self.live.is_empty() {
                "Préviens les participants. L’analyse en direct utilise les modèles déjà installés. L’enregistrement reste disponible sans IA."
            } else {
                self.live.as_str()
            };
            c.symbol("lock", [x + 9, y + 11], 14, DIM);
            y += c.wrap(x + 26, y, a - 26, note, 13, DIM) + 22;
        }
        if !rec {
            c.txt(x, y + 3, a - 153, "Derniers enregistrements", 17, true, INK);
            c.button("page:all", [x + a - 141, y, 141, 32], "Mes réunions", 0);
            y += 46;
            y += self.recording_list(c, x, y, a, 5);
        }
        y
    }
}
