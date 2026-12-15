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
                            let item = item
                                .split_once(" — «")
                                .map_or(item.as_str(), |(title, _)| title);
                            y += c.wrap(left + 4, y, size - 10, &format!("•   {item}"), 15, INK) + 9
                        }
                        y += 5;
                        c.round(left, y, size, 1, 0, FAINT);
                        y += 13;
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
