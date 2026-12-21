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
                "Écriture de la darija  ·  Mix Maroc et Darija : 3, 7, 9 et mots français en français",
                "script",
                &p.darija_script,
                vec![("latin", "Lettres latines"), ("arabic", "Lettres arabes")],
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
            // Segmented control: a soft track, the choice drawn as a black island pill.
            c.round(x + 17, y + 43, size - 34, 39, 20, SOFT);
            let bw = (size - 40) / opts.len() as i32;
            let at = |k: usize| [x + 20 + k as i32 * bw, y + 46, bw, 33];
            let pill = opts
                .iter()
                .position(|(code, _)| *code == sel)
                .map_or([0; 4], |k| segment_pill(c, key, at(k)));
            for (k, (code, name)) in opts.iter().enumerate() {
                segment(c, &format!("{key}:{code}"), at(k), name, *code == sel, pill);
            }
            y += 105;
        }
        c.panel(x, y, size, 53);
        c.txt(
            x + 17,
            y + 17,
            size - 205,
            &format!(
                "Langue de transcription  ·  {}",
                speech::language_name(&p.speech).unwrap_or("détection automatique")
            ),
            14,
            true,
            INK,
        );
        c.button(
            "speech-language",
            [x + size - 181, y + 9, 164, 34],
            "Changer la langue",
            0,
        );
        y += 65;
        c.panel(x, y, size, 53);
        c.txt(x + 17, y + 17, size - 205, "Effets sonores", 14, true, INK);
        c.button(
            "ui-sounds",
            [x + size - 181, y + 9, 164, 34],
            if p.ui_sounds {
                "Désactiver les sons"
            } else {
                "Activer les sons"
            },
            0,
        );
        y += 65;
        c.panel(x, y, size, 65);
        c.txt(
            x + 17,
            y + 10,
            size - 205,
            "Sons pendant la capture",
            14,
            true,
            INK,
        );
        c.txt(
            x + 17,
            y + 34,
            size - 205,
            "Peuvent être entendus dans l’enregistrement",
            12,
            false,
            DIM,
        );
        c.button(
            "capture-sounds",
            [x + size - 181, y + 15, 164, 34],
            if p.capture_sounds {
                "Désactiver"
            } else {
                "Activer"
            },
            0,
        );
        y += 77;
        // While the voice launch is on, the listener says what it hears.
        let voice = if cfg!(test) || !crate::platform::voice::enabled() {
            None
        } else {
            Some(crate::platform::voice::status().map_or_else(
                || ("L’écoute démarre…".to_owned(), 2),
                |s| s.summary(chrono::Local::now().naive_local()),
            ))
        };
        c.panel(x, y, size, 354);
        toggle(
            c,
            x + 17,
            y + 4,
            size - 34,
            "mini-auto",
            "Démarrer en mode NoteAI Mini",
            p.mini,
        );
        y += 49;
        // The registry is the truth: the listener starts with Windows.
        toggle(
            c,
            x + 17,
            y + 4,
            size - 34,
            "voice",
            "Commandes vocales « NoteAI »",
            !cfg!(test) && crate::platform::voice::enabled(),
        );
        y += 49;
        // What the listener hears, and the orders it understands.
        let room = size - 52 - 168;
        if let Some((line, tone)) = voice {
            let dot = match tone {
                1 => 0x34c759,
                2 => 0xff9f0a,
                _ => 0xff3b30,
            };
            c.round(x + 19, y - 6, 8, 8, 4, dot);
            c.txt(x + 34, y - 13, room, &line, 13, false, DIM);
        } else {
            c.txt(
                x + 17,
                y - 13,
                room + 17,
                "Lance, mets en pause, arrête ou annule une réunion à la voix",
                13,
                false,
                DIM,
            );
        }
        c.button(
            "voice-help",
            [x + size - 175, y - 10, 158, 32],
            "Voir les commandes",
            0,
        );
        y += 42;
        toggle(
            c,
            x + 17,
            y - 4,
            size - 34,
            "voice-spoken",
            "Réponses parlées aux commandes vocales",
            p.spoken,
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
        c.txt(x, y, size, "Capture", 17, true, INK);
        y += 33;
        c.panel(x, y, size, 206);
        toggle(
            c,
            x + 17,
            y + 4,
            size - 34,
            "countdown",
            "Compte à rebours 3-2-1 avant la capture",
            p.countdown,
        );
        y += 49;
        let silence = match p.silence_stop {
            0 => "Jamais".to_string(),
            v => format!("Après {v} min sans son · sauvegarde"),
        };
        let longest = match p.max_minutes {
            0 => "Sans limite".to_string(),
            v if v % 60 == 0 => format!("{} h", v / 60),
            v if v > 60 => format!("{} h {}", v / 60, v % 60),
            v => format!("{v} min"),
        };
        let microphone = if p.microphone.is_empty() {
            "Micro par défaut de Windows"
        } else {
            p.microphone_name.as_str()
        };
        for (id, title, value, action) in [
            ("microphone", "Microphone", microphone, "Choisir"),
            (
                "silence-stop",
                "Arrêt automatique",
                silence.as_str(),
                "Modifier",
            ),
            (
                "max-duration",
                "Durée maximale",
                longest.as_str(),
                "Modifier",
            ),
        ] {
            c.txt(x + 17, y + 8, 198, title, 14, true, INK);
            c.txt(x + 218, y + 8, size - 338, value, 14, false, DIM);
            c.button(id, [x + size - 106, y + 2, 89, 34], action, 0);
            y += 50;
        }
        y += 18;
        y += c.wrap(
            x,
            y,
            size,
            "Pendant une capture  ·  Ctrl+Maj+M repère  ·  Ctrl+Maj+P image  ·  Ctrl+Maj+Espace pause  ·  Ctrl+Maj+Fin arrêter et enregistrer",
            13,
            DIM,
        );
        y += 26;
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
        let hint = if active {
            "Liaison active. Coupe-la pour révoquer le code."
        } else {
            "Accès privé facultatif avec Node.js. Une adresse HTTPS est nécessaire sur téléphone."
        };
        y += c.wrap(x, y, size, hint, 14, DIM) + 22;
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
