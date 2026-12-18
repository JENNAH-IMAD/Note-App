use super::*;
use chrono::{Datelike, Duration};

pub(super) fn notes(c: &mut Canvas, [x, y, w]: [i32; 3], n: &Notes, prefix: &str) -> i32 {
    let compact = c.h < 700 && prefix == "plan";
    let body_y = if compact { 65 } else { 74 };
    let col = (w - 14) / 2;
    let mut end = y;
    for (i, (id, title, hint, body)) in [
        (
            "requirements",
            "Exigences",
            "Objectif, livrables et contraintes",
            &n.requirements,
        ),
        (
            "log",
            "Suivi",
            "Décisions, obstacles et prochaines étapes",
            &n.log,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let xx = x + i as i32 * (col + 14);
        let content = if body.is_empty() { hint } else { body };
        let height =
            (c.measure(col - 36, content, 15) + body_y + 16).max(if prefix == "notebook" {
                220
            } else if compact {
                118
            } else {
                155
            });
        c.panel(xx, y, col, height);
        c.round(
            xx + 18,
            y + 18,
            4,
            24,
            2,
            if i == 0 { PINE } else { 0x179678 },
        );
        c.txt(xx + 31, y + 16, col - 140, title, 17, true, INK);
        c.button(
            &format!("{prefix}:{id}"),
            [xx + col - 100, y + 12, 86, 34],
            if body.is_empty() {
                "Écrire"
            } else {
                "Modifier"
            },
            2,
        );
        c.round(xx + 18, y + 58, col - 36, 1, 0, FAINT);
        c.wrap(
            xx + 18,
            y + body_y,
            col - 36,
            content,
            15,
            if body.is_empty() { DIM } else { INK },
        );
        end = end.max(y + height);
    }
    end
}
impl Studio {
    pub(super) fn task_detail(
        &self,
        c: &mut Canvas,
        [x, mut y, w]: [i32; 3],
        mi: usize,
        j: usize,
    ) -> i32 {
        c.button("task:back", [x, y, 110, 35], "‹   Retour", 0);
        let m = self.store.meetings.get(mi).unwrap_or(&self.store.personal);
        let Some(a) = m.actions().nth(j) else {
            return y + 50;
        };
        let p = m.plan(a);
        let manual = j >= m.brief.as_ref().map_or(0, |b| b.actions.len());
        c.button(
            &format!("manage:{mi}:{j}"),
            [x + w - 310, y, 150, 35],
            if manual {
                "Modifier la tâche"
            } else {
                "Voir la source"
            },
            0,
        );
        c.button(
            &format!("status:{mi}:{j}"),
            [x + w - 150, y, 150, 35],
            &status(m, a),
            2,
        );
        let compact = c.h < 700;
        let header = if compact { 76 } else { 89 };
        y += if compact { 44 } else { 48 };
        c.panel(x, y, w, header);
        c.txt(x + 18, y + 10, w - 36, &a.title, 20, true, INK);
        c.txt(
            x + 18,
            y + if compact { 40 } else { 48 },
            w - 36,
            &format!(
                "{}   ·   {}   ·   Échéance : {}",
                m.title,
                if a.owner.is_empty() {
                    "Non attribuée"
                } else {
                    &a.owner
                },
                a.due.as_deref().unwrap_or("aucune")
            ),
            14,
            false,
            DIM,
        );
        y += header + if compact { 9 } else { 14 };
        let field_h = if compact { 62 } else { 72 };
        let stride = field_h + if compact { 9 } else { 11 };
        let cw = (w - 12) / 2;
        let alarm = p
            .alarm
            .map(|t| {
                format!(
                    "{}{}",
                    t.format("%d/%m/%Y à %H:%M"),
                    if p.notified { " · Inactif" } else { "" }
                )
            })
            .unwrap_or_else(|| "Programmer un rappel".into());
        for (idx, (id, label, value)) in [
            ("priority", "Priorité", p.priority.label().to_string()),
            (
                "category",
                "Type de tâche",
                if p.category.is_empty() {
                    "Choisir une catégorie".to_string()
                } else {
                    p.category.clone()
                },
            ),
            ("interval", "Période de réalisation", p.period()),
            ("alarm", "Alarme", alarm),
        ]
        .into_iter()
        .enumerate()
        {
            let xx = x + idx as i32 % 2 * (cw + 12);
            let yy = y + idx as i32 / 2 * stride;
            let hot = c.hit(&format!("plan:{id}"), [xx, yy, cw, field_h]);
            c.panel(xx, yy, cw, field_h);
            c.txt(xx + 16, yy + 7, cw - 55, label, 13, false, DIM);
            c.txt(
                xx + 16,
                yy + 30,
                cw - 50,
                &value,
                15,
                true,
                if idx == 0 && p.priority == Priority::Urgent {
                    RED
                } else {
                    PINE
                },
            );
            c.symbol(
                "expand",
                [xx + cw - 23, yy + field_h / 2],
                16,
                if hot { PINE } else { DIM },
            );
        }
        y += stride * 2;
        if p.start.is_some() {
            c.button(
                "plan:hourly",
                [x, y, w, 33],
                if p.hourly {
                    "Rappels horaires activés · Désactiver"
                } else {
                    "Activer les rappels horaires dès 8 h"
                },
                2,
            );
            y += 42;
        }
        y += c.wrap(x, y, w, "Les rappels suivent l’heure locale. Garde le Studio ou Mini Studio ouvert pour les recevoir à l’heure.", 13, DIM) + 11;
        y = notes(c, [x, y, w], &p.notes, "plan");
        for (j, _) in m
            .items
            .iter()
            .enumerate()
            .filter(|(_, v)| v.kind == "capture" && v.links.contains(&a.id))
        {
            c.button(
                &format!("related:{mi}:{j}"),
                [x, y, w, 32],
                "Ouvrir la capture source",
                2,
            );
            y += 42;
        }
        if !a.evidence.is_empty() {
            y += 15;
            y += c.wrap(x, y, w, &format!("Source · {}", a.evidence), 14, DIM) + 10;
            if let Some(v) = m.source(a) {
                let idx = m.items.iter().position(|item| item.id == v.id).unwrap();
                c.button(
                    &format!("evidence:{mi}:{idx}"),
                    [x, y, 160, 32],
                    &format!("Écouter · {}", clock(v.start as f64 / 1000.)),
                    2,
                );
                y += 44;
                for image in m
                    .items
                    .iter()
                    .filter(|e| e.kind == "capture" && e.links.contains(&v.id))
                {
                    c.txt(
                        x,
                        y,
                        w,
                        &format!(
                            "Capture · {} · {}",
                            clock(image.start as f64 / 1000.),
                            image.text
                        ),
                        14,
                        false,
                        DIM,
                    );
                    y += 28;
                }
            }
        }
        y
    }

    pub(super) fn calendar(&self, c: &mut Canvas, x: i32, mut y: i32, w: i32) -> i32 {
        let day = self.calendar_day;
        let today = Local::now().date_naive();
        let first = day.with_day(1).unwrap();
        let start = first - Duration::days(first.weekday().num_days_from_monday() as i64);
        let months = [
            "Janvier",
            "Février",
            "Mars",
            "Avril",
            "Mai",
            "Juin",
            "Juillet",
            "Août",
            "Septembre",
            "Octobre",
            "Novembre",
            "Décembre",
        ];
        let items: Vec<_> = self
            .store
            .meetings
            .iter()
            .chain([&self.store.personal])
            .enumerate()
            .filter(|(_, m)| !m.demo)
            .flat_map(|(i, m)| {
                m.actions().enumerate().map(move |(j, a)| {
                    (
                        i,
                        j,
                        a,
                        m.plan(a),
                        a.due.as_deref().and_then(|d| d.parse().ok()),
                        status(m, a),
                    )
                })
            })
            .collect();
        let weeks = if (start + Duration::days(35)).month() == day.month() {
            6
        } else {
            5
        };
        let row = if c.h < 700 { 169 / weeks } else { 54 };
        let grid = 94 + row * weeks;
        c.panel(x, y, w, grid);
        c.txt(
            x + 18,
            y + 12,
            w - 275,
            &format!("{} {}", months[day.month0() as usize], day.year()),
            20,
            true,
            INK,
        );
        for (id, label, dx, ww) in [
            ("prev", "‹", 218, 40),
            ("today", "Aujourd’hui", 172, 108),
            ("next", "›", 58, 40),
        ] {
            c.button(
                &format!("month:{id}"),
                [x + w - dx, y + 10, ww, 34],
                label,
                0,
            );
        }
        let step = (w - 24) / 7;
        for (k, label) in ["Lun", "Mar", "Mer", "Jeu", "Ven", "Sam", "Dim"]
            .iter()
            .enumerate()
        {
            c.mid(
                [x + 12 + k as i32 * step, y + 50, step, 28],
                label,
                13,
                true,
                DIM,
            );
        }
        for k in 0..weeks * 7 {
            let d = start + Duration::days(k as i64);
            let xx = x + 12 + (k % 7) * step;
            let yy = y + 80 + (k / 7) * row;
            let hot = c.hit(&format!("day:{d}"), [xx, yy, step, row]);
            let n = items
                .iter()
                .filter(|(_, _, _, p, due, _)| p.contains(*due, d))
                .count();
            let selected = d == day;
            // Selected day in island ink; today in red, as on a phone calendar.
            let bg = if selected {
                if c.dark {
                    0x4a4a4e
                } else {
                    INK
                }
            } else if hot || d == today {
                SOFT
            } else if d.month() == day.month() {
                WHITE
            } else {
                PAPER
            };
            c.round(xx + 2, yy + 1, step - 4, row - 2, 12, bg);
            c.mid(
                [xx + 2, yy, step - if n > 0 { 28 } else { 4 }, row],
                &d.day().to_string(),
                15,
                selected || d == today,
                if selected {
                    ON_ACCENT
                } else if d == today {
                    RED
                } else if d.month() == day.month() {
                    INK
                } else {
                    DIM
                },
            );
            if n > 0 {
                c.round(
                    xx + step - 33,
                    yy + row / 2 - 11,
                    26,
                    22,
                    11,
                    match (selected, c.dark) {
                        (true, false) => 0x48484a,
                        (true, true) => 0x6a6a70,
                        _ => SOFT,
                    },
                );
                c.mid(
                    [xx + step - 33, yy + row / 2 - 11, 26, 22],
                    &n.to_string(),
                    12,
                    true,
                    if selected { ON_ACCENT } else { INK },
                );
            }
        }
        y += grid + 12;
        let mut selected: Vec<_> = items
            .iter()
            .filter(|(_, _, _, p, due, _)| p.contains(*due, day))
            .collect();
        selected.sort_by_key(|(_, _, _, p, _, _)| (p.start.is_none(), p.start, p.priority));
        c.txt(
            x,
            y,
            w - 170,
            &format!(
                "{}  ·  {} tâche{}",
                day.format("%d/%m/%Y"),
                selected.len(),
                if selected.len() > 1 { "s" } else { "" }
            ),
            17,
            true,
            INK,
        );
        c.button(
            "planner:list",
            [x + w - 160, y, 160, 33],
            "Toutes les tâches",
            2,
        );
        y += 42;
        if selected.is_empty() {
            y+=c.wrap(x,y,w,"Aucune tâche planifiée. Nouvelle tâche reprend le jour sélectionné comme échéance.",14,DIM);
        }
        for (i, j, a, p, due, s) in selected {
            let hot = c.hit(&format!("task:{i}:{j}"), [x, y, w, 72]);
            c.panel(x, y, w, 72);
            if hot {
                c.round(x + 1, y + 1, w - 2, 70, 15, PAPER);
            }
            c.txt(x + 16, y + 9, w - 165, &a.title, 16, true, INK);
            let alarm = p
                .alarm
                .filter(|dt| !p.notified && dt.date() == day)
                .map(|dt| format!("   ·   Rappel {}", dt.format("%H:%M")))
                .unwrap_or_default();
            c.txt(
                x + 16,
                y + 36,
                w - 32,
                &format!(
                    "{}   ·   {}{}{}",
                    p.priority.label(),
                    p.period(),
                    if *due == Some(day) {
                        "   ·   Échéance"
                    } else {
                        ""
                    },
                    alarm
                ),
                13,
                false,
                DIM,
            );
            let tone = match s.as_str() {
                "Terminé" => 1,
                "En retard" => 3,
                "En cours" => 2,
                _ => 0,
            };
            badge(c, x + w - 16, y + 12, s, tone);
            y += 81;
        }
        y
    }
}
