use super::*;
impl Studio {
    pub(super) fn tasks(&mut self, c: &mut Canvas, x: i32, mut y: i32, size: i32) -> i32 {
        if let Some((mi, j)) = self.detail {
            return self.task_detail(c, [x, y, size], mi, j);
        }
        let tabs = [
            ("list", "Liste", Planner::List),
            ("agenda", "Horaire", Planner::Agenda),
            ("board", "Kanban", Planner::Board),
            ("calendar", "Calendrier", Planner::Calendar),
            ("notes", "Notes", Planner::Notes),
            ("review", "À valider", Planner::Review),
        ];
        let widths = [73, 86, 88, 100, 76, 94];
        let mut offset = x;
        c.round(x, y + 39, size, 1, 0, FAINT);
        // The underline slides to the tab just chosen.
        if let Some(i) = tabs.iter().position(|t| t.2 == self.planner) {
            let left = x + widths[..i].iter().sum::<i32>() + i as i32;
            let r = c.glide_x("planner-tab", [left, y + 38, widths[i], 2]);
            c.round(r[0], r[1], r[2], 2, 0, INK);
        }
        for (i, (id, label, mode)) in tabs.into_iter().enumerate() {
            let tw = widths[i];
            let selected = self.planner == mode;
            let hot = c.hit(&format!("planner:{id}"), [offset, y, tw, 38]);
            if hot {
                c.round(offset, y, tw, 35, 5, PAPER);
            }
            let fg = if selected || hot { INK } else { DIM };
            c.symbol(
                ["table", "calendar", "board", "calendar", "book", "tasks"][i],
                [offset + 14, y + 17],
                16,
                fg,
            );
            c.txt(offset + 29, y + 5, tw - 30, label, 14, selected, fg);
            offset += tw + 1;
        }
        c.button(
            "add-task",
            [x + size - 132, y + if size < 664 { 48 } else { 0 }, 132, 31],
            "+ Nouvelle tâche",
            1,
        );
        y += if size < 664 { 90 } else { 50 };
        if self.planner == Planner::Review {
            let mut empty = true;
            for (i, m) in self
                .store
                .meetings
                .iter()
                .enumerate()
                .filter(|(_, m)| !m.proposals.is_empty())
            {
                empty = false;
                c.txt(x, y + 4, size - 165, &m.title, 18, true, INK);
                c.button(
                    &format!("review:{i}:all"),
                    [x + size - 155, y, 155, 32],
                    "Accepter le lot",
                    2,
                );
                y += 46;
                for (j, a) in m.proposals.iter().enumerate() {
                    c.txt(x, y, size - 140, &a.title, 16, true, INK);
                    c.button(
                        &format!("review:{i}:{j}"),
                        [x + size - 130, y, 130, 32],
                        "Examiner",
                        1,
                    );
                    y += 27;
                    c.txt(
                        x,
                        y,
                        size - 144,
                        &format!(
                            "{} · {}{}",
                            a.owner,
                            a.due.as_deref().unwrap_or("Sans date"),
                            if m.duplicate(a) {
                                " · Doublon possible"
                            } else {
                                ""
                            }
                        ),
                        14,
                        false,
                        DIM,
                    );
                    y += 28;
                    y += c.wrap(x, y, size, &format!("« {} »", a.evidence), 14, DIM) + 10;
                    if let Some(v) = m.source(a) {
                        c.button(
                            &format!(
                                "evidence:{i}:{}",
                                m.items.iter().position(|e| e.id == v.id).unwrap()
                            ),
                            [x, y, 142, 30],
                            &format!("Écouter · {}", clock(v.start as f64 / 1000.)),
                            2,
                        );
                        y += 37;
                    }
                    c.round(x, y, size, 1, 0, FAINT);
                    y += 18;
                }
            }
            if empty {
                y+=c.wrap(x,y,size,"Aucune proposition en attente. Les engagements extraits des prochains briefs apparaîtront ici.",15,DIM);
            }
            return y + 25;
        }
        if self.planner == Planner::Notes {
            return super::planning::notes(c, [x, y, size], &self.store.notebook, "notebook");
        }
        if self.planner == Planner::Calendar {
            return self.calendar(c, x, y, size);
        }
        let mut rows: Vec<_> = self
            .store
            .meetings
            .iter()
            .chain([&self.store.personal])
            .enumerate()
            .filter(|(_, m)| !m.demo)
            .flat_map(|(i, m)| {
                m.actions()
                    .enumerate()
                    .map(move |(j, a)| (i, j, m, a, status(m, a)))
            })
            .collect();
        if self.planner == Planner::Agenda {
            rows.retain(|r| r.4 != "Terminé");
            rows.sort_by_key(|r| {
                let p = r.2.plan(r.3);
                (p.start.is_none(), p.start, p.priority)
            });
            y += self.bulk_bar(c, x, y, size, rows.len());
            let mut last = None;
            y += c.wrap(
                x,
                y,
                size,
                "Rappels toutes les heures dès 8 h le jour de la tâche, jusqu’au début du créneau.",
                14,
                DIM,
            ) + 18;
            for (i, j, m, a, _) in rows {
                let p = m.plan(a);
                let date = p.start.map(|t| t.date());
                if last != Some(date) {
                    last = Some(date);
                    let label = date.map_or("À planifier".into(), |d| {
                        d.format("%d / %m / %Y").to_string()
                    });
                    c.txt(x, y, size, &label, 17, true, INK);
                    y += 34;
                }
                let time = p
                    .start
                    .map_or("—".into(), |t| t.format("%H:%M").to_string());
                self.pick_box(c, x, y + 5, i, j);
                c.txt(x + 32, y + 9, 42, &time, 14, true, PINE);
                c.button(&format!("done:{i}:{j}"), [x + 72, y + 3, 33, 33], "✓", 2);
                let hot = c.hit(&format!("task:{i}:{j}"), [x + 114, y, size - 114, 40]);
                if hot {
                    c.round(x + 114, y, size - 114, 40, 6, SOFT);
                }
                c.txt(x + 124, y + 7, size - 250, &a.title, 15, true, INK);
                c.txt(
                    x + size - 120,
                    y + 8,
                    120,
                    p.priority.label(),
                    13,
                    false,
                    if p.priority == Priority::Urgent {
                        RED
                    } else {
                        DIM
                    },
                );
                y += 45;
                c.round(x, y, size, 1, 0, FAINT);
                y += 7;
            }
            if last.is_none() {
                y += c.wrap(
                    x,
                    y,
                    size,
                    "Aucune tâche ouverte. Ajoute une tâche puis choisis son créneau.",
                    15,
                    INK,
                );
            }
            return y + 24;
        }
        rows.sort_by_key(|(_, _, m, a, s)| {
            (
                s == "Terminé",
                if matches!(s.as_str(), "Urgent" | "En retard") {
                    Priority::Urgent
                } else {
                    m.plan(a).priority
                },
                m.plan(a).start.is_none(),
                m.plan(a).start,
            )
        });
        let done = rows.iter().filter(|x| x.4 == "Terminé").count();
        match self.task_sort {
            1 => rows.sort_by_cached_key(|r| r.3.title.to_lowercase()),
            2 => rows.sort_by_cached_key(|r| r.4.clone()),
            3 => rows.sort_by_cached_key(|r| {
                (
                    r.2.plan(r.3).start.is_none(),
                    r.2.plan(r.3).start,
                    r.3.due.is_none(),
                    r.3.due.clone(),
                )
            }),
            _ => {}
        }
        let mut left = x;
        for (i, (name, width)) in [
            ("Toutes", 69),
            ("Ouvertes", 82),
            ("Urgentes ou en retard", 165),
            ("Terminées", 91),
        ]
        .into_iter()
        .enumerate()
        {
            let active = self.task_filter == i;
            let hot = c.hit(&format!("filter:{i}"), [left, y, width, 28]);
            if active || hot {
                c.round(left, y, width, 28, 5, if active { SOFT } else { PAPER });
            }
            c.mid(
                [left, y, width, 28],
                name,
                13,
                active,
                if active || hot { INK } else { DIM },
            );
            left += width + 4;
        }
        c.txt(
            x + size - 133,
            y + 3,
            132,
            &format!("{} sur {} terminées", done, rows.len()),
            13,
            false,
            DIM,
        );
        y += 41;
        rows.retain(|r| self.task_visible(r.2, r.3, &r.4));
        y += self.bulk_bar(c, x, y, size, rows.len());
        if rows.is_empty() && self.task_filter != 0 {
            c.txt(x, y, size, "Aucune tâche pour ce filtre.", 15, false, DIM);
            return y + 36;
        }
        if rows.is_empty() {
            // An empty planner is a welcome card, not a bare table: icon, title, the two ways in.
            y += 8;
            let h = 236;
            c.panel(x, y, size, h);
            c.glow(
                [x, y, size, h],
                x + size / 2,
                y - 40,
                260,
                if c.dark { 0.18 } else { 0.1 },
                WHITE,
            );
            let mid = x + size / 2;
            c.round(mid - 28, y + 30, 56, 56, 28, SOFT);
            c.symbol("tasks", [mid, y + 58], 24, PINE);
            c.mid(
                [x, y + 102, size, 26],
                "Aucune tâche pour l’instant",
                18,
                true,
                INK,
            );
            c.mid(
                [x + 24, y + 130, size - 48, 22],
                "Crée une tâche, ou enregistre une réunion : ses actions apparaîtront ici.",
                14,
                false,
                DIM,
            );
            let bw = 172;
            c.button(
                "add-task:empty",
                [mid - bw - 6, y + 172, bw, 38],
                "Nouvelle tâche",
                1,
            );
            c.button("new", [mid + 6, y + 172, bw, 38], "Créer une réunion", 0);
            return y + h + 24;
        }
        if self.planner == Planner::Board && !rows.is_empty() {
            let cw = (size - 24) / 3;
            let mut heights = [y + 39; 3];
            for (k, label) in ["À suivre", "En cours", "Terminé"].iter().enumerate() {
                c.txt(x + k as i32 * (cw + 12), y, cw, label, 16, true, INK);
            }
            for (i, j, m, a, s) in &rows {
                let k = match s.as_str() {
                    "Terminé" => 2,
                    "En cours" | "En attente" | "Relance" => 1,
                    _ => 0,
                };
                let xx = x + k as i32 * (cw + 12);
                let yy = heights[k];
                let hot = c.hit(&format!("task:{i}:{j}"), [xx + 33, yy, cw - 33, 132]);
                c.panel(xx, yy, cw, 132);
                if hot {
                    c.round(xx + 1, yy + 1, cw - 2, 130, 6, PAPER);
                }
                self.pick_box(c, xx + 3, yy + 5, *i, *j);
                c.txt(xx + 36, yy + 8, cw - 44, &a.title, 15, true, INK);
                c.txt(
                    xx + 12,
                    yy + 36,
                    cw - 24,
                    &format!(
                        "{}  ·  {}",
                        if a.owner.is_empty() {
                            "Non attribuée"
                        } else {
                            &a.owner
                        },
                        a.due.as_deref().unwrap_or("Sans échéance")
                    ),
                    13,
                    false,
                    DIM,
                );
                let plan = m.plan(a);
                c.txt(xx + 12, yy + 60, cw - 24, &plan.period(), 13, false, DIM);
                c.hit(&format!("status:{i}:{j}"), [xx + 7, yy + 89, 106, 32]);
                tag(c, xx + 10, yy + 93, s);
                c.txt(
                    xx + 119,
                    yy + 93,
                    cw - 126,
                    short_priority(plan.priority),
                    13,
                    true,
                    if plan.priority == Priority::Urgent {
                        RED
                    } else {
                        DIM
                    },
                );
                heights[k] += 142;
            }
            return *heights.iter().max().unwrap();
        }
        let right = size.clamp(670, 950) * 21 / 100 + 55;
        let cols = [
            x,
            x + size - right - 219,
            x + size - right - 105,
            x + size - right,
        ];
        c.round(x, y, size, 1, 0, FAINT);
        for (i, (id, name, ico)) in [
            (1, "Tâche", "file"),
            (2, "Statut", "clock"),
            (0, "Priorité", "tasks"),
            (3, "Dates", "home"),
        ]
        .into_iter()
        .enumerate()
        {
            let xx = cols[i];
            let ww = cols.get(i + 1).copied().unwrap_or(x + size) - xx;
            if c.hit(&format!("order:{id}"), [xx, y + 1, ww, 33]) {
                c.round(xx, y + 1, ww, 33, 0, PAPER);
            }
            if i > 0 {
                c.round(xx, y, 1, 35, 0, FAINT);
            }
            let fg = if self.task_sort == id { INK } else { DIM };
            c.symbol(ico, [xx + 17, y + 17], 15, fg);
            c.txt(xx + 31, y + 6, ww - 33, name, 13, self.task_sort == id, fg);
            if self.task_sort == id {
                c.symbol("up", [xx + ww - 13, y + 17], 11, DIM);
            }
        }
        c.round(x, y + 34, size, 1, 0, FAINT);
        y += 35;
        for (i, j, m, a, s) in &rows {
            let same = rows.iter().find(|(k, _, _, b, _)| {
                *k != *i && a.owner == b.owner && a.title.eq_ignore_ascii_case(&b.title)
            });
            let flag = if let Some(other) = same {
                if a.due != other.3.due {
                    "  ·  Date modifiée ?"
                } else {
                    "  ·  Doublon possible"
                }
            } else {
                ""
            };
            let p = m.plan(a);
            let hot = c.hit(&format!("task:{i}:{j}"), [x + 64, y, size - 64, 61]);
            if hot {
                c.round(x, y, size, 61, 0, PAPER);
            }
            self.pick_box(c, x, y + 14, *i, *j);
            let done = s == "Terminé";
            let check = c.hit(&format!("done:{i}:{j}"), [x + 32, y + 3, 31, 54]);
            c.symbol(
                if done { "tick" } else { "circle" },
                [x + 46, y + 29],
                18,
                if check || done { PINE } else { DIM },
            );
            c.txt(
                x + 68,
                y + 5,
                cols[1] - x - 76,
                &a.title,
                15,
                true,
                if done { DIM } else { INK },
            );
            c.txt(
                x + 68,
                y + 31,
                cols[1] - x - 76,
                &format!(
                    "{}{}{}{}",
                    m.source(a)
                        .map(|v| format!("{} · ", clock(v.start as f64 / 1000.)))
                        .unwrap_or_default(),
                    if a.owner.is_empty() { "" } else { &a.owner },
                    if a.owner.is_empty() { "" } else { " · " },
                    if flag.is_empty() { &m.title } else { flag }
                ),
                13,
                false,
                DIM,
            );
            c.hit(&format!("status:{i}:{j}"), [cols[1], y, 114, 60]);
            tag(c, cols[1] + 9, y + 18, s);
            let urgent = p.priority == Priority::Urgent;
            let ph = c.hit(&format!("priority:{i}:{j}"), [cols[2], y, 105, 60]);
            if ph {
                c.round(cols[2] + 3, y + 5, 99, 50, 4, SOFT);
            }
            c.txt(
                cols[2] + 10,
                y + 6,
                93,
                short_priority(p.priority),
                14,
                true,
                if urgent { RED } else { INK },
            );
            c.txt(
                cols[2] + 10,
                y + 30,
                93,
                if p.category.is_empty() {
                    "Général"
                } else {
                    &p.category
                },
                13,
                false,
                DIM,
            );
            let dx = cols[3] + 11;
            let dw = x + size - dx - 4;
            c.txt(dx, y + 6, dw, &p.period(), 13, false, INK);
            let reminder = p.alarm.filter(|_| !p.notified);
            let date = match (a.due.as_deref(), reminder) {
                (Some(d), Some(t)) => format!("{d} · Rappel {}", t.format("%H:%M")),
                (Some(d), None) => format!("Pour le {d}"),
                (None, Some(t)) => format!("Rappel {}", t.format("%d/%m à %H:%M")),
                _ => "Sans échéance".into(),
            };
            c.txt(dx, y + 30, dw, &date, 13, false, DIM);
            for xx in &cols[1..] {
                c.round(*xx, y, 1, 61, 0, FAINT);
            }
            c.round(x, y + 60, size, 1, 0, FAINT);
            y += 61;
        }
        y
    }
}
fn short_priority(p: Priority) -> &'static str {
    // One vocabulary everywhere: no bare "P1" codes that need a legend.
    p.label()
}
fn tag(c: &mut Canvas, x: i32, y: i32, s: &str) {
    let (bg, fg) = match s {
        "Terminé" => (0xe2efdc, 0x16755d),
        "En cours" => (0xe3effb, PINE),
        "Urgent" | "En retard" => (0xffeeeb, RED),
        "En attente" | "Relance" => (0xfdebd3, 0x90561c),
        _ => (SOFT, DIM),
    };
    c.round(x, y, 96, 24, 12, bg);
    c.round(x + 8, y + 9, 6, 6, 3, theme::text(fg, c.dark));
    c.txt(x + 21, y + 1, 74, s, 13, false, INK);
}
