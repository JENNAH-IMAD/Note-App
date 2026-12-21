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
        // A faint aurora haze behind the greeting: the page opens with the light of the voice.
        c.glow(
            [x + w / 3, y - 50, w * 2 / 3 + 40, 150],
            x + w - 140,
            y + 10,
            360,
            if c.dark { 0.24 } else { 0.16 },
            WHITE,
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
                "Ouvrir NoteAI Mini",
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
            let hot = c.hit(id, [xx, y, cw, 116]);
            // The record shortcut is a small live activity: black, with the red light.
            if id == "mini" {
                let theme = c.dark;
                c.dark = true;
                let face = if hot { island::RAISED } else { island::BG };
                c.round(xx, y, cw, 116, 18, face);
                // The light of the voice rises from the corner, as on the phone and the site.
                c.glow(
                    [xx - 60, y - 60, cw + 120, 236],
                    xx + cw - 6,
                    y - 18,
                    170,
                    0.62,
                    face,
                );
                c.round(xx + 14, y + 14, 30, 30, 10, island::RAISED);
                if self.rec.is_some() {
                    self.capture_light(c, xx + 29, y + 29);
                } else {
                    c.round(xx + 23, y + 23, 12, 12, 6, island::REC);
                }
                c.txt(xx + 54, y + 18, cw - 64, kind, 12, false, island::MUTED);
                let (title, sub) = if self.rec.is_some() {
                    (clock(self.elapsed() as f64), "Capture en cours".to_string())
                } else {
                    (title.to_string(), snippet.to_string())
                };
                c.txt(xx + 16, y + 56, cw - 32, &title, 17, true, island::TEXT);
                c.txt(xx + 16, y + 82, cw - 32, &sub, 13, false, island::MUTED);
                // The aurora of the identity underlines the main action.
                c.aurora_round(xx + 16, y + 106, cw - 32, 3, 2);
                c.dark = theme;
                continue;
            }
            c.panel(xx, y, cw, 116);
            if hot {
                c.round(xx + 1, y + 1, cw - 2, 114, 15, PAPER);
            }
            c.round(xx + 14, y + 14, 30, 30, 10, if hot { WHITE } else { SOFT });
            c.symbol(ic, [xx + 29, y + 29], 16, INK);
            c.txt(xx + 54, y + 18, cw - 64, kind, 12, false, DIM);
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
            c.txt(xx + 16, y + 56, cw - 32, title, 17, true, INK);
            c.txt(xx + 16, y + 82, cw - 32, sub, 13, false, DIM);
        }
        y += 136;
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
        // Three counters as tiles: a large figure, its label and an arrow on hover.
        let bw = (w - 28) / 3;
        for (k, (cmd, icon, label, num, alert)) in [
            ("planner:review", "tick", "À valider", count, false),
            (
                "page:urgent",
                "clock",
                "Urgentes ou en retard",
                late,
                late > 0,
            ),
            ("dayhome", "calendar", "Aujourd’hui", due, false),
        ]
        .into_iter()
        .enumerate()
        {
            let bx = x + k as i32 * (bw + 14);
            let hot = c.hit(cmd, [bx, y, bw, 72]);
            c.panel(bx, y, bw, 72);
            if hot {
                c.round(bx + 1, y + 1, bw - 2, 70, 15, PAPER);
            }
            // Counts up when the Accueil opens, rolls when the number changes.
            let shown = c.count(&format!("count:{cmd}"), num as i32);
            c.txt(
                bx + 18,
                y + 9,
                bw - 70,
                &shown.to_string(),
                26,
                true,
                if alert { RED } else { INK },
            );
            c.txt(bx + 18, y + 44, bw - 36, label, 13, false, DIM);
            c.round(
                bx + bw - 48,
                y + 16,
                32,
                32,
                16,
                if hot { WHITE } else { SOFT },
            );
            c.symbol(
                if hot { "expand" } else { icon },
                [bx + bw - 32, y + 32],
                15,
                if alert { RED } else { INK },
            );
        }
        y += 96;
        // Offers the voice launch until it is on or put off.
        if !self.store.prefs.voice_hint_hidden && !cfg!(test) && !crate::platform::voice::enabled()
        {
            c.panel(x, y, w, 68);
            c.round(x + 14, y + 14, 40, 40, 20, INK);
            c.symbol(
                "rec",
                [x + 34, y + 34],
                17,
                if c.dark { 0x111113 } else { WHITE },
            );
            // A narrow window gets the short form rather than a cut sentence.
            let narrow = w < 800;
            c.txt(
                x + 68,
                y + 13,
                w - 330,
                if narrow {
                    "Pilote NoteAI à la voix"
                } else {
                    "« NoteAI » : ouvre, lance ou arrête une réunion à la voix"
                },
                15,
                true,
                INK,
            );
            c.txt(
                x + 68,
                y + 37,
                w - 330,
                if narrow {
                    "« NoteAI, lance une réunion » · sur ce PC"
                } else {
                    "Français, anglais, arabe et darija · reconnaissance sur ce PC"
                },
                13,
                false,
                DIM,
            );
            c.button(
                "voice-later",
                [x + w - 236, y + 16, 106, 36],
                "Plus tard",
                0,
            );
            c.button("voice", [x + w - 120, y + 16, 104, 36], "Activer", 1);
            y += 86;
        }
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
        y += 38;
        y += self.recording_list(c, x, y, w, 5);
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
