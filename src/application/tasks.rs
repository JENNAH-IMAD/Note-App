use super::*;
impl Studio {
    pub(super) fn task_command(&mut self, cmd: &str, param: &str) -> Result<()> {
        let h = self.main;
        match cmd {
            "review" => {
                let (mi, j) = param.split_once(':').context("Proposition")?;
                let m = self
                    .store
                    .meetings
                    .get_mut(mi.parse::<usize>()?)
                    .context("Réunion")?;
                if j == "all" {
                    if host::confirm(
                        h,
                        "Accepter les propositions sans doublon de cette réunion ?",
                    ) {
                        for k in (0..m.proposals.len()).rev() {
                            if !m.duplicate(&m.proposals[k]) {
                                m.decide(k, true)?;
                            }
                        }
                    }
                } else {
                    let j: usize = j.parse()?;
                    let mut a = m.proposals.get(j).context("Proposition")?.clone();
                    match host::choose(
                        h,
                        &[
                            "Accepter",
                            "Modifier avant validation",
                            "Rejeter",
                            "Fusionner avec une tâche",
                        ],
                        None,
                    ) {
                        Some(0) => m.decide(j, true)?,
                        Some(1) => {
                            let Some(title) = host::input(h, "Titre", &a.title, false) else {
                                return Ok(());
                            };
                            ensure!(!title.trim().is_empty(), "Titre requis");
                            let Some(owner) = host::input(h, "Responsable", &a.owner, false) else {
                                return Ok(());
                            };
                            let Some(date) = host::input(
                                h,
                                "Échéance facultative · AAAA-MM-JJ",
                                a.due.as_deref().unwrap_or(""),
                                false,
                            ) else {
                                return Ok(());
                            };
                            a.title = title;
                            a.owner = owner;
                            a.due = if date.trim().is_empty() {
                                None
                            } else {
                                Some(date.trim().parse::<chrono::NaiveDate>()?.to_string())
                            };
                            m.proposals[j] = a;
                        }
                        Some(2) => m.decide(j, false)?,
                        Some(3) => {
                            ensure!(
                                !m.manual.is_empty(),
                                "Aucune tâche acceptée dans cette réunion."
                            );
                            let labels: Vec<_> =
                                m.manual.iter().map(|v| v.title.as_str()).collect();
                            if let Some(k) = host::choose(h, &labels, None) {
                                let target = &mut m.manual[k];
                                if target.evidence.is_empty() {
                                    target.evidence.clone_from(&a.evidence);
                                } else if target.evidence != a.evidence {
                                    m.plans
                                        .entry(key(target))
                                        .or_default()
                                        .notes
                                        .log
                                        .push_str(&format!("\n{}", a.evidence));
                                }
                                m.decide(j, false)?;
                            }
                        }
                        _ => {}
                    }
                }
                self.save()?;
            }
            "add-task" => {
                let meetings: Vec<_> = self
                    .store
                    .meetings
                    .iter()
                    .enumerate()
                    .filter(|(_, m)| !m.demo)
                    .map(|(i, m)| (i, format!("{} · {}", m.title, m.date)))
                    .collect();
                let mut labels = vec!["Mes tâches personnelles".to_string()];
                labels.extend(meetings.iter().map(|(_, s)| s.clone()));
                let Some(target) = (if meetings.is_empty() {
                    Some(0)
                } else {
                    host::choose(h, &labels, Some(0))
                }) else {
                    return Ok(());
                };
                let Some(title) = host::input(h, "Nouvelle tâche", "", false) else {
                    return Ok(());
                };
                let owner = self
                    .store
                    .prefs
                    .owner
                    .split([',', ';', '\n'])
                    .next()
                    .unwrap_or_default()
                    .trim()
                    .to_string();
                let due = if self.planner == Planner::Calendar {
                    self.calendar_day.to_string()
                } else {
                    String::new()
                };
                if target > 0 {
                    self.store.meetings[meetings[target - 1].0].add_task(&title, &owner, &due)?
                } else {
                    self.store.personal.title = "Mes tâches personnelles".into();
                    self.store.personal.add_task(&title, &owner, &due)?;
                }
                self.scroll = 0;
                self.task_filter = 0;
                let mi = if target > 0 {
                    meetings[target - 1].0
                } else {
                    self.store.meetings.len()
                };
                let m = self.store.meetings.get(mi).unwrap_or(&self.store.personal);
                self.detail = Some((mi, m.actions().count() - 1));
                self.page = Page::Tasks;
                self.status =
                    "Tâche ajoutée · Précise le créneau et le rappel si nécessaire.".into();
            }
            "manage" | "status" | "done" => {
                let (a, b) = param.split_once(':').context("Sélection invalide")?;
                let mi: usize = a.parse()?;
                let ai: usize = b.parse()?;
                let m = if mi == self.store.meetings.len() {
                    &mut self.store.personal
                } else {
                    self.store
                        .meetings
                        .get_mut(mi)
                        .context("Réunion introuvable")?
                };
                if cmd == "manage" {
                    let offset = m.brief.as_ref().map_or(0, |b| b.actions.len());
                    if ai < offset {
                        self.detail = None;
                        self.select(mi);
                        self.page = Page::Home;
                        self.tab = 2;
                        return Ok(());
                    }
                    let idx = ai - offset;
                    let task = m.manual.get(idx).context("Tâche introuvable")?.clone();
                    match host::choose(
                        h,
                        &["Modifier le titre", "Responsable", "Échéance", "Supprimer"],
                        None,
                    ) {
                        Some(3) => {
                            if host::confirm(h, "Supprimer cette tâche manuelle ?") {
                                m.manual.remove(idx);
                                m.plans.remove(&key(&task));
                                self.detail = None;
                                m.statuses.remove(&key(&task));
                                self.scroll = 0;
                            }
                        }
                        Some(field) => {
                            let mut draft = task.clone();
                            let Some(value) = host::input(
                                h,
                                ["Titre", "Responsable", "Échéance · AAAA-MM-JJ"][field],
                                match field {
                                    0 => &draft.title,
                                    1 => &draft.owner,
                                    _ => draft.due.as_deref().unwrap_or(""),
                                },
                                false,
                            ) else {
                                return Ok(());
                            };
                            match field {
                                0 => {
                                    ensure!(!value.trim().is_empty(), "Titre vide");
                                    draft.title = value.trim().into()
                                }
                                1 => draft.owner = value.trim().into(),
                                _ => {
                                    draft.due = if value.trim().is_empty() {
                                        None
                                    } else {
                                        Some(
                                            value
                                                .trim()
                                                .parse::<chrono::NaiveDate>()
                                                .context("Date invalide")?
                                                .to_string(),
                                        )
                                    }
                                }
                            }
                            let old = key(&task);
                            let new = key(&draft);
                            if new != old {
                                ensure!(!m.actions().any(|a| key(a) == new), "Tâche déjà présente");
                                if let Some(p) = m.plans.remove(&old) {
                                    m.plans.insert(new.clone(), p);
                                }
                                if let Some(state) = m.statuses.remove(&old) {
                                    m.statuses.insert(new, state);
                                }
                            }
                            m.manual[idx] = draft;
                        }
                        None => (),
                    }
                    return Ok(());
                }
                let action = m.actions().nth(ai).context("Tâche introuvable")?;
                let status = data::status(m, action);
                let labels = [
                    "À suivre",
                    "En cours",
                    "En attente",
                    "Relance",
                    "Terminé",
                    "À vérifier",
                ];
                let next = if cmd == "done" {
                    if status == "Terminé" {
                        "À suivre"
                    } else {
                        "Terminé"
                    }
                } else {
                    let Some(idx) =
                        host::choose(h, &labels, labels.iter().position(|s| *s == status))
                    else {
                        return Ok(());
                    };
                    labels[idx]
                };
                let k = key(action);
                if next == "Terminé" {
                    if let Some(p) = m.plans.get_mut(&k) {
                        p.notified = true;
                    }
                }
                m.statuses.insert(k, next.to_owned());
                if next == "Terminé" {
                    self.ui_sound("13-tache-terminee");
                }
            }

            _ => anyhow::bail!("Commande inconnue"),
        }
        Ok(())
    }
}
