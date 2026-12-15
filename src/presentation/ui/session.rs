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
        let mut size = if compact { 34 } else { 40 };
        let title = p.name();
        let date = format!("@{}", room.date());
        while size > 34
            && c.width_of(title, size, true) + 10 + c.width_of(&date, size, true) > width
        {
            size -= 1;
        }
        let tw = c.width_of(title, size, true);
        let time = room.when.format("%H:%M").to_string();
        let date_width = c.width_of(&date, size, true);
        let scroll_top = 71;
        let bottom = end - 75;
        c.clip(scroll_top, bottom);
        let y = (if self.expanded_note {
            82
        } else if compact {
            96
        } else {
            (c.h * 22 / 100).clamp(132, 202)
        }) - self.scroll;
        let line = if compact { 42 } else { 48 };
        let mut cy = y;
        let mut date_x = x + tw + 10;
        if tw + date_width + 10 > width {
            date_x = x;
            cy += line;
        }
        c.hit("title", [x, y, tw.min(width), line]);
        c.txt(x, y, width, title, size, true, INK);
        c.hit(
            "session:date",
            [date_x, cy, date_width.min(right - date_x), line],
        );
        c.txt(date_x, cy, right - date_x, &date, size, true, dim);
        let mut time_x = date_x + date_width + 12;
        if time_x + c.width_of(&time, size, true) > right || (!compact && cy == y) {
            time_x = x;
            cy += line;
        }
        c.hit("session:hour", [time_x, cy, right - time_x, line]);
        c.txt(time_x, cy, right - time_x, &time, size, true, dim);
        let cy = cy + line + if compact { 15 } else { 22 };
        let transcript = self.transcript_view;
        let recording = self.rec.is_some();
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
        let card_h = 171 + input_h;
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
        let btn = if recording { 107 } else { 178 };
        let bx = right - 17 - btn;
        c.tool(
            "session:expand",
            if self.expanded_note { "open" } else { "out" },
            bx - 62,
            y + 68,
            DIM,
        );
        c.tool("session:setup", "prefs", bx - 33, y + 68, DIM);
        let busy = self.busy && !recording;
        let hot = !busy && c.hit("session:record", [bx, y + 69, btn, 29]);
        let bg = if recording {
            0xbd3934
        } else if busy {
            SOFT
        } else if hot || !c.dark {
            PINE
        } else {
            0x2383df
        };
        c.round(bx, y + 69, btn, 29, 6, bg);
        let label = if recording {
            "Arrêter"
        } else if busy {
            "Traitement…"
        } else if self.installed.0 {
            "Démarrer la transcription"
        } else {
            "Enregistrer l’audio"
        };
        c.mid(
            [bx, y + 69, btn, 29],
            label,
            14,
            true,
            if busy { DIM } else { WHITE },
        );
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
            lang(&self.store.prefs.speech),
            13,
            true,
            INK,
        );
        c.symbol("down", [x + 157, foot], 14, DIM);
        c.round(x + 176, foot - 8, 1, 16, 0, FAINT);
        c.txt(
            x + 190,
            foot - 11,
            width - 274,
            "Assure-toi que les participants ont donné leur accord.",
            13,
            false,
            dim,
        );
        let muted = !self.mic
            || self
                .rec
                .as_ref()
                .is_some_and(|ctrl| ctrl.muted.load(Relaxed));
        c.tool(
            "mic",
            if muted { "mute" } else { "rec" },
            right - 75,
            foot - 15,
            if muted { RED } else { DIM },
        );
        c.tool("session:clip", "copy", right - 44, foot - 15, DIM);
        let mut last = y + card_h;
        if !p.meetings.is_empty() {
            last += 10;
            documents::item(
                c,
                [x + 6, last, width - 12],
                "session:archive-view",
                "audio",
                "Enregistrements de la page",
                "Ouvrir une réunion",
            );
            last += 43;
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
        let y = end - 61;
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
            if hot { 0xe7e7e4 } else { SOFT },
        );
        c.mid([left + bar - 146, y + 9, 136, 32], outline, 14, true, INK);
    }
}
