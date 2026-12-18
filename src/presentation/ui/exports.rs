use super::*;
impl Studio {
    pub(super) fn exports(&mut self, c: &mut Canvas, x: i32, mut y: i32, size: i32) -> i32 {
        for (title, options) in [
            (
                "Réunion sélectionnée et calendrier",
                vec![
                    ("pdf", "PDF"),
                    ("json", "JSON"),
                    ("zip", "Réunion ZIP"),
                    ("ics", "Tâches ICS"),
                ],
            ),
            (
                "Compte rendu",
                vec![
                    ("docx", "Word"),
                    ("md", "Markdown"),
                    ("mail", "Mail de suivi"),
                    ("direction", "Synthèse"),
                ],
            ),
            (
                "Suivi des réunions",
                vec![
                    ("xlsx", "Excel"),
                    ("csv", "CSV"),
                    ("week", "Bilan sur 7 jours"),
                    ("agenda", "Ordre du jour"),
                ],
            ),
            (
                "Montage et texte",
                vec![
                    ("txt", "Texte"),
                    ("srt", "Sous-titres"),
                    ("wav", "Audio WAV"),
                    ("mp4", "Vidéo MP4"),
                ],
            ),
        ] {
            c.panel(x, y, size, 114);
            c.txt(x + 18, y + 16, size - 36, title, 17, true, INK);
            for (j, (id, label)) in options.iter().enumerate() {
                let b = (size - 28) / 4;
                c.button(
                    &format!("export:{id}"),
                    [x + 18 + j as i32 * b, y + 56, b - 9, 39],
                    label,
                    // Equal formats: none of them looks pre-selected.
                    2,
                );
            }
            y += 130
        }
        toggle(
            c,
            x,
            y,
            size,
            "clean",
            "Réduire le bruit avec FFmpeg lors de l’export audio ou vidéo",
            self.clean,
        );
        y += 64;
        y+=c.wrap(x,y,size,"Le montage s’applique à une nouvelle copie. Le mail est un brouillon au format texte. Aucun document n’est envoyé.",14,DIM);
        y
    }
}
