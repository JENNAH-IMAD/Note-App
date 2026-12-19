pub(crate) mod chat;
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
    source_switch(c, id, x + w, y, on, hot);
}
/// Switch: the knob slides with a spring and the track fades to its colour.
fn source_switch(c: &mut Canvas, id: &str, right: i32, y: i32, on: bool, hot: bool) {
    let left = right - 42;
    let knob = c.glide_x(
        &format!("switch:{id}"),
        [left + if on { 19 } else { 0 }, y + 13, 18, 18],
    );
    let lit = if hot { PINE_HOT } else { PINE };
    let off = if c.dark { 0x636363 } else { 0x898985 };
    let progress = ((knob[0] - left) as f32 / 19.).clamp(0., 1.);
    c.round(right - 45, y + 10, 43, 24, 12, mix(off, lit, progress));
    c.round(knob[0], knob[1], 18, 18, 9, ON_ACCENT);
}
/// The choice of a segmented control, drawn under its labels: a black capsule
/// (raised grey in the dark theme) that glides to a new choice. Returns where
/// it is this frame.
fn segment_pill(c: &mut Canvas, group: &str, r: [i32; 4]) -> [i32; 4] {
    let r = c.glide_x(&format!("segment:{group}"), r);
    let bg = if c.dark { 0x4a4a4e } else { 0x1d1d1e };
    c.round(r[0], r[1], r[2], r[3], r[3] / 2, bg);
    r
}
/// Segment of a segmented control, over the choice capsule `pill`; the hovered
/// option gets a soft capsule.
fn segment(c: &mut Canvas, id: &str, r: [i32; 4], label: &str, on: bool, pill: [i32; 4]) {
    let hot = c.hit(id, r);
    let center = r[0] + r[2] / 2;
    let under = center >= pill[0] && center < pill[0] + pill[2];
    if c.focus == id {
        c.round(r[0] - 2, r[1] - 2, r[2] + 4, r[3] + 4, (r[3] + 4) / 2, PINE);
        if under {
            let bg = if c.dark { 0x4a4a4e } else { 0x1d1d1e };
            c.round(r[0], r[1], r[2], r[3], r[3] / 2, bg);
        }
    }
    if !under && (hot || c.focus == id) {
        let bg = if c.dark { 0x343437 } else { 0xe4e4e8 };
        c.round(r[0], r[1], r[2], r[3], r[3] / 2, bg);
    }
    c.mid(r, label, 13, on, if under { ON_ACCENT } else { INK });
}
/// Unavailable action: a flat capsule with muted text and no click zone.
fn disabled(c: &mut Canvas, r: [i32; 4], label: &str) {
    c.round(r[0], r[1], r[2], r[3], r[3] / 2, SOFT);
    c.mid(r, label, 13, true, DIM);
}
/// Small status badge: tinted capsule with bold text. `tone`: 0 neutral, 1 success,
/// 2 warning, 3 error. Returns its width.
fn badge(c: &mut Canvas, right: i32, y: i32, label: &str, tone: u8) -> i32 {
    let w = c.width_of(label, 12, true) + 20;
    let (bg, fg) = match (tone, c.dark) {
        (1, false) => (0xe3f5ea, 0x116432),
        (1, true) => (0x1d3a28, 0x6fdc95),
        (2, false) => (0xfdf0dc, 0x8a4f0c),
        (2, true) => (0x45331a, 0xffc982),
        (3, false) => (0xfde8e6, 0xa8322a),
        (3, true) => (0x4a2125, 0xff9b93),
        (_, false) => (0xefeff2, 0x55555b),
        (_, true) => (0x323235, 0xc0c0c6),
    };
    c.round(right - w, y, w, 24, 12, bg);
    c.mid([right - w, y, w, 24], label, 12, true, fg);
    w
}
/// Island notification timing, in seconds: spring open, hold, fold back.
const TOAST_IN: f32 = 0.45;
const TOAST_HOLD: f32 = 3.2;
const TOAST_OUT: f32 = 0.35;
/// Dynamic Island palette. Always dark, whatever the theme. None of these values is
/// remapped by `theme`, so they render identically in light and dark mode.
mod island {
    /// Unfolded panel size, in logical pixels.
    pub const PANEL_W: i32 = 390;
    pub const PANEL_H: i32 = 276;
    /// Backdrop outside the island shape, only visible in previews.
    pub const DESK: u32 = 0x2c2c2e;
    pub const BG: u32 = 0x000000;
    pub const RAISED: u32 = 0x1c1c1f;
    pub const LINE: u32 = 0x2a2a2d;
    pub const HOVER: u32 = 0x3a3a3d;
    pub const SELECTED: u32 = 0x58585d;
    pub const TEXT: u32 = 0xf5f5f6;
    pub const MUTED: u32 = 0x98989e;
    pub const ACCENT: u32 = 0x8e80ff;
    pub const ACCENT_BG: u32 = 0x262242;
    pub const REC: u32 = 0xd70015;
    pub const REC_HOT: u32 = 0xb00012;
    pub const LIVE: u32 = 0xff453a;
    pub const HOLD: u32 = 0xff9f0a;
    pub const READY: u32 = 0x30d158;
    pub const WARN: u32 = 0xff6961;
    pub const WARN_BG: u32 = 0x3b1416;
    /// Light capsule for the main "Enregistrer" action, with dark text.
    pub const PILL: u32 = 0xe9e9ee;
    pub const PILL_HOT: u32 = 0xfdfdfe;
    pub const PILL_TEXT: u32 = 0x111113;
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
            if count > 0 { INK } else { DIM },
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
    /// Black capsule shared by the main window and Mini Studio: the capture is always
    /// shown the same way, whatever the theme. Keeps the "pause" and "record" commands.
    fn capture_island(&self, c: &mut Canvas, x: i32, y: i32, w: i32, h: i32) {
        let Some(ctrl) = &self.rec else { return };
        let paused = ctrl.paused.load(Relaxed);
        let starting = !ctrl.started.load(Relaxed);
        let theme = c.dark;
        c.dark = true;
        let mid = y + h / 2;
        c.round(x, y, w, h, h / 2, island::BG);
        self.capture_light(c, x + 19, mid);
        let time = if starting {
            "···".to_string()
        } else {
            clock(self.elapsed() as f64)
        };
        c.txt(x + 33, mid - 11, 54, &time, 14, true, island::TEXT);
        for (i, level) in self.meter.iter().rev().take(12).enumerate() {
            let height = if paused || starting {
                4
            } else {
                4 + ((*level).clamp(0, 100) / 12) * 2
            }
            .min(h - 12);
            c.round(
                x + 92 + (11 - i as i32) * 4,
                mid - height / 2,
                2,
                height,
                1,
                if paused {
                    island::HOLD
                } else {
                    aurora(1. - i as f32 / 11.)
                },
            );
        }
        let dx = x + w - 154;
        let hot = c.hit("discard", [dx, y + 2, h - 4, h - 4]);
        c.round(
            dx,
            y + 2,
            h - 4,
            h - 4,
            (h - 4) / 2,
            if hot { island::WARN_BG } else { island::RAISED },
        );
        c.symbol("trash", [dx + (h - 4) / 2, mid], 14, island::WARN);
        let px = x + w - 118;
        let hot = c.hit("pause", [px, y + 2, h - 4, h - 4]);
        c.round(
            px,
            y + 2,
            h - 4,
            h - 4,
            (h - 4) / 2,
            if hot { island::HOVER } else { island::RAISED },
        );
        c.symbol(
            if paused { "play" } else { "pause" },
            [px + (h - 4) / 2, mid],
            15,
            island::TEXT,
        );
        let sx = x + w - 82;
        let hot = c.hit("record", [sx, y + 2, 78, h - 4]);
        c.round(
            sx,
            y + 2,
            78,
            h - 4,
            (h - 4) / 2,
            if hot { island::REC_HOT } else { island::REC },
        );
        c.round(sx + 12, mid - 4, 8, 8, 2, ON_ACCENT);
        c.mid([sx + 22, y + 2, 52, h - 4], "Arrêter", 13, true, ON_ACCENT);
        c.dark = theme;
    }
    /// Black capsule shown in the status bar while a job runs: a moving dot, a label
    /// and the cancel action, so long work reads like the island's live activity.
    fn work_island(&self, c: &mut Canvas, x: i32, y: i32, w: i32, h: i32) {
        let theme = c.dark;
        c.dark = true;
        let mid = y + h / 2;
        c.round(x, y, w, h, h / 2, island::BG);
        // Three dots that light up in turn, driven by the status tick.
        let phase = self.pulse_frame as i32 / 2 % 3;
        for i in 0..3 {
            c.round(
                x + 14 + i * 10,
                mid - 3,
                6,
                6,
                3,
                if i == phase {
                    island::ACCENT
                } else {
                    island::HOVER
                },
            );
        }
        c.txt(x + 50, mid - 10, 70, "Traitement", 13, true, island::TEXT);
        let bx = x + w - 92;
        let hot = c.hit("cancel", [bx, y + 2, 88, h - 4]);
        c.round(
            bx,
            y + 2,
            88,
            h - 4,
            (h - 4) / 2,
            if hot { island::WARN_BG } else { island::RAISED },
        );
        c.mid([bx, y + 2, 88, h - 4], "Annuler", 13, true, island::WARN);
        c.dark = theme;
    }
    /// How long the notification stays open. A voice order being understood
    /// waits for Whisper; the answer replaces it as soon as it comes.
    fn toast_hold(&self) -> f32 {
        match &self.toast {
            Some((text, _, 3)) if text.ends_with('…') => 16.,
            _ => TOAST_HOLD,
        }
    }
    /// Notification has fully shrunk away.
    pub(crate) fn toast_over(&self) -> bool {
        self.toast
            .as_ref()
            .is_none_or(|t| t.1.elapsed().as_secs_f32() >= self.toast_hold() + TOAST_OUT)
    }
    /// Notification is growing or shrinking, so it needs 60 Hz repaints.
    pub(crate) fn toast_moving(&self) -> bool {
        self.toast.as_ref().is_some_and(|t| {
            let e = t.1.elapsed().as_secs_f32();
            !(TOAST_IN + 0.05..=self.toast_hold() - 0.05).contains(&e)
        })
    }
    /// Text of the notification while it is visible.
    pub(crate) fn toast_text(&self) -> Option<&str> {
        (!self.toast_over())
            .then(|| self.toast.as_ref().map(|t| t.0.as_str()))
            .flatten()
    }
    /// Island notification at the top of the content: a black pill that springs open
    /// from a dot, holds for three seconds, then folds back.
    fn draw_toast(&self, c: &mut Canvas, left: i32) {
        let Some((text, at, tone)) = &self.toast else {
            return;
        };
        let e = at.elapsed().as_secs_f32();
        let hold = self.toast_hold();
        let grow = if e < TOAST_IN {
            // easeOutBack: overshoots a little, like the island.
            let p = e / TOAST_IN - 1.;
            1. + 2.4 * p * p * p + 1.4 * p * p
        } else if e < hold {
            1.
        } else {
            let q = ((e - hold) / TOAST_OUT).clamp(0., 1.);
            1. - q * q * q
        };
        if grow <= 0.02 {
            return;
        }
        let theme = c.dark;
        c.dark = true;
        let room = c.w - left - 120;
        let tw = c.width_of(text, 14, true).min(room - 70);
        let full = tw + 70;
        let w = (36. + (full - 36) as f32 * grow).round() as i32;
        let h = (30. + 14. * grow.min(1.)).round() as i32;
        let x = left + (c.w - left - w) / 2;
        let y = 50;
        // A hairline ring keeps the pill readable on the dark theme.
        c.round(x - 1, y - 1, w + 2, h + 2, (h + 2) / 2, island::LINE);
        c.round(x, y, w, h, h / 2, island::BG);
        if grow > 0.7 {
            let (bg, fg, icon) = match tone {
                1 => (0x0c3a1c, island::READY, "tick"),
                2 => (island::WARN_BG, island::WARN, "trash"),
                // The voice: what was heard, what is understood.
                3 => (island::ACCENT_BG, island::ACCENT, "rec"),
                _ => (island::ACCENT_BG, island::ACCENT, "clock"),
            };
            let mid = y + h / 2;
            c.round(x + 10, mid - 12, 24, 24, 12, bg);
            c.symbol(icon, [x + 22, mid], 13, fg);
            c.txt(
                x + 44,
                mid - 11,
                (w - 58).max(0),
                text,
                14,
                true,
                island::TEXT,
            );
        }
        c.dark = theme;
    }
    pub fn draw(&mut self, c: &mut Canvas) {
        self.draw_page(c);
        let side = if self.deck.large {
            0
        } else if self.compact {
            54
        } else if c.w < 1030 {
            206
        } else {
            262
        };
        self.draw_toast(c, side);
    }
    fn draw_page(&mut self, c: &mut Canvas) {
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
        // The page is a soft grey; cards stand out in white, as on the site.
        c.round(0, 0, w, h, 0, PAPER);
        if self.deck.large
            && self.page == Page::Home
            && self.tab == 1
            && !self.busy
            && !self.deck.state.error
        {
            self.title_strip(c, 0);
            self.player_panel(c, 20, BAR + 10, w - 40, h - 12);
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
                avail - if self.rec.is_some() { 340 } else { 250 },
                &self.status,
                13,
                false,
                DIM,
            );
            if self.busy {
                if self.rec.is_some() {
                    self.capture_island(c, w - 336, end + 6, 320, 32);
                } else {
                    self.work_island(c, w - 236, end + 6, 220, 32);
                }
            }
        }
        if self.in_session() {
            return;
        }
        let mut top = if h < 690 { 92 } else { 104 };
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
                    if self.picked.is_empty() { DIM } else { INK },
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
                2,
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
                    if on || hot { INK } else { DIM },
                );
                if on {
                    c.round(bx + 10, top + 89, tw - 20, 3, 1, INK);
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
                c.round(left + size - 22 - 4 * bw, top - 2, bw * 4 + 6, 36, 18, SOFT);
                let langs = [
                    ("ary", "الدارجة"),
                    ("fr", "Français"),
                    ("en", "English"),
                    ("mix", "Mixte"),
                ];
                let at = |i: usize| [left + size - 19 - bw * (4 - i as i32), top + 1, bw, 30];
                let pill = langs
                    .iter()
                    .position(|l| l.0 == target)
                    .map_or([0; 4], |i| segment_pill(c, "lang", at(i)));
                for (i, (id, label)) in langs.into_iter().enumerate() {
                    segment(c, &format!("lang:{id}"), at(i), label, id == target, pill);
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
        // The message bar of the Assistant stays at the bottom, out of the scroll.
        let composer = (self.page == Page::Chat).then_some(end - chat::COMPOSER);
        let end = composer.unwrap_or(end);
        c.clip(top, end - 4);
        let mut y = top - self.scroll;
        if matches!(
            self.page,
            Page::Settings
                | Page::Tasks
                | Page::Record
                | Page::Memory
                | Page::Chat
                | Page::Export
                | Page::Edit
        ) && self.detail.is_none()
        {
            // Title and a quiet subtitle, as in the preview on the site.
            let small = h < 690;
            c.txt(x, y, size, &title, if small { 24 } else { 28 }, true, INK);
            let sub = self.subtitle();
            c.txt(
                x,
                y + if small { 32 } else { 38 },
                size,
                &sub,
                14,
                false,
                DIM,
            );
            y += if small { 66 } else { 80 };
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
            Page::Chat => y = self.chat(c, x, y, size),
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
        if let Some(bar) = composer {
            self.chat_composer(c, x, bar, size);
        }
    }
    /// One line under the page title: what the page holds, in numbers when it can.
    fn subtitle(&self) -> String {
        match self.page {
            Page::Tasks => {
                let open: usize = self
                    .store
                    .meetings
                    .iter()
                    .chain([&self.store.personal])
                    .filter(|m| !m.demo)
                    .map(|m| m.actions().filter(|a| status(m, a) != "Terminé").count())
                    .sum();
                match open {
                    0 => "Tout est à jour".into(),
                    n => format!("{n} tâche{} ouverte{}", plural(n), plural(n)),
                }
            }
            Page::Record => "Micro, son du PC et écran · tout reste sur ce PC".into(),
            Page::Memory => "Questions sur tes réunions · réponses avec leurs sources".into(),
            Page::Chat => {
                "Discute librement, à l’écrit ou à la voix · modèle local et gratuit".into()
            }
            Page::Settings => "Apparence, langues, voix et moteurs de transcription".into(),
            Page::Export => "PDF, DOCX, JSON, ZIP et calendrier ICS".into(),
            Page::Edit => "Couper, corriger et exporter un enregistrement".into(),
            _ => String::new(),
        }
    }
}

fn plural(n: usize) -> &'static str {
    if n > 1 {
        "s"
    } else {
        ""
    }
}
