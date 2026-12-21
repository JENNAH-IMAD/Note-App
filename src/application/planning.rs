use super::*;
use chrono::{Datelike, Duration, Months, NaiveDateTime};
fn edit_notes(h: HWND, notes: &mut Notes, field: &str) {
    let (title, target) = if field == "requirements" {
        (
            "Exigences · objectifs et critères de réussite",
            &mut notes.requirements,
        )
    } else {
        ("Suivi · avancement et prochaines étapes", &mut notes.log)
    };
    if let Some(value) = host::input(h, title, target, true) {
        *target = value;
    }
}
fn time_input(
    h: HWND,
    label: &str,
    default: NaiveDateTime,
) -> Result<Option<Option<NaiveDateTime>>> {
    let Some(value) = host::input(
        h,
        label,
        &default.format("%Y-%m-%d %H:%M").to_string(),
        false,
    ) else {
        return Ok(None);
    };
    Ok(Some(if value.trim().is_empty() {
        None
    } else {
        Some(parse_time(&value)?)
    }))
}
fn choose_alarm(
    h: HWND,
    plan: &Plan,
    now: NaiveDateTime,
    suggested: NaiveDateTime,
) -> Result<Option<Option<NaiveDateTime>>> {
    let mut presets = Vec::new();
    if let Some(start) = plan.start {
        for (label, offset) in [("Au début", 0), ("10 min avant", 10)] {
            if let Some(t) = start
                .checked_sub_signed(Duration::minutes(offset))
                .filter(|&t| t > now)
            {
                presets.push((format!("{label} · {}", t.format("%d/%m à %H:%M")), t));
            }
        }
    }
    let mut labels: Vec<_> = presets.iter().map(|(label, _)| label.as_str()).collect();
    labels.push("Choisir une date et une heure…");
    if plan.alarm.is_some() {
        labels.push("Retirer le rappel");
    }
    if labels.len() > 1 {
        let checked = presets
            .iter()
            .position(|(_, t)| Some(*t) == plan.alarm && !plan.notified);
        let Some(index) = host::choose(h, &labels, checked) else {
            return Ok(None);
        };
        if let Some((_, t)) = presets.get(index) {
            return Ok(Some(Some(*t)));
        }
        if index > presets.len() {
            return Ok(Some(None));
        }
    }
    time_input(
        h,
        "Rappel local · AAAA-MM-JJ HH:MM · vide pour désactiver",
        plan.alarm
            .filter(|&t| t > now)
            .or_else(|| plan.start.filter(|&t| t > now))
            .unwrap_or(suggested),
    )
}

