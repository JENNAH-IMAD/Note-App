use super::*;
impl Studio {
    pub(super) fn player_panel(&self, c: &mut Canvas, x: i32, mut y: i32, w: i32, end: i32) -> i32 {
        let s = &self.deck.state;
        let duration = if s.duration > 0 {
            s.duration
        } else {
            self.m().duration_ms
        };
        let ratio = (s.ms as f64 / duration.max(1) as f64).clamp(0., 1.);
        let video = s.video
            || !s.ready
                && self
                    .m()
                    .media
                    .as_deref()
                    .is_some_and(media::player::video_path);
        let accent = INK;
        let bg = if c.dark { 0x242526 } else { 0xf4f6f8 };
        let border = if c.dark { 0x34373a } else { 0xe4e8ed };
        let label = if s.error {
            "Lecture indisponible"
        } else if video {
            "Partage d’écran"
        } else {
            "Enregistrement audio"
        };
        let head = y;
        c.symbol(
            if video { "camera" } else { "audio" },
            [x + 11, y + 14],
            19,
            accent,
        );
        c.txt(
            x + 29,
            y + 2,
            w - if video { 205 } else { 138 },
            label,
            15,
            true,
            INK,
        );
        if video && !s.error {
            c.button(
                "deck:large",
                [x + w - 176, y - 1, 85, 30],
                if self.deck.large {
                    "Réduire"
                } else {
                    "Agrandir"
                },
                2,
            );
        }
        let open = [x + w - 91, y - 1, 91, 30];
        if c.hit("media-open", open) {
            c.round(open[0], open[1], open[2], open[3], 6, SOFT);
        }
        c.mid(open, "Ouvrir  ↗", 13, true, accent);
        y += 37;
        if s.error {
            y += c.wrap(
                x,
                y,
                w,
                "Vérifie le fichier ou ouvre-le dans le lecteur Windows.",
                14,
                DIM,
            ) + 14;
            return y;
        }
        let vw = if self.deck.large {
            w.min((end - head - 115).max(100) * 16 / 9)
        } else {
            w.min((end - head - 303).max(103) * 16 / 9).min(720)
        };
        let picture = if video { vw * 9 / 16 } else { 0 };
        let h = picture + 72;
        c.round(x, y, w, h, 12, border);
        c.round(x + 1, y + 1, w - 2, h - 2, 11, bg);
        if video {
            let frame_w = vw.min(w - 4);
            c.round(x + 2, y + 2, w - 4, picture + 3, 9, 0x101113);
            if let Some(bytes) = &s.frame {
                c.video_frame(x + (w - frame_w) / 2, y + 3, frame_w, bytes);
            } else {
                c.mid(
                    [x, y + 3, w, picture],
                    if self.ff.is_none() {
                        "Aperçu vidéo · FFmpeg requis"
                    } else {
                        "Chargement de la vidéo…"
                    },
                    14,
                    false,
                    ON_ACCENT,
                );
            }
            if c.hit("deck:screen", [x, y, w, picture]) && !s.playing && s.frame.is_some() {
                let cx = x + w / 2;
                let cy = y + picture / 2;
                c.round(cx - 23, cy - 23, 46, 46, 23, 0x000000);
                c.symbol("play", [cx, cy], 24, ON_ACCENT);
            }
            y += picture;
        }
        let cy = y + 36;
        let hot = c.hit("deck:toggle", [x + 10, cy - 21, 42, 42]);
        c.round(
            x + 11,
            cy - 20,
            40,
            40,
            20,
            // Island ink: black in light mode, white in dark mode.
            match (c.dark, hot) {
                (false, false) => INK,
                (false, true) => 0x3a3a3c,
                (true, false) => 0xe8e8ed,
                (true, true) => 0xfefefe,
            },
        );
        c.symbol(
            if s.playing { "pause" } else { "play" },
            [x + 31, cy],
            21,
            if c.dark { 0x111113 } else { ON_ACCENT },
        );
        let wide = w >= 486;
        let a = x + if wide { 149 } else { 64 };
        if wide {
            for (offset, id, t) in [(57, "deck:back", "−10"), (100, "deck:forward", "+10")] {
                let r = [x + offset, cy - 16, 40, 32];
                if c.hit(id, r) {
                    c.round(r[0], r[1], 40, 32, 6, FAINT);
                }
                c.mid(r, t, 13, true, INK);
            }
        }
        let b = x + w - 155;
        let span = (b - a).max(28);
        let fill = (span as f64 * ratio) as i32;
        let hot = c.hit("deck:seek", [a, cy - 20, span, 40]);
        let rest = if c.dark { 0x555b63 } else { 0xbcc6d0 };
        if !video && !s.peaks.is_empty() {
            let n = (span / 4).max(1) as usize;
            for i in 0..n {
                let from = i * s.peaks.len() / n;
                let to = ((i + 1) * s.peaks.len() / n).max(from + 1);
                let peak = s.peaks[from..to].iter().copied().fold(0f32, f32::max);
                let bar = 2 + (peak.sqrt() * 16.) as i32;
                let dx = i as i32 * 4;
                c.round(
                    a + dx,
                    cy - bar,
                    2,
                    bar * 2,
                    1,
                    if dx <= fill { accent } else { rest },
                );
            }
        } else {
            c.round(a, cy - 2, span, 4, 2, rest);
            if fill > 0 {
                c.round(a, cy - 2, fill, 4, 2, accent);
            }
        }
        let r = if hot { 7 } else { 5 };
        c.round(a + fill - r, cy - r, r * 2, r * 2, r, accent);
        let t = if !s.ready {
            "Chargement…".into()
        } else {
            format!(
                "{} / {}",
                clock(s.ms as f64 / 1000.),
                clock(duration as f64 / 1000.)
            )
        };
        c.mid([b + 4, cy - 16, 111, 32], &t, 12, true, INK);
        c.tool(
            "deck:mute",
            if s.muted { "silence" } else { "speaker" },
            x + w - 39,
            cy - 15,
            if s.muted { RED } else { INK },
        );
        y + 88
    }
    pub(super) fn transcript_tools(&self, c: &mut Canvas, x: i32, y: i32, w: i32) -> i32 {
        let media = self.m().media.is_some();
        let narrow = w < 345;
        c.txt(
            x,
            y + 4,
            if narrow { w } else { w - 262 },
            if w < 425 { "Texte" } else { "Transcription" },
            16,
            true,
            INK,
        );
        let mut right = x + w;
        let by = y + if narrow { 35 } else { 0 };
        for (id, title, bw) in [
            (
                "transcribe",
                if self.m().transcript.is_empty() {
                    "Transcrire"
                } else {
                    "Retranscrire"
                },
                102,
            ),
            ("copy", "Copier", 70),
            ("paste", "Modifier", 77),
        ] {
            if id == "transcribe" && !media {
                continue;
            }
            right -= bw;
            c.button(
                id,
                [right, by, bw, 30],
                title,
                if id == "transcribe" { 2 } else { 0 },
            );
            right -= 6;
        }
        by + 43
    }
    pub(super) fn transcript_rows(&mut self, c: &mut Canvas, x: i32, mut y: i32, w: i32) -> i32 {
        let origin = y + self.scroll - 43;
        let mut follow = None;
        let m = self.m();
        let state = &self.deck.state;
        let mut rows: Vec<_> = m.items.iter().filter(|v| v.kind == "segment").collect();
        rows.sort_by_key(|r| r.start);
        let active = rows.iter().rposition(|r| r.start <= state.ms);
        let accent = INK;
        let mut slot = None;
        for (i, row) in rows.into_iter().enumerate() {
            let from = row.start / 40000 * 40000;
            if slot != Some(from) {
                slot = Some(from);
                let duration = m.duration_ms.max(state.duration);
                let until = if duration > from {
                    duration.min(from + 40000)
                } else {
                    from + 40000
                };
                let t = format!(
                    "{}  –  {}",
                    clock(from as f64 / 1000.),
                    clock(until as f64 / 1000.)
                );
                let hot = m.media.is_some() && c.hit(&format!("jump-slot:{from}"), [x, y, 119, 26]);
                c.txt(x, y + 2, 118, &t, 13, true, if hot { accent } else { DIM });
                c.round(x + 119, y + 13, w - 119, 1, 0, FAINT);
                y += 33;
            }
            let selected = active == Some(i)
                && state.ready
                && state.ms < row.end.unwrap_or(row.start.saturating_add(40000));
            let text = row.corrected.as_ref().unwrap_or(&row.text);
            let h = c.measure(w - 82, text, 15) + 40;
            if selected && state.playing && self.deck.followed != Some(row.start) {
                follow = Some((row.start, y, h));
            }
            if y + h < origin || y > c.h {
                y += h + 5;
                continue;
            }
            let hot = m.media.is_some() && c.hit(&format!("deck:{}", row.start), [x, y, w, h]);
            if hot || selected {
                c.round(
                    x,
                    y,
                    w,
                    h,
                    7,
                    if selected {
                        if c.dark {
                            0x1c3044
                        } else {
                            0xeaf4ff
                        }
                    } else {
                        PAPER
                    },
                );
                c.round(x, y + 6, 3, h - 12, 2, accent);
            }
            c.txt(
                x + 10,
                y + 7,
                56,
                &clock(row.start as f64 / 1000.),
                13,
                true,
                accent,
            );
            c.txt(
                x + 71,
                y + 6,
                w - 82,
                if row.speaker.is_empty() {
                    "Audio"
                } else {
                    &row.speaker
                },
                14,
                true,
                INK,
            );
            c.wrap(x + 71, y + 29, w - 82, text, 15, INK);
            y += h + 5;
        }
        if let Some((at, py, height)) = follow {
            self.deck.followed = Some(at);
            if py < origin || py + height > c.h - 48 {
                let next = (self.scroll + py - origin - 10).clamp(0, self.max_scroll);
                if next != self.scroll {
                    y += self.scroll - next;
                    self.scroll = next;
                    host::redraw(self.main);
                }
            }
        }
        y + 10
    }
}
