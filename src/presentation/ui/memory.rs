use super::*;
impl Studio {
    pub(super) fn memory(&mut self, c: &mut Canvas, x: i32, mut y: i32, size: i32) -> i32 {
        // The assistant lives on a black island card lit by the aurora, like Enregistrer.
        let theme = c.dark;
        c.dark = true;
        if theme {
            c.round(x - 1, y - 1, size + 2, 129, 21, island::HOVER);
        }
        c.round(x, y, size, 127, 20, island::BG);
        c.glow(
            [x, y, size, 127],
            x + size - 30,
            y - 20,
            280,
            0.55,
            island::BG,
        );
        c.aurora_round(x + 18, y + 121, size - 36, 2, 1);
        c.txt(
            x + 18,
            y + 13,
            size - 36,
            if self.query.is_empty() {
                "Discute avec NoteAI"
            } else {
                &self.query
            },
            18,
            true,
            INK,
        );
        c.txt(
            x + 18,
            y + 44,
            size - 36,
            "Pose une question ou donne une commande · « NoteAI… » si la voix est activée",
            13,
            false,
            DIM,
        );
        let button_width = ((size - 56) / 3).min(184);
        c.button(
            "ask",
            [x + 18, y + 72, button_width, 38],
            if self.answer.is_empty() {
                "Écrire à NoteAI"
            } else {
                "Autre sujet"
            },
            1,
        );
        c.button(
            "find",
            [x + 28 + button_width, y + 72, button_width, 38],
            "Chercher un passage",
            0,
        );
        if !self.answer.is_empty() && !self.passages.is_empty() {
            c.button(
                "ask-followup",
                [x + 38 + 2 * button_width, y + 72, button_width, 38],
                "Continuer le fil",
                2,
            );
        }
        c.dark = theme;
        y += 144;
        if !self.answer.is_empty() {
            if let Some(previous) = self
                .exchanges
                .iter()
                .find(|turn| turn.question == self.query && turn.answer == self.answer)
                .and_then(|turn| turn.previous_question.as_deref())
            {
                y += c.wrap(
                    x,
                    y,
                    size,
                    &format!("Question précédente · {previous}"),
                    14,
                    DIM,
                ) + 12;
            }
            y += c.wrap(x, y, size, &self.answer, 16, INK) + 14;
            c.button("copy", [x, y, 96, 32], "Copier", 0);
            c.button("assistant-save", [x + 104, y, 154, 32], "Créer une note", 0);
            y += 44;
        }
        if !self.exchanges.is_empty() {
            c.button("questions", [x, y, 108, 32], "Historique", 2);
            c.button("forget", [x + 116, y, 172, 32], "Effacer l’historique", 0);
            y += 46;
        }
        let result = if self.answer.is_empty() {
            sources(&self.store, &self.query)
        } else {
            self.passages.clone()
        };
        let found: Vec<_> = self
            .store
            .meetings
            .iter()
            .enumerate()
            .filter(|(_, m)| !m.demo && result.contains(&format!("{} · {} · ", m.date, m.title)))
            .collect();
        // The sources as moments to hear, not the raw text given to the model.
        if found.is_empty() {
            return y + c.wrap(
                x,
                y,
                size,
                "Aucune source personnelle trouvée. Importe une réunion ou change de mots-clés.",
                15,
                DIM,
            );
        }
        c.txt(x, y, size, "Passages sources", 17, true, INK);
        y += 37;
        for (i, m) in found {
            c.button(
                &format!("select:{i}"),
                [x, y, size, 32],
                &format!("{} · {}", m.date, m.title),
                2,
            );
            y += 38;
            for (j, e) in m
                .items
                .iter()
                .enumerate()
                .filter(|(_, v)| {
                    v.kind == "segment" && !v.text.is_empty() && result.contains(&v.text)
                })
                .take(3)
            {
                c.button(
                    &format!("evidence:{i}:{j}"),
                    [x, y, 130, 28],
                    &format!("Écouter {}", clock(e.start as f64 / 1000.)),
                    0,
                );
                c.txt(x + 140, y + 3, size - 142, &e.text, 14, false, DIM);
                y += 34;
            }
        }
        y
    }
}
