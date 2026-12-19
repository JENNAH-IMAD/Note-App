use super::*;

impl Studio {
    pub(super) fn draw_session(&mut self, c: &mut Canvas, x: i32, width: i32, end: i32) {
        let p = &self.store.pages[self.doc];
        let room = p.session.as_ref().expect("session page");
        let right = x + width;
        let dim = if c.dark { 0x989895 } else { DIM };
        let weak = if c.dark { 0x878785 } else { DIM };
        let border = if c.dark { 0x303030 } else { 0xe2e2df };
        let compact = c.h < 720;
        let recording = self.rec.is_some();
        let paused = self.rec.as_ref().is_some_and(|r| r.paused.load(Relaxed));
        let muted = self.rec.as_ref().is_some_and(|r| r.muted.load(Relaxed));
        let accent = if c.dark { 0x64b3ff } else { PINE };
        let title_y = if compact { 92 } else { 106 };
        c.hit("title", [x, title_y, width - 246, 40]);
        c.txt(x, title_y, width - 246, p.name(), 28, true, INK);
        c.button(
            "session:date",
            [right - 236, title_y + 4, 165, 31],
            &room.date(),
            0,
        );
        c.button(
            "session:hour",
            [right - 64, title_y + 4, 64, 31],
            &room.when.format("%H:%M").to_string(),
            0,
        );
        let bar_y = title_y + if compact { 48 } else { 58 };
        let busy = self.busy && !recording;
        let mut sx = x;
        for (id, icon, label, on, sw) in [
            (
                "mic",
                if muted { "mute" } else { "rec" },
                "Micro",
                self.mic && !muted,
                103,
            ),
            ("pc", "speaker", "Son du PC", self.pc, 130),
            ("video", "camera", "Écran", self.video, 105),
        ] {
            let enabled = !self.busy || (recording && id == "mic" && self.mic);
            let hot = enabled && c.hit(id, [sx, bar_y, sw, 38]);
            let fg = if on { accent } else { DIM };
            c.round(
                sx,
                bar_y,
                sw,
                38,
                8,
                if hot {
                    accent
                } else if on {
                    if c.dark {
                        0x305575
                    } else {
                        0xbad9f7
                    }
                } else {
                    border
                },
            );
            c.round(
                sx + 1,
                bar_y + 1,
                sw - 2,
                36,
                7,
                if on {
                    if c.dark {
                        0x1a3045
                    } else {
                        0xeaf4ff
                    }
                } else {
                    PAPER
                },
            );
            c.symbol(icon, [sx + 18, bar_y + 19], 17, fg);
            c.txt(sx + 33, bar_y + 7, sw - 52, label, 14, on, fg);
            c.round(
                sx + sw - 17,
                bar_y + 16,
                7,
                7,
                4,
                if on { accent } else { weak },
            );
            sx += sw + 7;
        }
        if !recording {
            if !busy {
                c.button("diagnose", [sx, bar_y, 88, 38], "Tester", 0);
            } else {
                c.round(sx, bar_y, 88, 38, 6, SOFT);
                c.mid([sx, bar_y, 88, 38], "Tester", 13, false, DIM);
            }
        } else {
            c.button(
                "pause",
                [sx, bar_y, 88, 38],
                if paused { "Reprendre" } else { "Pause" },
                2,
            );
        }
        let btn = if width < 730 { 139 } else { 170 };
        let bx = right - btn;
        let mut lead = sx + 88;
        // Throw the capture away without saving it, when the bar has room.
        if recording && bx - (lead + 112) >= 90 {
            c.button("discard", [lead + 8, bar_y, 104, 38], "Supprimer", 3);
            lead += 112;
        }
        if recording {
            let start = (lead + bx) / 2 - 36;
            self.capture_light(c, start + 10, bar_y + 19);
            c.mid(
                [start + 22, bar_y, 52, 38],
                &clock(self.elapsed() as f64),
                13,
                true,
                INK,
            );
        } else if bx - sx > 148 {
            c.tool("page:rec", "prefs", sx + 99, bar_y + 4, DIM);
        }
        if busy {
            c.round(bx, bar_y, btn, 38, 6, SOFT);
            c.symbol("clock", [bx + 18, bar_y + 19], 16, accent);
            c.mid([bx + 25, bar_y, btn - 29, 38], "Traitement…", 14, true, INK);
        } else {
            c.button(
                "session:record",
                [bx, bar_y, btn, 38],
                if recording { "Arrêter" } else { "Enregistrer" },
                if recording { 3 } else { 1 },
            );
        }
        let scroll_top = bar_y + 51;
        let bottom = end - if compact { 57 } else { 72 };
        c.clip(scroll_top, bottom);
        let cy = scroll_top + 2 - self.scroll;
        let transcript = self.transcript_view;
        let actual = if transcript {
            self.session_text()
        } else {
            &room.notes
        };
        let fallback = if !transcript {
            "Prends des notes pendant la réunion…"
        } else if self.record_doc == Some(self.doc) {
            "La transcription apparaîtra ici au fil de la réunion."
        } else if p.meetings.is_empty() {
            "Démarre l’enregistrement pour transcrire la réunion."
        } else {
            "Ouvre la réunion pour préparer ou relancer la transcription."
        };
        let content = if actual.is_empty() { fallback } else { actual };
        let text_h = c.measure(width - 50, content, 16);
        let input_h = (text_h + 10).max(if self.expanded_note {
            (bottom - cy - 175).max(130)
        } else if compact {
            51
        } else {
            66
        });
        let card_h = 165 + input_h;
        let radius = 15;
        c.round(x, cy, width, card_h, radius, border);
        c.round(x + 1, cy + 1, width - 2, card_h - 2, radius - 1, WHITE);
        c.round(x, cy + 50, width, 1, 0, border);
        let y = cy;
        if c.hit("session:date:icon", [x + 14, y + 9, 49, 32]) {
            c.round(x + 14, y + 9, 49, 32, 5, SOFT);
        }
        c.symbol("calendar", [x + 30, y + 25], 20, INK);
        c.symbol("down", [x + 51, y + 25], 14, DIM);
        let title = if room.name.is_empty() {
            "Nouvelle réunion"
        } else {
            &room.name
        };
        let label_w = (c.width_of(title, 20, true) + 9).min(width - 212);
        if c.hit("session:name", [x + 63, y + 7, label_w, 36]) {
            c.round(x + 63, y + 7, label_w, 36, 5, SOFT);
        }
        c.txt(
            x + 66,
            y + 11,
            label_w - 4,
            title,
            20,
            true,
            if room.name.is_empty() { weak } else { INK },
        );
        let people = x + label_w + 74;
        let hot = c.hit(
            "session:people",
            [people - 4, y + 9, right - people - 8, 33],
        );
        c.round(people + 15, y + 11, 28, 28, 14, border);
        c.round(
            people + 16,
            y + 12,
            26,
            26,
            13,
            if hot { SOFT } else { WHITE },
        );
        c.symbol("add", [people + 32, y + 25], 15, DIM);
        c.round(people, y + 11, 28, 28, 14, border);
        c.round(people + 1, y + 12, 26, 26, 13, WHITE);
        c.symbol("person", [people + 14, y + 25], 18, DIM);
        if !room.participants.is_empty() {
            c.txt(
                people + 52,
                y + 14,
                right - people - 63,
                &room.participants,
                13,
                false,
                DIM,
            );
        }
        for (dx, id, ic, name, ww, on) in [
            (17, "session:notes", "pen", "Notes", 91, !transcript),
            (
                117,
                "session:transcript",
                "audio",
                "Transcription",
                133,
                transcript,
            ),
        ] {
            let hot = c.hit(id, [x + dx, y + 67, ww, 32]);
            if on || hot {
                c.round(x + dx, y + 67, ww, 32, 16, SOFT);
            }
            let fg = if on { INK } else { DIM };
            c.symbol(ic, [x + dx + 23, y + 83], 17, fg);
            c.txt(x + dx + 38, y + 71, ww - 40, name, 14, on, fg);
        }
        c.tool(
            "session:expand",
            if self.expanded_note { "open" } else { "out" },
            right - 49,
            y + 67,
            DIM,
        );
        c.tool("session:clip", "copy", right - 84, y + 67, DIM);
        c.button("duplicate", [right - 183, y + 68, 91, 30], "Dupliquer", 0);
        c.button("archive", [right - 280, y + 68, 90, 30], "Supprimer", 3);
        if !transcript {
            c.hit("session:body", [x + 25, y + 117, width - 50, input_h]);
        }
        c.wrap(
            x + 25,
            y + 118,
            width - 50,
            content,
            16,
            if actual.is_empty() { weak } else { INK },
        );
        let foot = y + card_h - 35;
        if c.hit("session:language", [x + 13, foot - 14, 158, 30]) {
            c.round(x + 13, foot - 14, 158, 30, 5, SOFT);
        }
        c.txt(x + 19, foot - 11, 63, "Langue", 13, false, dim);
        c.txt(
            x + 84,
            foot - 11,
            65,
            if self.store.prefs.speech == "ary" {
                "Darija"
            } else {
                lang(&self.store.prefs.speech)
            },
            13,
            true,
            INK,
        );
        c.symbol("down", [x + 157, foot], 14, DIM);
        c.round(x + 176, foot - 8, 1, 16, 0, FAINT);
        c.txt(
            x + 190,
            foot - 11,
            width - 225,
            "Assure-toi que les participants ont donné leur accord.",
            13,
            false,
            dim,
        );
        let mut last = y + card_h + 18;
        let recent = self.store.recent_media();
        let linked: Vec<_> = recent
            .iter()
            .copied()
            .filter(|(_, m)| p.meetings.contains(&m.id))
            .collect();
        let title = if linked.is_empty() {
            "Derniers enregistrements"
        } else {
            "Enregistrements de cette note"
        };
        c.txt(x, last + 2, width - 176, title, 16, true, INK);
        c.button(
            "page:home",
            [right - 152, last, 152, 30],
            "Toutes les réunions",
            2,
        );
        last += 39;
        if recent.is_empty() {
            c.txt(
                x,
                last,
                width,
                "Tes prochaines captures audio et vidéo apparaîtront ici.",
                14,
                false,
                DIM,
            );
            last += 35;
        }
        let rows = if linked.is_empty() {
            recent.into_iter().take(4).collect()
        } else {
            linked
        };
        for (i, m) in rows {
            last += self.recording_row(c, x, last, width, i, m);
        }
        for (id, child) in self
            .store
            .pages
            .iter()
            .enumerate()
            .filter(|(_, d)| d.parent == Some(self.doc) && !d.trashed)
        {
            documents::item(
                c,
                [x + 6, last, width - 12],
                &format!("doc:{id}"),
                "file",
                child.name(),
                "Sous-page",
            );
            last += 39;
        }
        c.unclip();
        self.max_scroll = (last + self.scroll - bottom + 9).max(0);
        if self.scroll > self.max_scroll {
            self.scroll = self.max_scroll;
            host::redraw(self.main);
        }
        if self.max_scroll > 0 {
            let track = bottom - scroll_top;
            let h = (track * track / (track + self.max_scroll)).max(20);
            c.round(
                c.w - 9,
                scroll_top + (track - h) * self.scroll / self.max_scroll,
                5,
                h,
                2,
                if c.dark { 0x555555 } else { 0xbdbdbd },
            );
        }
        let bar = (width - 62).clamp(440, 642);
        let left = x + (width - bar) / 2;
        let y = end - if compact { 53 } else { 61 };
        let outline = if room.notes.is_empty() {
            "Créer un plan"
        } else {
            "Ajouter un plan"
        };
        let hot = c.hit("session:ask", [left, y, bar - 150, 50]);
        c.round(
            left,
            y,
            bar,
            50,
            25,
            if hot {
                DIM
            } else {
                if c.dark {
                    0x393939
                } else {
                    0xdadad8
                }
            },
        );
        c.round(left + 1, y + 1, bar - 2, 48, 24, WHITE);
        c.symbol("memory", [left + 28, y + 25], 16, DIM);
        c.txt(
            left + 49,
            y + 13,
            bar - 213,
            "Poser une question",
            14,
            false,
            weak,
        );
        let hot = c.hit("session:outline", [left + bar - 146, y + 9, 136, 32]);
        c.round(
            left + bar - 146,
            y + 9,
            136,
            32,
            16,
            if hot { 0xe3e6ee } else { SOFT },
        );
        c.mid([left + bar - 146, y + 9, 136, 32], outline, 14, true, INK);
    }
}
