use super::*;
impl Studio {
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
        let accent = if c.dark { 0x69b5ff } else { PINE };
        let hot = c.hit(&format!("select:{i}"), [x, y, w, 60]);
        c.round(x, y, w, 1, 0, FAINT);
        if hot {
            c.round(x, y + 1, w, 58, 6, PAPER);
        }
        c.round(
            x + 7,
            y + 12,
            36,
            36,
            8,
            if c.dark { 0x243748 } else { 0xeaf4ff },
        );
        c.symbol(
            if video { "camera" } else { "audio" },
            [x + 25, y + 30],
            20,
            accent,
        );
        c.txt(x + 55, y + 5, w - 216, &m.title, 15, true, INK);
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
        c.txt(x + 55, y + 30, w - 200, &meta, 13, false, DIM);
        c.txt(
            x + w - 135,
            y + 17,
            96,
            m.media_status(),
            13,
            true,
            if m.brief.is_some() {
                if c.dark {
                    0x69cbb0
                } else {
                    0x12634d
                }
            } else {
                DIM
            },
        );
        c.symbol("play", [x + w - 19, y + 30], 18, accent);
        61
    }
}
