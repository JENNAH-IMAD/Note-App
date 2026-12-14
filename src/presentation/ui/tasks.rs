use super::*;
impl Studio {
    pub(super) fn tasks(&mut self, c: &mut Canvas, x: i32, mut y: i32, size: i32) -> i32 {
        if let Some((mi, j)) = self.detail {
            return self.task_detail(c, [x, y, size], mi, j);
        }
        let tabs = [
            ("list", "Liste", Planner::List),
            ("board", "Kanban", Planner::Board),
            ("calendar", "Calendrier", Planner::Calendar),
            ("notes", "Notes", Planner::Notes),
        ];
        let tw = ((size - 190) / 4).min(122);
        c.round(x, y, tw * 4, 42, 10, WHITE);
        for (i, (id, label, mode)) in tabs.into_iter().enumerate() {
            let xx = x + tw * i as i32;
            let selected = self.planner == mode;
            let hot = c.hit(&format!("planner:{id}"), [xx, y, tw, 42]);
            if selected || hot {
                c.round(
                    xx + 3,
                    y + 3,
                    tw - 6,
                    36,
                    8,
                    if selected { SOFT } else { PAPER },
                );
            }
            c.mid(
                [xx, y, tw, 42],
                label,
                15,
                selected,
                if selected { PINE } else { DIM },
            );
        }
        c.button(
            "add-task",
            [x + size - 170, y + 1, 170, 40],
            "+ Nouvelle tâche",
            1,
        );
        y += 58;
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
        let late = rows.iter().filter(|x| x.4 == "En retard").count();
        c.round(x, y, size, 92, 12, SOFT);
        for (i, (l, n)) in [
            ("À suivre", rows.len() - done),
            ("En retard", late),
            ("Terminées", done),
        ]
        .iter()
        .enumerate()
        {
            let xx = x + 23 + i as i32 * size / 3;
            c.txt(xx, y + 13, 144, l, 14, false, DIM);
            c.txt(
                xx,
                y + 38,
                150,
                &n.to_string(),
                27,
                true,
                if i == 1 && late > 0 { RED } else { PINE },
            )
        }
        y += 108;
        for (k, label) in ["Toutes", "Ouvertes", "Urgentes ou en retard", "Terminées"]
            .iter()
            .enumerate()
        {
            let w = size / 4;
            c.button(
                &format!("filter:{k}"),
                [x + k as i32 * w, y, w - 5, 33],
                label,
                if k == self.task_filter { 1 } else { 0 },
            );
        }
        y += 48;
        rows.retain(|row| match self.task_filter {
            1 => row.4 != "Terminé",
            2 => {
                row.4 != "Terminé"
                    && (matches!(row.4.as_str(), "En retard" | "Urgent")
                        || row.2.plan(row.3).priority == Priority::Urgent)
            }
            3 => row.4 == "Terminé",
            _ => true,
        });
        if rows.is_empty() && self.task_filter != 0 {
            c.txt(x, y, size, "Aucune tâche pour ce filtre.", 15, false, DIM);
            return y + 36;
        }
        if rows.is_empty() {
            c.txt(
                x,
                y,
                size,
                "Les actions détectées dans tes réunions personnelles apparaîtront ici.",
                15,
                false,
                DIM,
            );
            y += 40;
            c.button("new", [x, y, 180, 36], "Créer une réunion", 1);
            y += 50;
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
                c.panel(xx, yy, cw, 176);
                c.txt(
                    xx + 12,
                    yy + 60,
                    cw - 24,
                    m.plan(a).priority.label(),
                    13,
                    true,
                    if m.plan(a).priority == Priority::Urgent {
                        RED
                    } else {
                        PINE
                    },
                );
                c.txt(xx + 12, yy + 10, cw - 24, &a.title, 15, true, INK);
                c.txt(
                    xx + 12,
                    yy + 37,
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
                c.button(
                    &format!("status:{i}:{j}"),
                    [xx + 10, yy + 91, cw - 20, 32],
                    s,
                    if s == "Urgent" || s == "En retard" {
                        3
                    } else {
                        2
                    },
                );
                c.button(
                    &format!("task:{i}:{j}"),
                    [xx + 10, yy + 130, cw - 20, 32],
                    "Fiche et notes",
                    0,
                );
                heights[k] += 186;
            }
            return *heights.iter().max().unwrap();
        }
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
            c.panel(x, y, size, 101);
            c.txt(x + 16, y + 9, size - 165, &a.title, 16, true, INK);
            c.txt(
                x + 16,
                y + 37,
                size - 164,
                &format!(
                    "{}   ·   {}    ·    {}{}",
                    if a.owner.is_empty() {
                        "Non attribuée"
                    } else {
                        &a.owner
                    },
                    a.due.as_deref().unwrap_or("Sans échéance"),
                    m.title,
                    flag
                ),
                13,
                false,
                DIM,
            );
            c.txt(
                x + 16,
                y + 64,
                size - 164,
                &format!(
                    "{}   ·   {}   ·   {}{}",
                    m.plan(a).priority.label(),
                    if m.plan(a).category.is_empty() {
                        "Général"
                    } else {
                        &m.plan(a).category
                    },
                    m.plan(a).period(),
                    if m.plan(a).alarm.is_some() && !m.plan(a).notified {
                        "   ·   Rappel actif"
                    } else {
                        ""
                    }
                ),
                13,
                true,
                if m.plan(a).priority == Priority::Urgent {
                    RED
                } else {
                    PINE
                },
            );
            c.button(
                &format!("status:{i}:{j}"),
                [x + size - 139, y + 12, 122, 34],
                s,
                if s == "Urgent" || s == "En retard" {
                    3
                } else {
                    2
                },
            );
            c.button(
                &format!("task:{i}:{j}"),
                [x + size - 139, y + 53, 122, 33],
                "Fiche et notes",
                0,
            );
            y += 111;
        }
        y
    }
}
