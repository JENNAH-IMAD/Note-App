use super::*;
impl Studio {
    pub(super) fn meeting(&mut self, c: &mut Canvas, left: i32, mut y: i32, size: i32) -> i32 {
        let m = self.m();
        if !m.state.is_empty() {
            y += c.wrap(left, y, size, &m.state, 14, DIM) + 10;
        }
        if !m.demo && m.transcript.is_empty() && m.media.is_some() && !self.installed.0 {
            c.button(
                "page:prefs",
                [left, y, size, 34],
                "Préparer Whisper et FFmpeg dans Paramètres",
                2,
            );
            y += 44;
        }
        if self.tab == 0 && m.brief.is_some() && !m.demo {
            y+=c.wrap(left,y,size,"Synthèse IA à vérifier · consulte les citations avant de confirmer les actions et les chiffres.",13,DIM)+12;
        }
        if self.tab >= 3 {
            return self.journal(c, left, y, size);
        }
        if self.tab == 1 {
            c.button("paste", [left, y + 2, 112, 33], "Éditer le texte", 0);
            c.button("copy", [left + 119, y + 2, 70, 33], "Copier", 0);
            if m.media.is_some() {
                c.button("transcribe", [left + 196, y + 2, 104, 33], "Transcrire", 1)
            }
            y += 51;
            if m.items.iter().any(|r| r.kind == "segment") && !self.busy {
                if m.media.is_some() {
                    c.button(
                        "media-open",
                        [left, y, size, 34],
                        "Ouvrir l’enregistrement complet",
                        2,
                    );
                    y += 47;
                }
                let mut rows: Vec<_> = m.items.iter().filter(|r| r.kind == "segment").collect();
                rows.sort_by_key(|v| v.start);
                let mut current = None;
                for row in rows {
                    let slot = row.start / 40000;
                    if current != Some(slot) {
                        current = Some(slot);
                        let start = slot * 40;
                        let end = if m.duration_ms / 1000 > start {
                            (m.duration_ms / 1000).min(start + 40)
                        } else {
                            start + 40
                        };
                        let label = format!("{}  –  {}", clock(start as f64), clock(end as f64));
                        c.round(left, y, size, 1, 0, FAINT);
                        y += 10;
                        if m.media.is_some() {
                            c.button(&format!("sequence:{slot}"), [left, y, 184, 32], &label, 2);
                        } else {
                            c.txt(left, y, 200, &label, 14, true, PINE);
                        }
                        y += 42;
                    }
                    c.txt(
                        left,
                        y,
                        size,
                        &format!(
                            "{}    {}",
                            clock(row.start as f64 / 1000.),
                            if row.speaker.is_empty() {
                                "Audio"
                            } else {
                                &row.speaker
                            }
                        ),
                        13,
                        true,
                        if row.speaker == "Moi" { PINE } else { DIM },
                    );
                    y += 23;
                    y += c.wrap(
                        left,
                        y,
                        size - 6,
                        row.corrected.as_ref().unwrap_or(&row.text),
                        15,
                        INK,
                    ) + 16;
                }
                return y + 12;
            }
            let body = if !self.live.is_empty() && self.busy {
                self.live.clone()
            } else if m.transcript.is_empty() {
                "Importe un enregistrement ou colle ta transcription.".into()
            } else {
                m.transcript.clone()
            };
            for line in body.lines().take(8000) {
                y += c.wrap(left, y, size - 6, line, 15, INK) + 9
            }
        } else if let Some(b) = &m.brief {
            let l = data::Lang(if b.language.is_empty() {
                if arabic(&b.summary) {
                    "ary"
                } else {
                    "fr"
                }
            } else {
                &b.language
            });
            let link = |c: &mut Canvas, row: &data::Evidence, y: i32| {
                let t = clock(row.start as f64 / 1000.);
                if let Some(i) = m
                    .items
                    .iter()
                    .position(|r| std::ptr::eq(r, row))
                    .filter(|_| m.media.is_some())
                {
                    c.button(
                        &format!("evidence:{}:{i}", self.index),
                        [left, y, 92, 28],
                        &t,
                        2,
                    );
                } else {
                    c.txt(left, y + 3, 92, &t, 13, true, DIM);
                }
            };
            if !m.demo && self.tab == 2 {
                c.button(
                    "meeting-note",
                    [left, y, size, 34],
                    "Créer une note indépendante avec les tâches validées",
                    2,
                );
                y += 48;
            }
            if self.tab == 0 {
                let ht = c.measure(size - 36, &b.summary, 16) + 32;
                c.round(left, y + 4, size, ht, 10, PAPER);
                c.wrap(left + 18, y + 19, size - 36, &b.summary, 16, INK);
                y += ht + 17;
                for (label, items) in [
                    (
                        l.pick("À retenir", "أهم النقط", "Highlights"),
                        &b.highlights,
                    ),
                    (l.pick("Décisions", "آش تقرر", "Decisions"), &b.decisions),
                    (
                        l.pick("Questions", "شنو باقي خاصنا نوضحو", "Open questions"),
                        &b.questions,
                    ),
                ] {
                    if !items.is_empty() {
                        c.txt(left, y, size, label, 17, true, INK);
                        y += 35;
                        for item in items {
                            let (title, src) = item.split_once(" — «").map_or(
                                (item.as_str(), None),
                                |(title, q)| {
                                    (title, m.quoted_segment(q.trim_end_matches('»').trim()))
                                },
                            );
                            let pad = if let Some(row) = src {
                                link(c, row, y);
                                100
                            } else {
                                0
                            };
                            y += (c.wrap(
                                left + pad + 4,
                                y,
                                size - pad - 10,
                                &format!("•   {title}"),
                                15,
                                INK,
                            ) + 9)
                                .max(36);
                        }
                        y += 5;
                        c.round(left, y, size, 1, 0, FAINT);
                        y += 13;
                    }
                }
                for (label, kind) in [
                    (l.pick("Repères", "علامات", "Markers"), 0),
                    (
                        l.pick("Risques à vérifier", "مخاطر للمراجعة", "Possible risks"),
                        1,
                    ),
                    (
                        l.pick(
                            "Chiffres et dates cités",
                            "الأرقام والتواريخ",
                            "Numbers and dates",
                        ),
                        2,
                    ),
                    (l.pick("À l’écran · OCR", "نص الشاشة", "On screen · OCR"), 3),
                ] {
                    let mut count = 0;
                    for row in &m.items {
                        let text = row.corrected.as_ref().unwrap_or(&row.text);
                        let include = match kind {
                            0 => row.kind == "repère",
                            1 => {
                                row.kind == "segment"
                                    && [
                                        "risque",
                                        "bloqu",
                                        "retard",
                                        "risk",
                                        "blocked",
                                        "delay",
                                        "خطر",
                                        "تأخير",
                                    ]
                                    .iter()
                                    .any(|w| text.to_lowercase().contains(w))
                            }
                            2 => row.kind == "segment" && text.chars().any(char::is_numeric),
                            _ => row.kind == "capture" && !text.trim().is_empty(),
                        };
                        if !include {
                            continue;
                        }
                        if count == 0 {
                            c.txt(left, y, size, label, 17, true, INK);
                            y += 35;
                        }
                        link(c, row, y);
                        let mut excerpt: String = text.chars().take(180).collect();
                        if text.chars().nth(180).is_some() {
                            excerpt.push('…');
                        }
                        if excerpt.is_empty() {
                            excerpt = row.caption.clone();
                        }
                        y +=
                            (c.wrap(left + 102, y + 3, size - 108, &excerpt, 14, INK) + 16).max(39);
                        count += 1;
                        if count == 6 {
                            break;
                        }
                    }
                    if count > 0 {
                        y += 10;
                    }
                }
            }
            c.txt(
                left,
                y,
                size,
                l.pick("Actions", "شنو خاص يتدار", "Next actions"),
                17,
                true,
                PINE,
            );
            y += 34;
            for (j, a) in b.actions.iter().enumerate() {
                y += c.wrap(left, y, size, &a.title, 16, INK) + 4;
                c.txt(
                    left,
                    y,
                    size - 100,
                    &format!(
                        "{}   ·   {}",
                        a.owner,
                        a.due
                            .as_deref()
                            .unwrap_or(l.pick("Sans date", "بلا تاريخ", "No due date"))
                    ),
                    13,
                    true,
                    DIM,
                );
                if m.media.is_some() {
                    c.button(
                        &format!("listen:{j}"),
                        [left + size - 90, y, 90, 28],
                        "▶ Écouter",
                        2,
                    )
                }
                y += 31;
                if self.tab == 2 {
                    let source = l.pick("Source", "المصدر", "Source");
                    y += c.wrap(
                        left,
                        y,
                        size,
                        &format!("{source} · « {} »", a.evidence),
                        13,
                        DIM,
                    ) + 21;
                }
            }
            if self.tab == 2 {
                for d in &b.decisions {
                    if let Some((_, src)) = d.split_once(" — «") {
                        y += c.wrap(
                            left,
                            y,
                            size,
                            &format!("{} · «{}", l.pick("Décision", "القرار", "Decision"), src),
                            13,
                            DIM,
                        ) + 14;
                    }
                }
            }
            if !m.proposals.is_empty() {
                c.button(
                    "planner:review",
                    [left, y, size, 34],
                    &format!("{} proposition(s) à valider", m.proposals.len()),
                    1,
                );
                y += 46;
            }
            for a in &m.manual {
                y += c.wrap(
                    left,
                    y,
                    size,
                    &format!("{} · {}", a.title, status(m, a)),
                    15,
                    INK,
                ) + 10;
                if let Some(row) = m.source(a) {
                    link(c, row, y);
                    y += (c.wrap(left + 102, y + 3, size - 108, &a.evidence, 13, DIM) + 14).max(38);
                }
            }
            if b.actions.is_empty() && m.proposals.is_empty() && m.manual.is_empty() {
                c.txt(
                    left,
                    y,
                    size,
                    l.pick(
                        "Aucune action attribuée.",
                        "ما تعيّنات حتى مهمة.",
                        "No actions assigned.",
                    ),
                    14,
                    false,
                    DIM,
                );
                y += 30
            }
        } else {
            c.txt(
                left,
                y + 15,
                size,
                "Préparer le compte rendu",
                19,
                true,
                INK,
            );
            y += 58;
            if m.transcript.is_empty() {
                y += c.wrap(
                    left,
                    y,
                    size,
                    "Ajoute du texte ou lance la transcription du média avant l’analyse locale.",
                    15,
                    DIM,
                ) + 21;
                c.button("paste", [left, y, 140, 36], "Ajouter du texte", 0);
                if m.media.is_some() {
                    c.button("transcribe", [left + 150, y, 120, 36], "Transcrire", 1)
                }
                y += 55;
            } else {
                c.txt(left, y, size, "Aperçu des passages clés", 14, true, PINE);
                y += 32;
                y += c.wrap(left, y, size, &ai::instant(&m.transcript), 15, INK) + 12
            }
        }
        y
    }
}
