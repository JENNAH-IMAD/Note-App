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
        c.round(x, y, a, 211, 16, DARK);
        c.txt(
            x + 24,
            y + 17,
            a - 54,
            if starting {
                "DÉMARRAGE"
            } else if paused {
                "EN PAUSE"
            } else if rec {
                "●    EN DIRECT"
            } else {
                "CAPTURE LOCALE"
            },
            12,
            true,
            MINT,
        );
        c.mid(
            [x, y + 44, a, 52],
            &clock(self.elapsed() as f64),
            36,
            true,
            WHITE,
        );
        for i in 0..37 {
            let ht = if rec { 4 + self.meter[i] * 62 / 100 } else { 3 };
            c.round(
                x + a / 2 - 182 + i as i32 * 10,
                y + 135 - ht / 2,
                5,
                ht,
                3,
                if rec { MINT } else { 0x39756e },
            )
        }
        c.mid(
            [x, y + 172, a, 25],
            if starting {
                "Initialisation des périphériques…"
            } else if paused {
                "Capture en pause"
            } else if rec {
                "Capture en cours"
            } else {
                "En attente de démarrage"
            },
            13,
            false,
            SKY,
        );
        y += 226;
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
                "●    Démarrer la capture"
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
        if rec && !self.live.is_empty() {
            c.txt(
                x,
                y,
                a,
                if self.live_summary {
                    "Brief en direct"
                } else {
                    "Transcription originale"
                },
                14,
                true,
                INK,
            );
            y += 28;
        }
        y+=c.wrap(x,y,a,if !self.live.is_empty(){&self.live}else{"Préviens les participants. L’analyse en direct utilise les modèles déjà installés. L’enregistrement reste disponible sans IA."},14,DIM)+15;
        y
    }
}
