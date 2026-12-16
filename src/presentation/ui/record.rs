use super::*;
impl Studio {
    pub(super) fn draw_record(&mut self, c: &mut Canvas, x: i32, mut y: i32, size: i32) -> i32 {
        let a = size;
        let rec = self.rec.is_some();
        let starting = self
            .rec
            .as_ref()
            .is_some_and(|ctrl| !ctrl.started.load(Relaxed));
        let paused = self.rec.as_ref().is_some_and(|c| c.paused.load(Relaxed));
        let stopping = self.rec.as_ref().is_some_and(|r| r.stop.load(Relaxed));
        let capture = rec && !paused && !starting && !stopping;
        let status = if stopping {
            "Finalisation…"
        } else if starting {
            "Démarrage des sources…"
        } else if paused {
            "En pause"
        } else if rec {
            "Enregistrement en cours"
        } else {
            "Prêt à enregistrer"
        };
        c.round(x, y, a, 157, 8, PAPER);
        if rec {
            self.capture_light(c, x + 25, y + 28);
        } else {
            c.round(x + 21, y + 24, 8, 8, 4, 0x999994);
        }
        c.txt(x + 42, y + 16, a - 180, status, 14, true, INK);
        c.txt(
            x + 20,
            y + 55,
            163,
            &clock(self.elapsed() as f64),
            34,
            true,
            INK,
        );
        let step = (a - 205) as f32 / 37.;
        for (i, level) in self.meter.iter().enumerate() {
            let height = if capture { 4 + level * 53 / 100 } else { 3 };
            c.round(
                x + 177 + (i as f32 * step) as i32,
                y + 79 - height / 2,
                4,
                height,
                2,
                if capture { RED } else { 0xbdbdb8 },
            );
        }
        c.txt(
            x + 20,
            y + 116,
            a - 42,
            if self.video {
                "Audio et vidéo de l’écran principal"
            } else {
                "Audio uniquement"
            },
            13,
            false,
            DIM,
        );
        y += 174;
        c.panel(x, y, a, 107);
        toggle(
            c,
            x + 20,
            y + 5,
            a / 2 - 39,
            "mic",
            "Microphone",
            self.mic && !self.rec.as_ref().is_some_and(|v| v.muted.load(Relaxed)),
        );
        toggle(
            c,
            x + a / 2 + 15,
            y + 5,
            a / 2 - 35,
            "pc",
            "Son du PC",
            self.pc,
        );
        toggle(
            c,
            x + 20,
            y + 54,
            a / 2 - 39,
            "video",
            "Vidéo de l’écran",
            self.video,
        );
        c.button(
            "snap",
            [x + a / 2 + 15, y + 59, a / 2 - 35, 34],
            "Capture PNG",
            0,
        );
        y += 124;
        c.button(
            "record",
            [x, y, 203, 43],
            if rec {
                "Arrêter et enregistrer"
            } else {
                "Démarrer la capture"
            },
            if rec { 3 } else { 1 },
        );
        if rec {
            c.button(
                "pause",
                [x + 215, y, 118, 43],
                if paused { "Reprendre" } else { "Pause" },
                0,
            )
        }
        if !rec {
            c.button("diagnose", [x + 217, y, 192, 43], "Tester les sources", 0);
        }
        c.button("folder", [x + a - 173, y, 173, 43], "Dossier des médias", 0);
        y += 57;
        if rec {
            c.button("marker", [x, y, 170, 34], "Ajouter un repère", 0);
            c.txt(
                x + 184,
                y + 6,
                a - 185,
                &format!("{} repères et captures", self.pending_items.len()),
                14,
                false,
                DIM,
            );
            y += 46;
        }
        if !rec {
            c.button(
                "snap-settings",
                [x, y, a, 33],
                [
                    "Images · manuelles",
                    "Images · périodiques",
                    "Images · scènes",
                    "Images · fenêtre active",
                ][self.store.prefs.snapshots.min(3)],
                2,
            );
            y += 43;
        } else if self.store.prefs.snapshots > 0 {
            c.txt(x, y, a, "Images automatiques actives", 14, true, RED);
            y += 26;
        }
        if rec && !self.live_transcript.is_empty() {
            if self.live_summary && !self.live.is_empty() {
                c.txt(x, y, a, "Brief en direct", 14, true, INK);
                y += 28 + c.wrap(x, y + 28, a, &self.live, 14, DIM) + 15;
            }
            c.txt(
                x,
                y,
                a,
                "Transcription en direct · provisoire",
                14,
                true,
                INK,
            );
            y += 28 + c.wrap(x, y + 28, a, &self.live_transcript, 14, INK) + 15;
        } else {
            y+=c.wrap(x,y,a,if !self.live.is_empty(){&self.live}else{"Préviens les participants. L’analyse en direct utilise les modèles déjà installés. L’enregistrement reste disponible sans IA."},14,DIM)+15;
        }
        if !rec {
            y += 10;
            c.txt(x, y + 3, a - 153, "Derniers enregistrements", 17, true, INK);
            c.button("page:all", [x + a - 141, y, 141, 31], "Mes réunions", 2);
            y += 40;
            let recent = self.store.recent_media();
            if recent.is_empty() {
                y += c.wrap(
                    x,
                    y,
                    a,
                    "Les enregistrements terminés apparaîtront ici.",
                    14,
                    DIM,
                ) + 20;
            }
            for (i, m) in recent.into_iter().take(5) {
                y += self.recording_row(c, x, y, a, i, m);
            }
        }
        y
    }
}
