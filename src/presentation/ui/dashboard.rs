use super::*;
impl Studio {
    pub(super) fn dashboard(&self, c: &mut Canvas, x: i32, mut y: i32, size: i32) -> i32 {
        let personal = self.store.meetings.iter().filter(|m| !m.demo);
        let mut open = 0;
        let mut urgent = 0;
        for m in personal.clone().chain([&self.store.personal]) {
            {
                for a in m.actions() {
                    match status(m, a).as_str() {
                        "Terminé" => (),
                        "En retard" | "Urgent" => {
                            urgent += 1;
                            open += 1
                        }
                        _ => {
                            open += 1;
                            if m.plan(a).priority == Priority::Urgent {
                                urgent += 1;
                            }
                        }
                    }
                }
            }
        }
        let ready = self.installed.0 && self.installed.1;
        let tall = c.h >= 700;
        let height = if tall {
            (c.h - 683).clamp(144, 180)
        } else {
            144
        };
        let pad = (height - 120) / 2;
        c.round(x, y, size, height, 18, DARK);
        c.ribbon(x + 410, y + 3, size - 422, height - 6);
        c.txt(
            x + 22,
            y + pad,
            size - 45,
            if ready {
                "Prêt pour ta prochaine réunion"
            } else {
                "Prépare ton premier appel"
            },
            22,
            true,
            WHITE,
        );
        c.txt(
            x + 22,
            y + pad + 36,
            387,
            if ready {
                "Whisper et Ollama détectés sur ce PC."
            } else {
                "Installation locale • Prévois Internet et 20 Go libres."
            },
            14,
            false,
            SKY,
        );
        c.button(
            if ready { "page:capture" } else { "prepare" },
            [x + 22, y + pad + 78, 190, 40],
            if ready {
                "Ouvrir la capture"
            } else {
                "Préparer les modèles"
            },
            5,
        );
        c.button(
            "new",
            [x + 224, y + pad + 78, 172, 40],
            "Créer une réunion",
            4,
        );
        y += height + 20;
        let col = (size - 24) / 3;
        for (i, (name, n, id)) in [
            ("Réunions", personal.count(), "page:all"),
            ("À suivre", open, "page:open"),
            ("Urgent ou en retard", urgent, "page:urgent"),
        ]
        .iter()
        .enumerate()
        {
            let xx = x + i as i32 * (col + 12);
            let hot = c.hit(id, [xx, y, col, 90]);
            c.panel(xx, y, col, 90);
            let accent = if i == 2 && urgent > 0 { RED } else { INK };
            c.round(
                xx + col - 51,
                y + 38,
                36,
                36,
                11,
                if hot { SOFT } else { PAPER },
            );
            c.symbol(
                ["home", "tasks", "clock"][i],
                [xx + col - 33, y + 56],
                20,
                accent,
            );
            c.txt(xx + 16, y + 12, col - 30, name, 14, hot, DIM);
            c.txt(
                xx + 16,
                y + 35,
                col - 30,
                &n.to_string(),
                28,
                true,
                if i == 2 && urgent > 0 { RED } else { PINE },
            );
        }
        y += 108;
        c.txt(x, y, size - 165, "Réunions récentes", 19, true, INK);
        c.button(
            "page:recent",
            [x + size - 149, y, 149, 32],
            "Tout afficher",
            2,
        );
        y += 44;
        for (i, m) in self.store.meetings.iter().enumerate().take(5) {
            let hot = c.hit(&format!("select:{i}"), [x, y, size, 64]);
            let count = self.store.meetings.len().min(5) as i32;
            if i == 0 {
                c.panel(x, y, size, 64 * count + 2);
            }
            if i > 0 {
                c.round(x + 16, y, size - 32, 1, 0, FAINT);
            }
            if hot {
                c.round(x + 3, y + 2, size - 6, 61, 9, PAPER);
            }
            c.round(x + 14, y + 12, 40, 40, 11, if hot { SOFT } else { PAPER });
            c.symbol("file", [x + 34, y + 32], 20, if hot { PINE } else { DIM });
            c.txt(
                x + 67,
                y + 7,
                size - 227,
                &m.title,
                16,
                true,
                if hot { PINE } else { INK },
            );
            c.txt(x + 67, y + 33, size - 185, &m.date, 13, false, DIM);
            c.txt(
                x + size - 146,
                y + 19,
                137,
                if m.demo {
                    "Exemple  ›"
                } else if m.brief.is_some() {
                    "Brief prêt  ›"
                } else {
                    "Ouvrir  ›"
                },
                14,
                true,
                PINE,
            );
            y += 64;
        }
        y
    }
}
