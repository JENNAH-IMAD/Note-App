use super::*;
use chrono::{NaiveDateTime, Timelike};

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Notes {
    pub requirements: String,
    pub log: String,
}
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Plan {
    pub notes: Notes,
    pub category: String,
    pub priority: Priority,
    pub start: Option<NaiveDateTime>,
    pub end: Option<NaiveDateTime>,
    pub alarm: Option<NaiveDateTime>,
    pub notified: bool,
    pub hourly: bool,
    pub last_hour: Option<NaiveDateTime>,
}
#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, Ord, PartialOrd, Eq, PartialEq)]
pub enum Priority {
    Urgent,
    First,
    Second,
    #[default]
    Flexible,
}
impl Priority {
    pub const ALL: [Self; 4] = [Self::Urgent, Self::First, Self::Second, Self::Flexible];
    pub fn label(self) -> &'static str {
        match self {
            Self::Urgent => "Urgente",
            Self::First => "P1 · En premier",
            Self::Second => "P2 · Ensuite",
            Self::Flexible => "Flexible",
        }
    }
}
impl Meeting {
    pub fn plan(&self, a: &Action) -> &Plan {
        static EMPTY: std::sync::LazyLock<Plan> = std::sync::LazyLock::new(Plan::default);
        self.plans.get(&key(a)).unwrap_or(&EMPTY)
    }
}
impl Plan {
    pub fn period(&self) -> String {
        match (self.start, self.end) {
            (Some(s), Some(e)) if s.date() == e.date() => {
                format!("{} – {}", s.format("%d/%m %H:%M"), e.format("%H:%M"))
            }
            (Some(s), Some(e)) => {
                format!("{} → {}", s.format("%d/%m %H:%M"), e.format("%d/%m %H:%M"))
            }
            (Some(s), None) => s.format("%d/%m %H:%M").to_string(),
            _ => "Sans créneau".into(),
        }
    }
    pub fn contains(&self, due: Option<NaiveDate>, day: NaiveDate) -> bool {
        due == Some(day)
            || self.alarm.is_some_and(|a| a.date() == day)
            || self
                .start
                .is_some_and(|s| day >= s.date() && day <= self.end.unwrap_or(s).date())
    }
    pub fn set_interval(
        &mut self,
        start: Option<NaiveDateTime>,
        end: Option<NaiveDateTime>,
    ) -> Result<()> {
        ensure!(
            end.is_none() || start.zip(end).is_some_and(|(s, e)| e > s),
            "La fin doit être après le début."
        );
        if self.start != start {
            self.hourly = start.is_some();
            self.last_hour = None;
        }
        self.start = start;
        self.end = end;
        Ok(())
    }
    pub fn set_alarm(&mut self, time: Option<NaiveDateTime>, now: NaiveDateTime) -> Result<()> {
        ensure!(
            time.is_none_or(|a| a >= now.with_second(0).unwrap().with_nanosecond(0).unwrap()),
            "Choisis un rappel à venir."
        );
        if let Some(t) = time {
            ensure!(
                t.and_local_timezone(Local).single().is_some(),
                "Heure locale absente ou ambiguë."
            );
        }
        self.alarm = time;
        self.notified = false;
        Ok(())
    }
}
pub fn parse_time(s: &str) -> Result<NaiveDateTime> {
    let dt = NaiveDateTime::parse_from_str(s.trim(), "%Y-%m-%d %H:%M")
        .context("Exemple de date et heure : 2026-12-18 14:30")?;
    ensure!(
        dt.and_local_timezone(Local).single().is_some(),
        "Cette heure locale est absente ou ambiguë. Choisis une autre heure."
    );
    Ok(dt)
}
impl Store {
    pub fn take_reminders(&mut self, now: NaiveDateTime) -> Vec<String> {
        let mut events = vec![];
        for m in self
            .meetings
            .iter_mut()
            .chain([&mut self.personal])
            .filter(|m| !m.demo && !m.plans.is_empty())
        {
            let pending: Vec<_> = m
                .actions()
                .filter_map(|a| {
                    let p = m.plans.get(&key(a))?;
                    if status(m, a) == "Terminé" {
                        return None;
                    }
                    let exact = p.alarm.filter(|&t| !p.notified && t <= now);
                    let hour = now.with_minute(0)?.with_second(0)?.with_nanosecond(0)?;
                    let scheduled = p.start.filter(|&t| {
                        p.hourly
                            && t.date() == now.date()
                            && now.hour() >= 8
                            && now < t
                            && p.last_hour != Some(hour)
                    });
                    let t = exact.or(scheduled)?;
                    Some((
                        key(a),
                        format!("{}   {}", t.format("%d/%m %H:%M"), a.title),
                        exact.is_some(),
                        hour,
                    ))
                })
                .collect();
            for (k, title, exact, hour) in pending {
                if let Some(p) = m.plans.get_mut(&k) {
                    events.push(title);
                    if exact {
                        p.notified = true;
                    }
                    p.last_hour = Some(hour);
                }
            }
        }
        events
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calendar_includes_whole_interval_and_separate_deadline() -> Result<()> {
        let a = parse_time("2027-01-31 17:00")?;
        let b = parse_time("2027-02-02 11:30")?;
        let mut p = Plan::default();
        assert!(p.set_interval(Some(b), Some(a)).is_err());
        p.set_interval(Some(a), Some(b))?;
        for day in [a.date(), a.date().succ_opt().unwrap(), b.date()] {
            assert!(p.contains(None, day));
        }
        let later = b.date().succ_opt().unwrap();
        assert!(!p.contains(None, later));
        assert!(p.contains(Some(later), later));
        Ok(())
    }
    #[test]
    fn old_urgency_survives_status_changes_and_both_notebooks_roundtrip() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut old = Store::default();
        old.personal.add_task("Devis", "Sara", "")?;
        let k = key(&old.personal.manual[0]);
        old.personal.statuses.insert(k.clone(), "Urgent".to_owned());
        let mut snapshot = serde_json::to_value(&old)?;
        snapshot.as_object_mut().unwrap().remove("notebook");
        snapshot["personal"]
            .as_object_mut()
            .unwrap()
            .remove("plans");
        fs::write(
            dir.path().join("studio.json"),
            serde_json::to_vec(&snapshot)?,
        )?;
        let mut store = Store::load(dir.path())?;
        assert_eq!(store.personal.plans[&k].priority, Priority::Urgent);
        store.personal.statuses.insert(k.clone(), "En cours".into());
        store.notebook.log = "Suivi global".into();
        let p = store.personal.plans.get_mut(&k).unwrap();
        p.category = "Client".into();
        p.notes.requirements = "Livraison\nVérifier le prix".into();
        p.notes.log = "Réponse reçue".into();
        store.save(dir.path())?;
        let saved = Store::load(dir.path())?;
        let p = saved.personal.plan(&saved.personal.manual[0]);
        assert_eq!(p.priority, Priority::Urgent);
        assert_eq!(p.category, "Client");
        assert_eq!(p.notes.requirements, "Livraison\nVérifier le prix");
        assert_eq!(p.notes.log, "Réponse reçue");
        assert_eq!(saved.notebook.log, "Suivi global");
        assert_eq!(saved.personal.statuses[&k], "En cours");
        Ok(())
    }
    #[test]
    fn alarms_can_be_rearmed_or_removed() -> Result<()> {
        let now = parse_time("2027-01-31 17:00")?;
        let mut plan = Plan {
            notified: true,
            ..Plan::default()
        };
        assert!(plan
            .set_alarm(Some(now - chrono::Duration::minutes(1)), now)
            .is_err());
        plan.set_alarm(Some(now), now)?;
        assert!(!plan.notified && plan.contains(None, now.date()));
        plan.set_alarm(None, now)?;
        assert!(!plan.contains(None, now.date()));
        assert!(parse_time("2027-02-31 26:70").is_err());
        Ok(())
    }
    #[test]
    fn reminders_survive_restart_and_skip_completed_tasks() -> Result<()> {
        let mut store = Store::default();
        let now = parse_time("2027-03-12 13:25")?;
        for title in ["Finir", "Fait"] {
            store.personal.add_task(title, "", "")?;
            let k = key(store.personal.manual.last().unwrap());
            store
                .personal
                .plans
                .entry(k.clone())
                .or_default()
                .set_alarm(Some(now), now)?;
            if title == "Fait" {
                store.personal.statuses.insert(k, "Terminé".into());
            }
        }
        assert!(store
            .take_reminders(now - chrono::Duration::minutes(1))
            .is_empty());
        assert_eq!(store.take_reminders(now), vec!["12/03 13:25   Finir"]);
        let mut reloaded: Store = serde_json::from_str(&serde_json::to_string(&store)?)?;
        assert!(reloaded.take_reminders(now).is_empty());
        Ok(())
    }
}
#[test]
fn hourly_until_start() -> Result<()> {
    let mut s = Store::default();
    s.personal.add_task("Appel", "", "")?;
    let k = key(&s.personal.manual[0]);
    let mut p = Plan::default();
    p.set_interval(Some(parse_time("2027-03-01 11:30")?), None)?;
    s.personal.plans.insert(k, p);
    for (time, n) in [
        ("07:30", 0),
        ("08:00", 1),
        ("08:30", 0),
        ("09:00", 1),
        ("11:30", 0),
    ] {
        assert_eq!(
            s.take_reminders(parse_time(&format!("2027-03-01 {time}"))?)
                .len(),
            n
        );
    }
    Ok(())
}
