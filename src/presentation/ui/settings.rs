use super::*;
impl Studio {
    pub(super) fn settings(&mut self, c: &mut Canvas, x: i32, mut y: i32, size: i32) -> i32 {
        let p = &self.store.prefs;
        c.panel(x, y, size, 70);
        c.icon(
            [x + 14, y, 36, 70],
            if p.dark { '\u{e708}' } else { '\u{e706}' },
            21,
            PINE,
        );
        c.txt(x + 58, y + 10, size - 280, "Apparence", 16, true, INK);
        c.txt(
            x + 58,
            y + 35,
            size - 280,
            if p.dark {
                "Thème sombre"
            } else {
                "Thème clair"
            },
            14,
            false,
            DIM,
        );
        c.button(
            "theme",
            [x + size - 215, y + 16, 198, 38],
            if p.dark {
                "Passer au thème clair"
            } else {
                "Passer au thème sombre"
            },
            2,
        );
        y += 84;
        for (title, key, sel, opts) in [
            (
                "Langue du brief et des réponses  ·  Mixte suit les langues de la réunion",
                "lang",
                &p.lang,
                vec![
                    ("ary", "الدارجة المغربية"),
                    ("fr", "Français"),
                    ("en", "English"),
                    ("mix", "Mixte"),
                ],
            ),
            (
                "Transcription audio  ·  Mix Maroc pour la darija et le français",
                "speech",
                &p.speech,
                vec![
                    ("auto", "Auto · mixte"),
                    ("ma", "Mix Maroc"),
                    ("ary", "Darija"),
                    ("ar", "العربية"),
                    ("fr", "Français"),
                    ("en", "English"),
                ],
            ),
            (
                "Analyse  ·  Précision revérifie les passages sans texte après l’arrêt",
                "mode",
                &p.mode,
                vec![
                    ("auto", "Automatique"),
                    ("fast", "Express"),
                    ("balanced", "Équilibré"),
                    ("quality", "Précision"),
                ],
            ),
        ] {
            c.panel(x, y, size, 94);
            c.txt(x + 17, y + 11, size - 30, title, 15, true, INK);
            let bw = (size - 28) / opts.len() as i32;
            for (k, (code, name)) in opts.iter().enumerate() {
                c.button(
                    &format!("{key}:{code}"),
                    [x + 17 + k as i32 * bw, y + 44, bw - 7, 35],
                    name,
                    if *code == sel { 1 } else { 0 },
                )
            }
            y += 105;
        }
        c.panel(x, y, size, 214);
        toggle(
            c,
            x + 17,
            y + 4,
            size - 34,
            "mini-auto",
            "Démarrer en mode Mini Studio",
            p.mini,
        );
        y += 49;
        for (id, title, v) in [
            ("owner", "Nom et alias", &p.owner),
            ("context", "Contexte de travail", &p.context),
            ("glossary", "Lexique et corrections", &p.glossary),
        ] {
            c.txt(x + 17, y + 8, 198, title, 14, true, INK);
            c.txt(
                x + 218,
                y + 8,
                size - 338,
                if v.is_empty() { "Facultatif" } else { v },
                14,
                false,
                DIM,
            );
            c.button(
                &format!("field:{id}"),
                [x + size - 106, y + 2, 89, 34],
                "Modifier",
                0,
            );
            y += 52;
        }
        y += 25;
        c.txt(x, y, size, "Moteurs locaux", 17, true, INK);
        if let Some(free) = host::free_space(&self.root) {
            c.txt(
                x + 220,
                y,
                size - 220,
                &format!("{free} Go disponibles sur ce disque"),
                14,
                false,
                DIM,
            );
        }
        y += 31;
        c.txt(
            x,
            y,
            size,
            &format!(
                "Whisper Large V3  ·  {}         Ollama  ·  {}",
                if self.installed.0 {
                    "détecté"
                } else {
                    "à préparer"
                },
                if self.installed.1 {
                    "détecté"
                } else {
                    "à préparer"
                }
            ),
            14,
            false,
            DIM,
        );
        y += 37;
        c.button("prepare", [x, y, 205, 36], "Préparer les modèles", 1);
        c.button("ff", [x + 218, y, 180, 36], "Installer FFmpeg", 0);
        y += 50;
        y+=c.wrap(x,y,size,"Prévois une connexion et 20 Go disponibles au premier téléchargement. Laisse Auto pour les discussions multilingues. Ajoute tes noms propres au lexique, un par ligne.",14,DIM);
        y += 24;
        c.txt(x, y, size - 180, "Téléphone et navigateur", 17, true, INK);
        let active = self.link.is_some();
        c.button(
            "mobile",
            [x + size - 164, y, 164, 34],
            if active {
                "Couper la liaison"
            } else {
                "Activer la liaison"
            },
            if active { 3 } else { 0 },
        );
        y += 40;
        y+=c.wrap(x,y,size,if active{"Liaison active. Coupe-la pour révoquer le code."}else{"Accès privé facultatif avec Node.js. Une adresse HTTPS est nécessaire sur téléphone."},14,DIM)+22;
        c.txt(x, y, size, "Bibliothèque locale", 17, true, INK);
        y += 35;
        for (i, (cmd, label)) in [
            ("backup", "Sauvegarder en ZIP"),
            ("recover", "Restaurer une copie"),
            ("original", "Bibliothèque initiale"),
        ]
        .iter()
        .enumerate()
        {
            c.button(cmd, [x + i as i32 * 197, y, 187, 35], label, 0);
        }
        y += 48;
        c.button(
            "minimum",
            [x, y, size, 34],
            &format!("Compte rendu · minimum {} mots", p.minimum),
            0,
        );
        y += 48;
        c.button(
            "orphans",
            [x, y, size, 34],
            "Retrouver les WAV sans réunion après une interruption",
            0,
        );
        y += 48;
        c.button(
            "tray",
            [x, y, size, 34],
            "Masquer dans la zone de notification et garder les rappels actifs",
            2,
        );
        y + 56
    }
}
