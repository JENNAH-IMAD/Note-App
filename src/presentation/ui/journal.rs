use super::*;
impl Studio {
    pub(super) fn journal(&self, c: &mut Canvas, x: i32, mut y: i32, w: i32) -> i32 {
        let m = self.m();
        if self.tab == 6 {
            c.txt(
                x,
                y,
                w,
                if m.project.is_empty() {
                    "Projet à définir"
                } else {
                    &m.project
                },
                21,
                true,
                INK,
            );
            y += 37;
            c.button(
                "metadata",
                [x, y, w, 34],
                "Modifier le projet, la série ou les participants",
                2,
            );
            y += 44;
            y += c.wrap(
                x,
                y,
                w,
                &format!(
                    "Série · {}     Participants · {}",
                    m.series,
                    m.participants.join(", ")
                ),
                14,
                DIM,
            ) + 20;
            let mut group: Vec<_> = self
                .store
                .meetings
                .iter()
                .enumerate()
                .filter(|(i, v)| {
                    *i == self.index || (!m.project.is_empty() && v.project == m.project)
                })
                .collect();
            group.sort_by_key(|(i, m)| (std::cmp::Reverse(m.date.clone()), *i));
            if let Some((_, prev)) = group
                .iter()
                .skip_while(|(i, _)| *i != self.index)
                .skip(1)
                .find(|(_, v)| !m.series.is_empty() && m.series == v.series)
            {
                c.txt(x, y, w, "Depuis la dernière réunion", 17, true, INK);
                y += 32;
                if let Some(b) = &prev.brief {
                    y += c.wrap(x, y, w, &b.decisions.join("\n"), 14, DIM) + 8;
                }
                for a in prev.actions().filter(|a| status(prev, a) != "Terminé") {
                    y += c.wrap(
                        x,
                        y,
                        w,
                        &format!("{} · {}", status(prev, a), a.title),
                        14,
                        INK,
                    ) + 6;
                }
                y += 15;
            }
            for (i, v) in group {
                c.button(
                    &format!("select:{i}"),
                    [x, y, w, 32],
                    &format!("{} · {}", v.date, v.title),
                    0,
                );
                y += 41;
                if let Some(b) = &v.brief {
                    for d in &b.decisions {
                        y += c.wrap(x, y, w, d, 14, DIM) + 6;
                    }
                }
                for (j, a) in v.actions().enumerate() {
                    c.button(
                        &format!("task:{i}:{j}"),
                        [x, y, w, 30],
                        &format!("{} · {}", status(v, a), a.title),
                        2,
                    );
                    y += 35;
                }
                y += 18;
            }
            return y;
        }
        if self.tab == 5 {
            c.txt(x, y, w, "Fiche de l’enregistrement", 18, true, INK);
            y += 38;
            if let Some(p) = &m.media {
                let kind = if m.is_video() { "Vidéo" } else { "Audio" };
                let time = if m.duration_ms == 0 {
                    "Non renseignée".into()
                } else {
                    clock(m.duration_ms as f64 / 1000.)
                };
                for (label, value) in [
                    ("Date", m.timestamp_label()),
                    ("Type", kind.into()),
                    ("Source", m.source_label().into()),
                    ("Durée", time),
                    ("Traitement", m.media_status().into()),
                    (
                        "Fichier",
                        p.file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_string(),
                    ),
                ] {
                    c.round(x, y, w, 1, 0, FAINT);
                    c.txt(x, y + 9, 110, label, 14, false, DIM);
                    y += c.wrap(x + 117, y + 8, w - 118, &value, 14, INK) + 18;
                }
                for v in m.items.iter().filter(|v| v.kind == "piste") {
                    c.txt(
                        x,
                        y + 2,
                        w,
                        &format!("Piste · {}", v.speaker),
                        14,
                        false,
                        DIM,
                    );
                    y += 28;
                }
                y += 12;
                c.button("tab:1", [x, y, w, 36], "Lire dans le Studio", 1);
                y += 44;
                let bw = (w - 8) / 2;
                c.button("page:edit", [x, y, bw, 34], "Montage", 2);
                c.button("folder", [x + bw + 8, y, bw, 34], "Dossier des médias", 2);
                y += 48;
            } else {
                y += c.wrap(
                    x,
                    y,
                    w,
                    "Cette réunion ne contient aucun fichier audio ou vidéo.",
                    14,
                    DIM,
                ) + 20;
            }
            if !m.demo {
                c.button("meeting-note", [x, y, w, 34], "Créer une note de suivi", 0);
                y += 42;
                c.button("rename", [x, y, w, 34], "Renommer la réunion", 0);

                y += 42;
                c.button(
                    "remove-meeting",
                    [x, y, w, 34],
                    "Retirer de la bibliothèque",
                    3,
                );
                y += 46;
                y += c.wrap(
                    x,
                    y,
                    w,
                    "Les fichiers restent sur le PC après le retrait de la réunion.",
                    13,
                    DIM,
                );
            }
            return y + 20;
        }
        let mut rows: Vec<_> = m
            .items
            .iter()
            .enumerate()
            .filter(|(_, v)| v.kind != "piste" && (self.tab == 4 || v.kind == "capture"))
            .collect();
        rows.sort_by_key(|(_, v)| v.start);
        if rows.is_empty() {
            y += c.wrap(
                x,
                y,
                w,
                "Aucun élément horodaté. Ajoute un repère ou une capture pendant l’enregistrement.",
                15,
                DIM,
            ) + 20;
        }
        for (i, v) in rows {
            let time = clock(v.start as f64 / 1000.);
            if m.media.is_some() {
                c.button(
                    &format!("evidence:{}:{i}", self.index),
                    [x, y, 95, 30],
                    &time,
                    2,
                );
            } else {
                c.txt(x, y, w, &time, 14, false, DIM);
            }
            c.txt(
                x + 106,
                y + 3,
                w - 110,
                &format!("{}   {}   {}", v.kind, v.speaker, v.caption),
                14,
                true,
                INK,
            );
            y += 36;
            if v.kind == "capture" {
                if !v.thumbnail.is_empty() {
                    c.thumbnail(x, y, 208, &v.thumbnail);
                }
                for (k, (cmd, label)) in [
                    ("view-image", "Ouvrir l’image"),
                    ("image-task", "Créer une tâche"),
                    ("remove-image", "Supprimer"),
                ]
                .iter()
                .enumerate()
                {
                    c.button(
                        &format!("{cmd}:{i}"),
                        [x + 218, y + k as i32 * 40, w - 218, 32],
                        label,
                        if k == 1 { 2 } else { 0 },
                    );
                }
                y += 130;
            } else if v.kind == "segment" {
                c.button(
                    &format!("correct:{i}"),
                    [x + w - 96, y - 37, 96, 29],
                    "Corriger",
                    0,
                );
            }

            y += c.wrap(x, y, w, v.corrected.as_ref().unwrap_or(&v.text), 15, INK) + 14;
            c.round(x, y, w, 1, 0, FAINT);
            y += 12;
        }
        if self.tab == 4 {
            for a in m.actions() {
                y += c.wrap(
                    x,
                    y,
                    w,
                    &format!("Tâche · {} · {}", a.title, status(m, a)),
                    14,
                    INK,
                ) + 9;
            }
            for r in &m.history {
                y += c.wrap(
                    x,
                    y,
                    w,
                    &format!("{} · {}", r.saved, r.brief.summary),
                    14,
                    DIM,
                ) + 9;
            }
        }
        y
    }
}
