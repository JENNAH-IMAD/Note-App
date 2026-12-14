use super::*;
impl Studio {
    pub(super) fn memory(&mut self, c: &mut Canvas, x: i32, mut y: i32, size: i32) -> i32 {
        c.panel(x, y, size, 124);
        c.txt(
            x + 18,
            y + 13,
            size - 36,
            if self.query.is_empty() {
                "Que veux-tu retrouver dans tes réunions ?"
            } else {
                &self.query
            },
            18,
            true,
            INK,
        );
        c.button("find", [x + 18, y + 62, 170, 40], "Chercher un passage", 0);
        c.button("ask", [x + 202, y + 62, 175, 40], "Poser une question", 1);
        if !self.answer.is_empty() {
            c.button("copy", [x + 390, y + 62, 97, 40], "Copier", 0)
        }
        if !self.exchanges.is_empty() {
            c.button(
                "questions",
                [x + 500, y + 62, size.min(672) - 518, 40],
                "Historique",
                2,
            );
        }
        y += 144;
        if !self.answer.is_empty() {
            y += c.wrap(x, y, size, &self.answer, 16, INK) + 26;
        }
        c.txt(x, y, size, "Passages sources", 17, true, PINE);
        y += 37;
        let result = if self.answer.is_empty() {
            sources(&self.store, &self.query)
        } else {
            self.passages.clone()
        };
        y += c.wrap(
            x,
            y,
            size,
            if result.is_empty() {
                "Aucune source personnelle disponible. Importe une réunion ou change de mots-clés."
            } else {
                &result
            },
            15,
            DIM,
        );
        y
    }
}
