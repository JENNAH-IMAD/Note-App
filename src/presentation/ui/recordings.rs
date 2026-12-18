use super::*;
impl Studio {
    /// The latest recordings in one card, or an empty state. Returns the height used.
    pub(super) fn recording_list(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        w: i32,
        limit: usize,
    ) -> i32 {
        let media: Vec<_> = self.store.recent_media().into_iter().take(limit).collect();
        if media.is_empty() {
            c.panel(x, y, w, 84);
            c.round(x + 18, y + 20, 44, 44, 22, SOFT);
            c.symbol("audio", [x + 40, y + 42], 20, DIM);
            c.txt(
                x + 78,
                y + 19,
                w - 96,
                "Aucun enregistrement",
                15,
                true,
                INK,
            );
            c.txt(
                x + 78,
                y + 43,
                w - 96,
                "Tes captures terminées apparaîtront ici.",
                13,
                false,
                DIM,
            );
            return 100;
        }
        let h = media.len() as i32 * 66 + 12;
        c.panel(x, y, w, h);
        for (k, (i, m)) in media.into_iter().enumerate() {
            let ry = y + 6 + k as i32 * 66;
            if k > 0 {
                c.round(x + 70, ry, w - 86, 1, 0, FAINT);
            }
            self.recording_row(c, x + 6, ry, w - 12, i, m);
        }
        h + 16
    }
    /// One recording in a list: tile, title, details, a status badge and a play button.
    pub(super) fn recording_row(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        w: i32,
        i: usize,
        m: &Meeting,
    ) -> i32 {
        let video = m.is_video();
        let hot = c.hit(&format!("select:{i}"), [x, y, w, 64]);
        if hot {
            c.round(x, y + 2, w, 60, 14, PAPER);
        }
        c.round(x + 10, y + 12, 40, 40, 12, if hot { WHITE } else { SOFT });
        c.symbol(
            if video { "camera" } else { "audio" },
            [x + 30, y + 32],
            19,
            INK,
        );
        let tone = if m.state.starts_with("Échec") {
            3
        } else if m.brief.is_some() {
            1
        } else {
            0
        };
        let status = if w >= 520 { m.media_status() } else { "" };
        let bw = if status.is_empty() {
            0
        } else {
            badge(c, x + w - 56, y + 20, status, tone)
        };
        c.txt(x + 64, y + 11, w - 140 - bw, &m.title, 15, true, INK);
        let duration = if m.duration_ms > 0 {
            format!("  ·  {}", clock(m.duration_ms as f64 / 1000.))
        } else {
            String::new()
        };
        let mode = if video { "Écran" } else { "Audio" };
        let meta = format!(
            "{}  ·  {}  ·  {}{}",
            m.timestamp_label(),
            mode,
            m.source_label(),
            duration
        );
        c.txt(x + 64, y + 34, w - 140 - bw, &meta, 13, false, DIM);
        c.round(x + w - 44, y + 14, 36, 36, 18, if hot { INK } else { SOFT });
        c.symbol(
            "play",
            [x + w - 25, y + 32],
            14,
            match (hot, c.dark) {
                (true, true) => 0x111113,
                (true, false) => ON_ACCENT,
                _ => INK,
            },
        );
        66
    }
}
