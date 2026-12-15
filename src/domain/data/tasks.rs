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
