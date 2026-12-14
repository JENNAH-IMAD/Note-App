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
                c.round(x + 15 + j, y + 83 - ht / 2, 2, ht, 1, PINE)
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
                PINE,
            )
        }
        y += 139;
        for (j, (id, l)) in [
            ("editline", "Corriger"),
            ("cut", "Couper / rétablir"),
            ("undo", "Annuler"),
            ("redo", "Refaire"),
            ("transcribe", "Transcrire"),
        ]
        .iter()
        .enumerate()
        {
            let bw = size / 5;
            c.button(
                id,
                [x + j as i32 * bw, y, bw - 6, 35],
                l,
                if j == 1 { 3 } else { 0 },
            )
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
            if y > end || y + 72 < top {
                y += 78;
                continue;
            }
            let hot = c.hit(&format!("clip:{j}"), [x, y, size, 72]);
            c.round(
                x,
                y,
                size,
                72,
                9,
                if cl.drop {
                    0xffeeeb
                } else if j == self.clip || hot {
                    SOFT
                } else {
                    WHITE
                },
            );
            c.txt(
                x + 15,
                y + 22,
                65,
                &clock(cl.start),
                13,
                true,
                if cl.drop { RED } else { PINE },
            );
            c.txt(x + 83, y + 15, size - 104, &cl.text, 15, true, INK);
            c.txt(
                x + 83,
                y + 39,
                size - 100,
                if cl.drop {
                    "Passage exclu"
                } else {
                    "Passage conservé"
                },
                12,
                false,
                DIM,
            );
            y += 78;
        }
        y
    }
}
