use super::*;
use crate::application::desktop::View;

impl Studio {
    pub(super) fn title_strip(&self, c: &mut Canvas, side: i32) {
        let w = c.w;
        c.round(side, 0, w - side, 29, 0, PAPER);
        c.round(side, 28, w - side, 1, 0, FAINT);
        let active = self.desktop.active;
        let tab = &self.desktop.tabs[active];
        let muted = if c.dark { 0x686868 } else { 0xa8a8a8 };
        for (i, (cmd, icon, empty)) in [
            ("desk:back", "compact", tab.back.is_empty()),
            ("desk:forward", "expand", tab.forward.is_empty()),
        ]
        .into_iter()
        .enumerate()
        {
            let x = side + 6 + i as i32 * 29;
            if !empty && c.hit(cmd, [x, 1, 27, 26]) {
                c.round(x, 1, 27, 26, 5, SOFT);
            }
            c.symbol(icon, [x + 14, 14], 15, if empty { muted } else { DIM });
        }
        let start = side + 69;
        let total = self.desktop.tabs.len();
        let available = w - start - 213;
        let visible = total.min((available / 126).max(1) as usize);
        let tw = (available / visible as i32).clamp(90, 200);
        let first = (active + 1).saturating_sub(visible);
        for j in 0..visible {
            let i = j + first;
            let x = start + j as i32 * tw;
            let picked = i == active;
            let view = if picked {
                self.view()
            } else {
                self.desktop.tabs[i].view
            };
            let (ic, title) = view.info(self);
            let cmd = format!("desk:open:{i}");
            let close = format!("desk:close:{i}");
            let hot = c.hit(&cmd, [x, 0, tw, 29]);
            let pointed = hot || c.hover == close || c.focus == close;
            if picked || pointed {
                c.round(
                    x,
                    0,
                    tw,
                    if picked { 29 } else { 28 },
                    0,
                    if picked { WHITE } else { SOFT },
                );
            }
            c.round(x, 0, 1, 28, 0, FAINT);
            let show_icon = !matches!(view, View::Document(_));
            let off = if show_icon { 36 } else { 15 };
            if show_icon {
                c.symbol(ic, [x + 20, 14], 15, DIM);
            }
            let text = match view {
                View::Document(i) if self.store.depth(i).is_some() => {
                    self.store.pages[i].display_name()
                }
                _ => title.to_owned(),
            };
            c.txt(
                x + off,
                2,
                tw - off - if pointed { 27 } else { 10 },
                &text,
                14,
                picked,
                if picked { INK } else { DIM },
            );
            if total > 1 {
                c.hit(&close, [x + tw - 25, 3, 23, 23]);
                if pointed {
                    c.symbol("exit", [x + tw - 14, 14], 14, DIM);
                }
            }
        }
        let plus = start + tw * visible as i32;
        c.round(plus, 0, 1, 29, 0, FAINT);
        c.tool("desk:plus", "add", plus + 5, 0, DIM);
        for (i, (cmd, ic)) in [
            ("caption:min", "min"),
            ("caption:max", "max"),
            ("exit", "exit"),
        ]
        .into_iter()
        .enumerate()
        {
            let x = w - 138 + 46 * i as i32;
            let hot = c.hit(cmd, [x, 0, 46, 29]);
            if hot {
                c.round(x, 0, 46, 29, 0, if i == 2 { 0xc42b1c } else { SOFT });
            }
            c.symbol(
                ic,
                [x + 23, 14],
                16,
                if hot && i == 2 { WHITE } else { DIM },
            );
        }
        if self.deck.large && self.page == Page::Home && self.tab == 1 && !self.deck.state.error {
            return;
        }
        let doc = self.page == Page::Document;
        let (icon, name) = self.view().info(self);
        let mut left = side + 18;
        if doc {
            let p = &self.store.pages[self.doc];
            let label = p.display_name();
            if let Some(parent) = p
                .parent
                .and_then(|i| self.store.pages.get(i).map(|p| (i, p)))
            {
                if c.hit(&format!("doc:{}", parent.0), [left, 35, 106, 30]) {
                    c.round(left, 35, 106, 30, 4, SOFT);
                }
                c.txt(left + 3, 39, 89, parent.1.name(), 14, false, DIM);
                c.symbol("expand", [left + 102, 51], 14, DIM);
                left += 116;
            }
            let tw = c.width_of(&label, 14, false).min(244).min(w - left - 325);
            if c.hit("pages:breadcrumb", [left - 4, 35, tw + 8, 31]) {
                c.round(left - 4, 35, tw + 8, 31, 4, SOFT);
            }
            c.txt(left, 39, tw + 1, &label, 14, false, INK);
            left += tw + 12;
            c.symbol("lock", [left + 7, 51], 14, DIM);
            c.txt(left + 20, 40, 55, "Privé", 13, false, DIM);
            c.tool(
                "favorite",
                "star",
                w - 72,
                36,
                if p.favorite { 0xe0a130 } else { INK },
            );
            // Local-only app: this menu copies the content, it does not share it.
            if c.hit("session:share", [w - 166, 36, 84, 30]) {
                c.round(w - 166, 36, 84, 30, 5, SOFT);
            }
            c.symbol("copy", [w - 153, 51], 15, INK);
            c.txt(w - 140, 39, 56, "Copier", 14, true, INK);
        } else {
            // Quiet breadcrumb: the page draws its own large title below.
            c.symbol(icon, [left + 8, 51], 15, DIM);
            c.txt(left + 24, 39, w - left - 244, name, 13, false, DIM);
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
            let hot = c.hit(action, [x, 35, 117, 31]);
            let theme = c.dark;
            c.dark = true;
            c.round(
                x,
                35,
                117,
                31,
                15,
                if hot { island::RAISED } else { island::BG },
            );
            if let Some(ctrl) = &self.rec {
                self.capture_light(c, x + 15, 50);
                c.txt(
                    x + 28,
                    40,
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
                c.round(x + 13, 46, 9, 9, 5, island::REC);
                c.txt(x + 29, 40, 84, "Enregistrer", 13, true, island::TEXT);
            }
            c.dark = theme;
        }
        if doc {
            c.tool("width", "expand", w - 42, 36, DIM);
        } else {
            c.tool("import", "tray", w - 42, 36, DIM);
        }
    }
}
