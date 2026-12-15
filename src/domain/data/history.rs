use super::*;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Revision {
    pub saved: String,
    pub brief: Brief,
}
impl Meeting {
    pub fn preserve_accepted(&mut self) {
        if let Some(brief) = &self.brief {
            if !self.demo {
                for a in &brief.actions {
                    if !self.manual.iter().any(|v| key(v) == key(a)) {
                        self.manual.push(a.clone());
                    }
                }
            }
        }
    }
    pub fn replace_brief(&mut self, next: Option<Brief>) {
        if let Some(brief) = self.brief.take() {
            self.history.insert(
                0,
                Revision {
                    saved: Local::now().format("%d/%m %H:%M").to_string(),
                    brief,
                },
            );
            self.history.truncate(10);
        }
        self.brief = next;
    }
    pub fn restore(&mut self, index: usize) -> Result<()> {
        ensure!(index < self.history.len(), "Version introuvable");
        let revision = self.history.remove(index);
        let mut b = revision.brief;
        if !self.demo {
            self.preserve_accepted();
            b.actions.clear();
        }
        self.replace_brief(Some(b));
        Ok(())
    }
}
#[test]
fn reversible_history() {
    let mut m: Meeting = serde_json::from_str("{}").unwrap();
    for _ in 0..14 {
        m.replace_brief(Some(example("fr")));
    }
    m.replace_brief(Some(example("en")));
    assert_eq!(m.history.len(), 10);
    m.restore(0).unwrap();
    assert_eq!(m.brief.as_ref().unwrap().language, "fr");
    assert_eq!(m.history[0].brief.language, "en");
    assert!(m.restore(20).is_err());
}
