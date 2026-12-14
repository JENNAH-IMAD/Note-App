use super::*;
impl Studio {
    pub(super) fn sidebar(&self, c: &mut Canvas, side: i32) -> &'static str {
        let h = c.h;
        let compact = self.compact;
        let ink = if c.dark { 0xdce2f2 } else { 0x36435b };
        let muted = DIM;
        c.round(0, 0, side, h, 0, WHITE);
        c.round(side - 1, 0, 1, h, 0, FAINT);
        c.logo(21, 21);
        if !compact {
            c.txt(66, 23, side - 72, "Appel Studio", 18, true, INK);
        }
        let mut title = "";
        let step = ((h - if h < 650 { 309 } else { 340 }) / 7).clamp(34, 49);
        let start = if h < 650 { 94 } else { 111 };
        for (i, (id, label, page)) in [
            ("dashboard", "Accueil", Page::Dashboard),
            ("home", "Réunions", Page::Home),
            ("rec", "Capture", Page::Record),
            ("edit", "Montage", Page::Edit),
            ("tasks", "Mes tâches", Page::Tasks),
            ("memory", "Mémoire IA", Page::Memory),
            ("export", "Exports", Page::Export),
            ("prefs", "Réglages", Page::Settings),
        ]
        .into_iter()
        .enumerate()
        {
            let y = if i == 7 {
                h - 164
            } else {
                start
                    + i as i32 * step
                    + if i >= 4 {
                        if h < 650 {
                            30
                        } else {
                            44
                        }
                    } else {
                        0
                    }
            };
            if i == 0 || i == 4 {
                if compact {
                    c.round(23, y - 14, 30, 1, 0, FAINT)
                } else {
                    c.txt(
                        26,
                        y - 26,
                        side - 35,
                        if i == 0 { "STUDIO" } else { "ORGANISATION" },
                        12,
                        true,
                        muted,
                    );
                }
            }
            let rect = [13, y, side - 26, step - 3];
            let hot = c.hit(&format!("page:{id}"), rect);
            let active = page == self.page;
            if active {
                title = label;
            }
            if hot || active {
                c.round(
                    13,
                    y,
                    side - 26,
                    step - 3,
                    10,
                    if active { SOFT } else { PAPER },
                );
            }
            let color = if active {
                PINE
            } else if hot {
                INK
            } else {
                ink
            };
            c.symbol(id, [38, y + (step - 3) / 2], 21, color);
            if !compact {
                c.txt(63, y + (step - 27) / 2, side - 80, label, 15, active, color);
            }
        }
        c.round(19, h - 176, side - 38, 1, 0, FAINT);
        for (id, label, y) in [
            ("mini", "Mini Studio", h - 108),
            ("compact", "Réduire le menu", h - 56),
        ] {
            let hot = c.hit(id, [13, y, side - 26, 42]);
            if hot || id == "mini" {
                c.round(13, y, side - 26, 42, 10, if hot { SOFT } else { PAPER });
            }
            let color = if id == "mini" || hot { PINE } else { muted };
            c.symbol(
                if compact && id == "compact" {
                    "expand"
                } else {
                    id
                },
                [38, y + 21],
                20,
                color,
            );
            if !compact {
                c.txt(63, y + 10, side - 76, label, 14, id == "mini", color);
            }
        }
        title
    }
}
