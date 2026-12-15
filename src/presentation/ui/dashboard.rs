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
                &m.transcript,
                "Réunion",
            ));
        }
        recent.sort_by_key(|r| std::cmp::Reverse(r.0));
        recent.truncate(count as usize);
        if recent.len() < count as usize {
            recent.push((
                0,
                "page:open".into(),
                "tasks",
                "Mes tâches",
                "Priorité     Statut     Date",
                "Tableau",
            ));
        }
        if recent.len() < count as usize {
            recent.push((
                0,
                "calendar:home".into(),
                "home",
                "Calendrier",
                "Lun  Mar  Mer  Jeu  Ven",
                "Vue mensuelle",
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
            c.round(xx, y, cw, 135, 11, if hot { 0xbdbdb8 } else { FAINT });
            c.round(
                xx + 1,
                y + 1,
                cw - 2,
                133,
                10,
                if hot { PAPER } else { WHITE },
            );
            c.round(xx + 1, y + 1, cw - 2, 60, 10, SOFT);
            c.round(xx + 1, y + 47, cw - 2, 14, 0, SOFT);
            c.round(xx + 18, y + 12, cw - 36, 46, 4, WHITE);
            c.round(xx + 18, y + 50, cw - 36, 11, 0, WHITE);
            c.txt(xx + 28, y + 13, cw - 56, title, 12, true, INK);
            // A tiny visual preview leaves space for the page icon below.
            let cols = (cw - 58) / 7;
            let bars = snippet.chars().take(96).count() as i32;
            for j in 0..2 {
                let len = (bars - j * cols).clamp(0, cols) * 7;
                if len > 0 {
                    c.round(xx + 28, y + 35 + 6 * j, len, 2, 1, FAINT);
                }
            }
            c.round(xx + 10, y + 44, 33, 33, 7, if hot { PAPER } else { WHITE });
            c.symbol(ic, [xx + 26, y + 60], 24, INK);
            c.txt(xx + 15, y + 77, cw - 27, title, 16, true, INK);
            c.txt(xx + 15, y + 103, cw - 27, kind, 13, false, DIM);
        }
        y += 164;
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
        section(c, [x, y, w], "audio", "Notes de réunion");
        c.tool("new", "add", x + w - 30, y - 2, DIM);
        y += 37;
        for (i, m) in self.store.meetings.iter().enumerate().take(5) {
            item(
                c,
                [x, y, w],
                &format!("select:{i}"),
                "file",
                &m.title,
                if m.demo { "Exemple" } else { &m.date },
            );
            y += 39;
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
