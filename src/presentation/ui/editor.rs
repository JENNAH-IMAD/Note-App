use super::*;
impl Studio {
    pub(super) fn editor(
        &mut self,
        c: &mut Canvas,
        x: i32,
        mut y: i32,
        size: i32,
        top: i32,
        end: i32,
    ) -> i32 {
        let m = self.m();
        c.panel(x, y, size, 125);
        c.button("play", [x + 12, y + 11, 133, 35], "▶   Passage", 1);
        c.button("full", [x + 153, y + 11, 130, 35], "Lire le montage", 0);
        c.button(
            "page:edit-export",
            [x + 291, y + 11, 102, 35],
            "Exporter",
            0,
        );
        c.txt(
            x + size - 120,
            y + 18,
            110,
            &format!("{}  ·  {} min", m.clips.len(), clock(self.total)),
            12,
            false,
            DIM,
        );
        c.round(x + 15, y + 57, size - 30, 53, 7, SOFT);
        if !self.peaks.is_empty() {
            c.hit("seek", [x + 15, y + 57, size - 30, 53]);
            for j in (0..size - 30).step_by(4) {
                let peak = self.peaks[j as usize * self.peaks.len() / (size - 30) as usize];
                let ht = (peak * 46.).clamp(2., 48.) as i32;
                c.round(x + 15 + j, y + 83 - ht / 2, 2, ht, 1, INK)
            }
            if self.total > 0. {
                for (j, cl) in m.clips.iter().enumerate() {
                    if cl.start >= 0. && cl.start < self.total {
                        let a = x + 15 + (cl.start / self.total * (size - 30) as f64) as i32;
                        if cl.drop {
                            let b = m.clips.get(j + 1).map(|v| v.start).unwrap_or(self.total);
                            c.round(
                                a,
                                y + 57,
                                ((b - cl.start) / self.total * (size - 30) as f64) as i32,
                                53,
                                1,
                                0xf2aba1,
                            )
                        } else if self.clip == j {
                            c.round(a, y + 54, 3, 59, 1, RED)
                        }
                    }
                }
            }
        } else {
            c.mid(
                [x + 15, y + 57, size - 30, 53],
                "Piste indisponible · importe un média et prépare FFmpeg si nécessaire",
                13,
                false,
                DIM,
            )
        }
        y += 139;
        // Actions that need a passage or a history are drawn unavailable until then.
        let picked = m.clips.get(self.clip).is_some() && !m.demo;
        for (j, (id, l, ready)) in [
            ("editline", "Corriger", picked),
            ("cut", "Couper / rétablir", picked),
            ("undo", "Annuler", !self.history.is_empty()),
            ("redo", "Refaire", !self.redo.is_empty()),
            ("transcribe", "Transcrire", true),
        ]
        .into_iter()
        .enumerate()
        {
            let bw = size / 5;
            let r = [x + j as i32 * bw, y, bw - 6, 35];
            if ready {
                c.button(id, r, l, if j == 1 { 3 } else { 0 })
            } else {
                disabled(c, r, l)
            }
        }
        y += 49;
        if m.clips.is_empty() {
            c.txt(
                x,
                y,
                size,
                "Lance la transcription pour éditer les passages.",
                16,
                false,
                DIM,
            );
            y += 40;
        }
        for (j, cl) in m.clips.iter().enumerate() {
            if y > end || y + 80 < top {
                y += 80;
                continue;
            }
            let hot = c.hit(&format!("clip:{j}"), [x, y, size, 72]);
            let selected = j == self.clip;
            c.panel(x, y, size, 72);
            if selected || hot {
                c.round(x + 1, y + 1, size - 2, 70, 15, PAPER);
            }
            if selected {
                c.round(x + 1, y + 14, 3, 44, 2, INK);
            }
            let time = if cl.start >= 0. {
                clock(cl.start)
            } else {
                "--:--".into()
            };
            c.txt(
                x + 16,
                y + 24,
                60,
                &time,
                13,
                true,
                if cl.drop { RED } else { DIM },
            );
            let bw = badge(
                c,
                x + size - 16,
                y + 24,
                if cl.drop { "Exclu" } else { "Conservé" },
                if cl.drop { 3 } else { 1 },
            );
            c.txt(x + 83, y + 15, size - 112 - bw, &cl.text, 15, true, INK);
            c.txt(
                x + 83,
                y + 40,
                size - 112 - bw,
                if cl.drop {
                    "Retiré de l’export"
                } else {
                    "Gardé dans l’export"
                },
                12,
                false,
                DIM,
            );
            y += 80;
        }
        y
    }
}
