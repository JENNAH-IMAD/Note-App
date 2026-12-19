use super::*;
use crate::application::desktop::View;

impl Studio {
    pub(super) fn title_strip(&self, c: &mut Canvas, side: i32) {
        let w = c.w;
        // Title bar across the window, as in the preview on the site: brand on the left,
        // search in the middle, window controls on the right.
        c.round(0, 0, w, BAR, 0, SIDE);
        c.round(0, BAR - 1, w, 1, 0, FAINT);
        let mid = BAR / 2;
        if side >= 150 {
            c.hit("page:dashboard", [8, 6, side - 60, BAR - 12]);
            c.mark(16, mid - 11, 22);
            c.txt(46, mid - 10, side - 100, "Appel Studio", 14, true, INK);
            c.tool("compact", "open", side - 44, mid - 15, DIM);
        } else if side > 0 {
            c.tool("compact", "open", (side - 30) / 2, mid - 15, DIM);
        } else {
            c.mark(16, mid - 11, 22);
        }
        let active = self.desktop.active;
        let tab = &self.desktop.tabs[active];
        let muted = if c.dark { 0x55555f } else { 0xb4b6c0 };
        let nav = side.max(46) + 10;
        for (i, (cmd, icon, empty)) in [
            ("desk:back", "compact", tab.back.is_empty()),
            ("desk:forward", "expand", tab.forward.is_empty()),
        ]
        .into_iter()
        .enumerate()
        {
            let x = nav + i as i32 * 32;
            if !empty && c.hit(cmd, [x, mid - 15, 30, 30]) {
                c.round(x, mid - 15, 30, 30, 15, SOFT);
            }
            c.symbol(icon, [x + 15, mid], 15, if empty { muted } else { DIM });
        }
        // Search: a soft capsule centred on the window.
        let lo = nav + 76;
        let hi = w - 150;
        let sw = 340.min(hi - lo - 8).max(120);
        let sx = ((w - sw) / 2).clamp(lo, (hi - sw).max(lo));
        let hot = c.hit("search", [sx, mid - 15, sw, 30]);
        c.round(sx, mid - 15, sw, 30, 15, if hot { 0xe3e6ee } else { SOFT });
        c.symbol("search", [sx + 18, mid], 14, DIM);
        c.txt(
            sx + 33,
            mid - 9,
            sw - 96,
            if sw < 260 {
                "Rechercher"
            } else {
                "Rechercher dans tout le Studio"
            },
            13,
            false,
            DIM,
        );
        c.txt(sx + sw - 50, mid - 8, 44, "Ctrl K", 11, false, DIM);
        for (i, (cmd, ic)) in [
            ("caption:min", "min"),
            ("caption:max", "max"),
            ("exit", "exit"),
        ]
        .into_iter()
        .enumerate()
        {
            let x = w - 138 + 46 * i as i32;
            let hot = c.hit(cmd, [x, 0, 46, BAR - 1]);
            if hot {
                c.round(x, 0, 46, BAR - 1, 0, if i == 2 { 0xc42b1c } else { SOFT });
            }
            c.symbol(
                ic,
                [x + 23, mid],
                15,
                if hot && i == 2 { WHITE } else { DIM },
            );
        }
        if self.deck.large && self.page == Page::Home && self.tab == 1 && !self.deck.state.error {
            return;
        }
        let doc = self.page == Page::Document;
        // Open pages as small chips under the bar; the selected one is a white card.
        let start = side + 18;
        let total = self.desktop.tabs.len();
        let reserve = if doc { 350 } else { 200 };
        let available = (w - start - reserve - 40).max(100);
        let visible = total.min((available / 120).max(1) as usize);
        let tw = (available / visible as i32).clamp(96, 190);
        let first = (active + 1).saturating_sub(visible);
        for j in 0..visible {
            let i = j + first;
            let x = start + j as i32 * (tw + 6);
            let picked = i == active;
            let view = if picked {
                self.view()
            } else {
                self.desktop.tabs[i].view
            };
            let (ic, title) = view.info(self);
            let cmd = format!("desk:open:{i}");
            let close = format!("desk:close:{i}");
            let hot = c.hit(&cmd, [x, 52, tw, 30]);
            let pointed = hot || c.hover == close || c.focus == close;
            if picked {
                if !c.dark {
                    c.round(x, 53, tw, 30, 15, 0xe3e5ee);
                }
                c.round(x, 52, tw, 30, 15, WHITE);
            } else if pointed {
                c.round(x, 52, tw, 30, 15, SOFT);
            }
            let show_icon = !matches!(view, View::Document(_));
            let off = if show_icon { 34 } else { 14 };
            if show_icon {
                c.symbol(ic, [x + 19, 67], 14, if picked { PINE } else { DIM });
            }
            let text = match view {
                View::Document(i) if self.store.depth(i).is_some() => {
                    self.store.pages[i].display_name()
                }
                _ => title.to_owned(),
            };
            c.txt(
                x + off,
                58,
                tw - off - if pointed && total > 1 { 28 } else { 12 },
                &text,
                13,
                picked,
                if picked { INK } else { DIM },
            );
            if total > 1 {
                c.hit(&close, [x + tw - 27, 55, 24, 24]);
                if pointed {
                    c.symbol("exit", [x + tw - 15, 67], 12, DIM);
                }
            }
        }
        let plus = start + visible as i32 * (tw + 6);
        c.tool("desk:plus", "add", plus, 52, DIM);
        if doc {
            let p = &self.store.pages[self.doc];
            c.tool(
                "favorite",
                "star",
                w - 72,
                52,
                if p.favorite { 0xe0a130 } else { INK },
            );
            // Local-only app: this menu copies the content, it does not share it.
            if c.hit("session:share", [w - 166, 52, 84, 30]) {
                c.round(w - 166, 52, 84, 30, 15, SOFT);
            }
            c.symbol("copy", [w - 153, 67], 15, INK);
            c.txt(w - 140, 57, 56, "Copier", 14, true, INK);
        }
        if !self.in_session() && self.page != Page::Record {
            let x = w - if doc { 320 } else { 169 };
            let action = if doc && self.rec.is_none() {
                "doc-record"
            } else {
                "page:record"
            };
            // A small island on every page: the record action at rest, the live clock
            // and level during a capture.
            let hot = c.hit(action, [x, 52, 117, 31]);
            let theme = c.dark;
            c.dark = true;
            c.round(
                x,
                52,
                117,
                31,
                15,
                if hot { island::RAISED } else { island::BG },
            );
            if let Some(ctrl) = &self.rec {
                self.capture_light(c, x + 15, 67);
                c.txt(
                    x + 28,
                    57,
                    48,
                    &clock(self.elapsed() as f64),
                    13,
                    true,
                    island::TEXT,
                );
                let paused = ctrl.paused.load(Relaxed);
                for (i, level) in self.meter.iter().rev().take(7).enumerate() {
                    let height = if paused {
                        4
                    } else {
                        (4 + level.clamp(&0, &100) / 8).min(17)
                    };
                    c.round(
                        x + 102 - i as i32 * 4,
                        50 - height / 2,
                        2,
                        height,
                        1,
                        if paused {
                            island::HOLD
                        } else {
                            aurora(1. - i as f32 / 6.)
                        },
                    );
                }
            } else {
                c.round(x + 13, 63, 9, 9, 5, island::REC);
                c.txt(x + 29, 57, 84, "Enregistrer", 13, true, island::TEXT);
            }
            c.dark = theme;
        }
        if doc {
            c.tool("width", "expand", w - 42, 52, DIM);
        } else {
            c.tool("import", "tray", w - 42, 52, DIM);
        }
    }
}
