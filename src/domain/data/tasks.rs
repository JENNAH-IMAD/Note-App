use super::*;
impl Meeting {
    pub fn actions(&self) -> impl Iterator<Item = &Action> {
        self.brief
            .iter()
            .flat_map(|b| b.actions.iter())
            .chain(self.manual.iter())
    }
    pub fn add_task(&mut self, title: &str, owner: &str, due: &str) -> Result<()> {
        ensure!(!title.trim().is_empty(), "Titre vide");
        let due = if due.trim().is_empty() {
            None
        } else {
            Some(
                due.trim()
                    .parse::<NaiveDate>()
                    .context("Utilise le format AAAA-MM-JJ")?
                    .to_string(),
            )
        };
        let action = Action {
            id: uid(),
            title: title.trim().into(),
            owner: owner.trim().into(),
            due,
            evidence: String::new(),
            mine: false,
        };
        ensure!(
            !self.actions().any(|a| key(a) == key(&action)),
            "Cette tâche existe déjà pour cette personne."
        );
        self.manual.push(action);
        Ok(())
    }
}
#[test]
fn manual_tasks_survive_regeneration() {
    let mut m = Meeting::default();
    assert!(m.add_task("Test", "Sara", "2026-02-30").is_err());
    m.add_task("Test", "Sara", "").unwrap();
    assert!(m.add_task(" test ", "sara", "").is_err());
    m.replace_brief(Some(example("fr")));
    m.replace_brief(None);
    assert_eq!(m.actions().count(), 1);
}
impl Meeting {
    pub fn source(&self, a: &Action) -> Option<&Evidence> {
        self.quoted_segment(&a.evidence)
    }
    pub fn quoted_segment(&self, quote: &str) -> Option<&Evidence> {
        if quote.trim().is_empty() {
            return None;
        }
        let mut matches = self.items.iter().filter(|v| {
            v.kind == "segment" && v.corrected.as_ref().unwrap_or(&v.text).contains(quote)
        });
        let first = matches.next()?;
        matches.next().is_none().then_some(first)
    }
    pub fn propose(&mut self, b: &mut Brief) {
        for a in std::mem::take(&mut b.actions) {
            let k = canonical(&a.evidence);
            if k.is_empty()
                || self.rejected.contains(&k)
                || self
                    .manual
                    .iter()
                    .chain(&self.proposals)
                    .any(|v| canonical(&v.evidence) == k && key(v) == key(&a))
            {
                continue;
            }
            self.proposals.push(a);
        }
    }
    pub fn duplicate(&self, a: &Action) -> bool {
        self.actions().any(|v| {
            key(v) == key(a)
                || (!v.evidence.is_empty() && canonical(&v.evidence) == canonical(&a.evidence))
        })
    }
    pub fn decide(&mut self, j: usize, accept: bool) -> Result<()> {
        let a = self.proposals.get(j).context("Proposition absente")?;
        if accept {
            ensure!(
                !self.actions().any(|v| key(v) == key(a)),
                "Cette tâche existe déjà. Fusionne ou modifie la proposition."
            );
            self.manual.push(a.clone());
        } else {
            self.rejected.push(canonical(&a.evidence));
        }
        self.proposals.remove(j);
        Ok(())
    }
}
#[test]
fn validation_and_regeneration() -> Result<()> {
    let mut m = Meeting::default();
    let mut b = example("fr");
    m.propose(&mut b);
    assert_eq!(m.actions().count(), 0);
    m.decide(0, true)?;
    let a = &m.manual[0];
    m.statuses.insert(key(a), "En retard".into());
    assert_eq!(status(&m, a), "À suivre");
    m.statuses.insert(key(a), "Terminé".into());
    m.propose(&mut example("fr"));
    assert!(m.proposals.is_empty());
    assert_eq!(status(&m, &m.manual[0]), "Terminé");
    Ok(())
}
