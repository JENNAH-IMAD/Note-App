use super::*;
use chrono::{Datelike, Timelike};
use documents::{item, section};
use sidebar::ICONS;

impl Studio {
    pub(super) fn dashboard(&self, c: &mut Canvas, x: i32, mut y: i32, w: i32) -> i32 {
        let now = Local::now();
        let name = self
            .store
            .prefs
            .owner
            .split([',', ';', '\n'])
            .next()
            .unwrap_or("")
            .trim();
        let greet = if now.hour() >= 18 || now.hour() < 5 {
            "Bonsoir"
        } else {
            "Bonjour"
        };
        let heading = if name.is_empty() {
            greet.to_owned()
        } else {
            format!("{greet}, {name}")
        };
        let months = [
            "janvier",
            "février",
            "mars",
            "avril",
            "mai",
            "juin",
            "juillet",
            "août",
            "septembre",
            "octobre",
            "novembre",
            "décembre",
        ];
        let days = [
            "Lundi", "Mardi", "Mercredi", "Jeudi", "Vendredi", "Samedi", "Dimanche",
        ];
        let date = format!(
            "{} {} {}",
            days[now.weekday().num_days_from_monday() as usize],
            now.day(),
            months[now.month0() as usize]
        );
        c.txt(
            x,
            y,
            w - 189,
            &heading,
            if c.h < 680 { 32 } else { 37 },
            true,
            INK,
        );
        if c.hit("calendar:today", [x + w - 184, y + 9, 184, 31]) {
            c.round(x + w - 184, y + 9, 184, 31, 5, SOFT);
        }
        c.symbol("home", [x + w - 166, y + 24], 16, DIM);
        c.txt(x + w - 147, y + 12, 147, &date, 14, false, DIM);
        y += if c.h < 680 { 65 } else { 83 };
        section(c, [x, y, w], "clock", "Accès rapide");
        c.tool("pages:all", "tray", x + w - 30, y - 2, DIM);
        y += 36;
        let count = if w >= 780 { 4 } else { 3 };
        let gap = 14;
        let cw = (w - (count - 1) * gap) / count;
        let mut recent: Vec<_> = self
            .store
            .recent_pages()
            .into_iter()
            .filter(|&i| {
                let p = &self.store.pages[i];
                p.session.as_ref().is_none_or(|r| {
                    !r.notes.is_empty() || !r.name.is_empty() || !p.meetings.is_empty()
                })
            })
            .map(|i| {
                let p = &self.store.pages[i];
                let snippet = p
                    .blocks
                    .iter()
                    .find(|b| !b.text.is_empty())
                    .map(|b| b.text.as_str())
                    .unwrap_or_default();
                (
                    p.edited,
                    format!("doc:{i}"),
                    ICONS[p.icon % ICONS.len()],
                    p.name(),
                    snippet,
                    "Page",
                )
            })
            .collect();
        for (i, m) in self
            .store
            .meetings
            .iter()
            .enumerate()
            .filter(|(_, m)| !m.demo)
            .take(count as usize)
        {
            let time = chrono::NaiveDate::parse_from_str(&m.date, "%Y-%m-%d")
                .ok()
                .and_then(|d| d.and_hms_opt(0, 0, 0))
                .map(|t| t.and_utc().timestamp_millis())
                .unwrap_or_default();
            recent.push((
                time,
                format!("select:{i}"),
                "audio",
                &m.title,
                m.brief
                    .as_ref()
                    .map_or(m.transcript.as_str(), |b| b.summary.as_str()),
                "Réunion",
            ));
        }
        recent.sort_by_key(|r| std::cmp::Reverse(r.0));
        recent.insert(
            0,
            (
                0,
                "mini".into(),
                "rec",
                "Enregistrer",
                "Micro · Son du PC · Écran",
                "Ouvrir le mini studio",
            ),
        );
        recent.truncate(count as usize);
        if recent.len() < count as usize {
            recent.push((
                0,
                "blank".into(),
                "compose",
                "Nouvelle note",
                "Texte et listes à cocher",
                "Page vierge",
            ));
        }
        if recent.len() < count as usize {
            recent.push((
                0,
                "planner:agenda".into(),
                "calendar",
                "Mon horaire",
                "Créneaux et rappels",
                "Tâches à venir",
            ));
        }
        if recent.len() < count as usize {
            recent.push((
                0,
                "page:home".into(),
                "audio",
                "Réunions",
                "Notes et transcriptions",
                "Bibliothèque",
            ));
        }
        for (i, (_, id, ic, title, snippet, kind)) in recent.iter().enumerate() {
            let xx = x + i as i32 * (cw + gap);
            let hot = c.hit(id, [xx, y, cw, 135]);
            c.round(xx, y, cw, 110, 10, if hot { PINE } else { FAINT });
            c.round(
                xx + 1,
                y + 1,
                cw - 2,
                108,
                9,
                if hot { SOFT } else { WHITE },
            );
            c.symbol(
                ic,
                [xx + 24, y + 25],
                20,
                if id == "mini" { PINE } else { DIM },
            );
            c.txt(xx + 44, y + 13, cw - 54, kind, 13, false, DIM);
            let meeting = id
                .strip_prefix("select:")
                .and_then(|i| i.parse::<usize>().ok())
                .and_then(|i| self.store.meetings.get(i));
            let room = id
                .strip_prefix("doc:")
                .and_then(|i| i.parse::<usize>().ok())
                .and_then(|i| self.store.pages.get(i))
                .and_then(|p| p.session.as_ref());
            let description = if let Some(m) = meeting {
                format!("{} · {}", m.date, clock(m.duration_ms as f64 / 1000.))
            } else if let Some(r) = room {
                r.when.format("%d/%m/%Y · %H:%M").to_string()
            } else {
                kind.to_string()
            };
            let sub = if meeting.is_some() || room.is_some() {
                description.as_str()
            } else {
                snippet.lines().next().unwrap_or_default()
            };
            c.txt(xx + 14, y + 43, cw - 28, title, 17, true, INK);
            c.txt(xx + 14, y + 74, cw - 28, sub, 13, false, DIM);
        }
        y += 132;
        let count = self
            .store
            .meetings
            .iter()
            .map(|m| m.proposals.len())
            .sum::<usize>();
        let mut late = 0;
        let mut due = 0;
        for m in self
            .store
            .meetings
            .iter()
            .chain([&self.store.personal])
            .filter(|m| !m.demo)
        {
            for a in m.actions() {
                let state = status(m, a);
                late += usize::from(
                    state == "En retard"
                        || (state != "Terminé" && m.plan(a).priority == Priority::Urgent),
                );
                due += usize::from(
                    state != "Terminé"
                        && m.plan(a).contains(
                            a.due.as_deref().and_then(|d| d.parse().ok()),
                            now.date_naive(),
                        ),
                );
            }
        }
        let bw = (w - 20) / 3;
        for (k, (cmd, label, num)) in [
            ("planner:review", "À valider", count),
            ("page:urgent", "Urgentes ou en retard", late),
            ("dayhome", "Aujourd’hui", due),
        ]
        .iter()
        .enumerate()
        {
            c.button(
                cmd,
                [x + k as i32 * (bw + 10), y, bw, 36],
                &format!("{label}    {num}"),
                2,
            );
        }
        y += 61;
        section(c, [x, y, w], "tasks", "Mes tâches");
        if c.hit("all-open", [x + w - 112, y - 3, 112, 31]) {
            c.round(x + w - 112, y - 3, 112, 31, 5, SOFT);
        }
        c.txt(x + w - 99, y, 83, "Tout voir", 14, false, DIM);
        c.symbol("expand", [x + w - 14, y + 13], 14, DIM);
        y += 36;
        let mut tasks = vec![];
        for (i, m) in self
            .store
            .meetings
            .iter()
            .chain([&self.store.personal])
            .enumerate()
            .filter(|(_, m)| !m.demo)
        {
            for (j, a) in m.actions().enumerate() {
                let state = status(m, a);
                if state != "Terminé" {
                    tasks.push((i, j, a, state, m.plan(a)));
                }
            }
        }
        tasks.sort_by_key(|(_, _, a, state, p)| {
            (
                state != "En retard",
                p.priority,
                a.due.is_none(),
                a.due.clone(),
                p.start,
            )
        });
        for (i, j, a, state, p) in tasks.iter().take(5) {
            c.round(x, y, w, 1, 0, FAINT);
            if c.hit(&format!("task:{i}:{j}"), [x, y + 1, w, 41]) {
                c.round(x, y + 1, w, 41, 3, PAPER);
            }
            let hot = c.hit(&format!("done:{i}:{j}"), [x, y + 3, 33, 36]);
            c.symbol("box", [x + 13, y + 21], 20, if hot { PINE } else { DIM });
            c.txt(x + 34, y + 8, w - 344, &a.title, 15, true, INK);
            c.txt(
                x + w - 297,
                y + 9,
                124,
                p.priority.label(),
                13,
                false,
                if p.priority == Priority::Urgent {
                    RED
                } else {
                    DIM
                },
            );
            c.txt(x + w - 170, y + 9, 89, state, 13, false, DIM);
            c.txt(
                x + w - 80,
                y + 9,
                80,
                a.due.as_deref().unwrap_or(""),
                13,
                false,
                DIM,
            );
            y += 42;
        }
        c.round(x, y, w, 1, 0, FAINT);
        if c.hit("add-task", [x, y + 1, w, 40]) {
            c.round(x, y + 1, w, 40, 4, PAPER);
        }
        c.symbol("add", [x + 12, y + 21], 16, DIM);
        c.txt(x + 33, y + 9, w - 35, "Nouvelle tâche", 14, false, DIM);
        y += 71;
        section(c, [x, y, w], "audio", "Derniers enregistrements");
        c.button(
            "page:all",
            [x + w - 138, y - 3, 138, 30],
            "Tout afficher",
            2,
        );
        y += 36;
        let media = self.store.recent_media();
        if media.is_empty() {
            c.txt(
                x,
                y,
                w,
                "Aucun enregistrement pour le moment.",
                14,
                false,
                DIM,
            );
            y += 48;
        }
        for (i, m) in media.into_iter().take(5) {
            y += self.recording_row(c, x, y, w, i, m);
        }
        let mut first = true;
        for (i, m) in self
            .store
            .meetings
            .iter()
            .enumerate()
            .filter(|(_, m)| !m.demo && m.brief.as_ref().is_some_and(|b| !b.decisions.is_empty()))
            .take(4)
        {
            if first {
                y += 25;
                section(c, [x, y, w], "book", "Dernières décisions");
                first = false;
                y += 36;
            }
            item(
                c,
                [x, y, w],
                &format!("decision:{i}"),
                "file",
                &m.brief.as_ref().unwrap().decisions[0],
                &m.date,
            );
            y += 40;
        }
        if !self.installed.0 || !self.installed.1 {
            item(
                c,
                [x, y, w],
                "prepare",
                "memory",
                "Préparer les modèles de transcription et d’analyse",
                "Sur cet appareil",
            );
            y += 42;
        }
        y
    }
}