impl Studio {
    pub(super) fn planning_command(&mut self, cmd: &str, param: &str) -> Result<()> {
        let h = self.main;
        match cmd {
            "planner" | "kanban" => {
                self.page = Page::Tasks;
                self.detail = None;
                self.scroll = 0;
                self.planner = match param {
                    "review" => Planner::Review,
                    "calendar" => Planner::Calendar,
                    "agenda" => Planner::Agenda,
                    "notes" => Planner::Notes,
                    "board" => Planner::Board,
                    _ if cmd == "kanban" => Planner::Board,
                    _ => Planner::List,
                };
            }
            "day" => {
                self.page = Page::Tasks;
                self.planner = Planner::Calendar;
                self.calendar_day = param.parse()?;
                self.scroll = 0;
            }
            "month" => {
                let d = self.calendar_day.with_day(1).unwrap();
                self.calendar_day = match param {
                    "next" => d.checked_add_months(Months::new(1)),
                    "prev" => d.checked_sub_months(Months::new(1)),
                    _ => Some(Local::now().date_naive()),
                }
                .context("Date hors limites")?;
                self.scroll = 0;
            }
            "task" => {
                if self.page != Page::Tasks {
                    self.planner = Planner::List;
                    self.page = Page::Tasks;
                    self.task_filter = 0;
                }
                self.detail = if param == "back" {
                    None
                } else {
                    let (m, j) = param.split_once(':').context("Tâche invalide")?;
                    Some((m.parse()?, j.parse()?))
                };
                self.scroll = 0;
            }
            "notebook" => {
                edit_notes(h, &mut self.store.notebook, param);
                self.save()?;
            }
            "plan" => {
                let (mi, j) = self.detail.context("Ouvre une tâche")?;
                let m = if mi == self.store.meetings.len() {
                    &mut self.store.personal
                } else {
                    self.store
                        .meetings
                        .get_mut(mi)
                        .context("Réunion introuvable")?
                };
                let a = m.actions().nth(j).context("Tâche introuvable")?;
                let k = key(a);
                let mut p = m.plan(a).clone();
                let now = Local::now().naive_local();
                let day = a
                    .due
                    .as_ref()
                    .and_then(|d| d.parse().ok())
                    .unwrap_or(self.calendar_day);
                let suggested = day
                    .and_hms_opt(9, 0, 0)
                    .unwrap()
                    .max(now + Duration::minutes(10));
                match param {
                    "requirements" | "log" => edit_notes(h, &mut p.notes, param),
                    "category" => {
                        if let Some(value) = host::input(
                            h,
                            "Type de tâche · appel, livraison, étude…",
                            &p.category,
                            false,
                        ) {
                            p.category = value.trim().into();
                        }
                    }
                    "priority" => {
                        let labels = Priority::ALL.map(Priority::label);
                        if let Some(idx) = host::choose(
                            h,
                            &labels,
                            Priority::ALL.iter().position(|x| *x == p.priority),
                        ) {
                            p.priority = Priority::ALL[idx];
                        }
                    }
                    "interval" => {
                        let Some(start) = time_input(
                            h,
                            "Début · AAAA-MM-JJ HH:MM · vide pour retirer le créneau",
                            p.start.unwrap_or(suggested),
                        )?
                        else {
                            return Ok(());
                        };
                        let end = if let Some(t) = start {
                            let Some(e) = time_input(
                                h,
                                "Fin · AAAA-MM-JJ HH:MM · facultative",
                                p.end.filter(|e| *e > t).unwrap_or_else(|| {
                                    t.checked_add_signed(Duration::hours(1)).unwrap_or(t)
                                }),
                            )?
                            else {
                                return Ok(());
                            };
                            e
                        } else {
                            None
                        };
                        p.set_interval(start, end)?;
                    }
                    "hourly" => {
                        p.hourly = !p.hourly;
                        p.last_hour = None;
                    }
                    "alarm" => {
                        ensure!(
                            status(m, a) != "Terminé",
                            "Rouvre la tâche avant de programmer un rappel."
                        );
                        let Some(time) = choose_alarm(h, &p, now, suggested)? else {
                            return Ok(());
                        };
                        p.set_alarm(time, Local::now().naive_local())?;
                    }
                    _ => anyhow::bail!("Option inconnue"),
                }
                m.plans.insert(k, p);
                self.save()?;
                self.status = "Fiche enregistrée sur ce PC".into();
            }
            _ => (),
        }
        Ok(())
    }
    pub(super) fn alarms(&mut self) {
        let now = Local::now();
        if self.alarm_check == now.timestamp() / 10 {
            return;
        }
        self.alarm_check = now.timestamp() / 10;
        let due = self.store.take_reminders(now.naive_local());
        if due.is_empty() {
            return;
        }
        let body = due.join("\n");
        self.ui_sound("18-rappel");
        self.status = match self.save() {
            Ok(()) => format!("Rappel · {}", due[0]),
            Err(e) => format!("Rappel non sauvegardé · {e}"),
        };
        host::redraw(self.main);
        host::redraw(self.mini);
        // Keep the audio and UI message loops running while Windows shows the reminder.
        thread::spawn(move || unsafe {
            MessageBoxW(
                null_mut(),
                wide(&body).as_ptr(),
                wide("NoteAI · Rappel de tâche").as_ptr(),
                MB_OK | MB_TOPMOST | MB_SETFOREGROUND,
            );
        });
    }
}
