use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    #[default]
    Text,
    Heading,
    Subheading,
    Bullet,
    Todo,
    Quote,
    Rule,
}
impl Kind {
    pub const ALL: [Self; 7] = [
        Self::Text,
        Self::Heading,
        Self::Subheading,
        Self::Bullet,
        Self::Todo,
        Self::Quote,
        Self::Rule,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Text => "Texte",
            Self::Heading => "Titre 1",
            Self::Subheading => "Titre 2",
            Self::Bullet => "Liste à puces",
            Self::Todo => "Liste de tâches",
            Self::Quote => "Citation",
            Self::Rule => "Séparateur",
        }
    }
    pub fn size(self) -> i32 {
        match self {
            Self::Heading => 26,
            Self::Subheading => 21,
            _ => 16,
        }
    }
    pub fn following(self) -> Self {
        match self {
            Self::Todo | Self::Bullet => self,
            _ => Self::Text,
        }
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Block {
    pub kind: Kind,
    pub text: String,
    pub checked: bool,
}
impl Block {
    pub fn new(kind: Kind, text: &str) -> Self {
        Self {
            kind,
            text: text.into(),
            checked: false,
        }
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SessionNote {
    pub when: chrono::NaiveDateTime,
    pub notes: String,
    pub name: String,
    pub participants: String,
}
impl SessionNote {
    pub fn date(&self) -> String {
        use chrono::Datelike;
        let months = [
            "janvier",
            "février",
            "mars",
            "avril",
            "mai",
            "juin",
            "juillet",
            "août",
            "septembre",
            "octobre",
            "novembre",
            "décembre",
        ];
        format!(
            "{} {} {}",
            self.when.day(),
            months[self.when.month0() as usize],
            self.when.year()
        )
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Document {
    pub session: Option<SessionNote>,
    pub title: String,
    pub blocks: Vec<Block>,
    pub parent: Option<usize>,
    pub favorite: bool,
    pub full_width: bool,
    pub meetings: Vec<String>,
    pub trashed: bool,
    pub icon: usize,
    pub edited: i64,
}
impl Document {
    pub fn display_name(&self) -> String {
        if let Some(room) = &self.session {
            if self.title == "Notes de réunion" || self.title.trim().is_empty() {
                return format!(
                    "{} · {}",
                    room.when.format("%d/%m %H:%M"),
                    if room.name.trim().is_empty() {
                        "Réunion"
                    } else {
                        room.name.trim()
                    }
                );
            }
        }
        self.name().into()
    }
    pub fn name(&self) -> &str {
        if self.title.trim().is_empty() {
            "Sans titre"
        } else {
            &self.title
        }
    }
    pub fn matches(&self, query: &str) -> bool {
        self.name().to_lowercase().contains(query)
            || self.session.as_ref().is_some_and(|s| {
                [&s.name, &s.notes, &s.participants]
                    .iter()
                    .any(|v| v.to_lowercase().contains(query))
            })
            || self
                .blocks
                .iter()
                .any(|b| b.text.to_lowercase().contains(query))
    }
    pub fn apply_template(&mut self, template: usize) {
        let (icon, title, sections) = match template {
            0 => (
                4,
                "Notes de réunion",
                ["Ordre du jour", "Décisions", "Actions à mener"],
            ),
            1 => (
                6,
                "Plan de projet",
                ["Objectif", "Livrables", "Prochaines étapes"],
            ),
            _ => (2, "Ma semaine", ["Priorités", "À suivre", "À terminer"]),
        };
        self.icon = icon;
        if self.title.trim().is_empty() {
            self.title = title.into();
        }
        self.blocks.clear();
        for (i, section) in sections.into_iter().enumerate() {
            self.blocks.push(Block::new(Kind::Subheading, section));
            self.blocks.push(Block::new(
                if template == 2 || i == 2 {
                    Kind::Todo
                } else {
                    Kind::Text
                },
                "",
            ));
        }
        self.touch();
    }
    pub fn touch(&mut self) {
        self.edited = Local::now().timestamp_millis();
    }
}
pub fn welcome() -> Vec<Document> {
    vec![Document {
        title: "Premiers pas".into(), icon:1, blocks:vec![
            Block::new(Kind::Text,"Bienvenue dans ton espace de travail. Clique sur ce texte pour le modifier ou crée une page avec Ctrl + N."),
            Block::new(Kind::Subheading,"Prendre ses marques"),
            Block::new(Kind::Todo,"Créer une première page"),
            Block::new(Kind::Todo,"Taper / sur une ligne vide pour choisir un bloc"),
            Block::new(Kind::Todo,"Ajouter la page aux favoris avec l’étoile"),
            Block::new(Kind::Subheading,"Pendant une réunion"),
            Block::new(Kind::Text,"Clique sur Enregistrer en haut de la page. Confirme la capture, prends tes notes et retrouve ici le lien vers la réunion."),
            Block::new(Kind::Quote,"Utilise Ctrl + K pour retrouver une page, une tâche ou une réunion."),
        ], ..Default::default()
    }]
}
impl Store {
    // Slots are stable. Moving to the trash never reindexes pages or their children.
    /// Delete only the selected page. Its children remain recoverable from Trash.
    pub fn purge_notes(&mut self, root: &Path, ids: &[usize]) -> Result<()> {
        ensure!(
            !ids.is_empty()
                && ids.windows(2).all(|p| p[0] < p[1])
                && ids
                    .iter()
                    .all(|&id| self.pages.get(id).is_some_and(|p| p.trashed)),
            "Sélection de corbeille incorrecte."
        );
        let previous = self.pages.clone();
        let mut pos = 0;
        self.pages.retain_mut(|p| {
            let remove = ids.binary_search(&pos).is_ok();
            pos += 1;
            if let Some(parent) = p.parent {
                match ids.binary_search(&parent) {
                    Ok(_) => {
                        p.parent = None;
                        p.trashed = true;
                    }
                    Err(count) => p.parent = Some(parent - count),
                }
            }
            !remove
        });
        if let Err(error) = self.save(root) {
            self.pages = previous;
            return Err(error);
        }
        Ok(())
    }
    pub fn session_page(&mut self) -> usize {
        let i = self.new_page(None);
        self.pages[i].title = "Notes de réunion".into();
        self.pages[i].blocks.clear();
        self.pages[i].session = Some(SessionNote {
            when: Local::now().naive_local(),
            ..Default::default()
        });
        i
    }
    pub fn new_page(&mut self, parent: Option<usize>) -> usize {
        let index = self.pages.len();
        let mut d = Document {
            parent,
            blocks: vec![Block::default()],
            ..Default::default()
        };
        d.touch();
        self.pages.push(d);
        index
    }
    pub fn depth(&self, id: usize) -> Option<usize> {
        let mut next = Some(id);
        let mut depth = 0;
        while let Some(i) = next {
            let doc = self.pages.get(i)?;
            if doc.trashed || depth >= self.pages.len() {
                return None;
            }
            next = doc.parent;
            depth += 1;
        }
        Some(depth - 1)
    }
    pub fn tree(&self) -> Vec<(usize, usize)> {
        let mut children = vec![vec![]; self.pages.len() + 1];
        let mut todo = vec![];
        for (i, d) in self.pages.iter().enumerate() {
            if d.trashed {
                continue;
            }
            if let Some(parent) = d.parent {
                if parent < i {
                    children[parent].push(i);
                }
            } else {
                todo.push((i, 0));
            }
        }
        let mut result = vec![];
        while let Some((i, depth)) = todo.pop() {
            result.push((i, depth));
            todo.extend(children[i].iter().map(|&id| (id, depth + 1)));
        }
        result
    }
    pub fn recent_pages(&self) -> Vec<usize> {
        let mut ids: Vec<_> = (0..self.pages.len())
            .filter(|i| self.depth(*i).is_some())
            .collect();
        ids.sort_by_key(|&i| std::cmp::Reverse((self.pages[i].edited, i)));
        ids
    }
}
#[test]
fn archive_tree_and_restore_local_pages() -> Result<()> {
    let root = tempfile::tempdir()?;
    let mut s = Store::default();
    let top = s.new_page(None);
    let child = s.new_page(Some(top));
    let p = &mut s.pages[child];
    p.favorite = true;
    p.blocks[0] = Block::new(Kind::Todo, "Réserver un créneau");
    p.blocks[0].checked = true;
    assert_eq!(s.depth(child), Some(1));
    s.pages[top].trashed = true;
    assert!(!s.recent_pages().contains(&child));
    s.save(root.path())?;
    let mut s = Store::load(root.path())?;
    s.pages[top].trashed = false;
    assert!(s.pages[child].favorite && s.pages[child].blocks[0].checked);
    assert!(s.pages[child].matches("créneau"));
    s.pages[top].parent = Some(child);
    assert_eq!(s.depth(child), None);
    Ok(())
}

#[test]
fn previous_library_opens_with_editable_guide() -> Result<()> {
    let mut old = serde_json::to_value(Store::default())?;
    old.as_object_mut().unwrap().remove("pages");
    let old: Store = serde_json::from_value(old)?;
    assert_eq!(old.pages.len(), 1);
    assert!(old.pages[0].matches("ctrl"));
    Ok(())
}

#[test]
fn templates_keep_title_and_use_editable_blocks() {
    for i in 0..3 {
        let mut d = Document {
            title: "Client".into(),
            ..Default::default()
        };
        d.apply_template(i);
        assert_eq!(d.title, "Client");
        assert_eq!(d.blocks.len(), 6);
        assert_eq!(d.blocks[5].kind, Kind::Todo);
    }
}
impl Store {
    pub fn meeting_note(&mut self, index: usize) -> Result<usize> {
        let m = self.meetings.get(index).context("Réunion introuvable")?;
        let mut d = Document {
            title: format!("Suivi · {}", m.title),
            meetings: vec![m.id.clone()],
            ..Default::default()
        };
        d.blocks.push(Block::new(
            Kind::Quote,
            &format!("{} · {}", m.date, m.title),
        ));
        if let Some(b) = &m.brief {
            d.blocks
                .push(Block::new(Kind::Heading, "Objectifs et synthèse"));
            d.blocks.push(Block::new(Kind::Text, &b.summary));
            for item in b.highlights.iter().chain(&b.decisions) {
                d.blocks.push(Block::new(Kind::Bullet, item));
            }
        }
        d.blocks.push(Block::new(Kind::Heading, "Tâches validées"));
        for a in m.actions() {
            let mut t = Block::new(
                Kind::Todo,
                &format!(
                    "{} · {} · {}",
                    a.title,
                    m.plan(a).priority.label(),
                    m.plan(a).period()
                ),
            );
            t.checked = status(m, a) == "Terminé";
            d.blocks.push(t);
        }
        if m.actions().next().is_none() {
            d.blocks.push(Block::new(Kind::Todo, ""));
        }
        d.blocks.push(Block::new(Kind::Heading, "Notes"));
        d.blocks.push(Block::default());
        d.touch();
        self.pages.push(d);
        Ok(self.pages.len() - 1)
    }
    pub fn remove_meeting(&mut self, index: usize) -> Result<()> {
        ensure!(index < self.meetings.len(), "Réunion introuvable");
        let id = self.meetings.remove(index).id;
        for p in &mut self.pages {
            p.meetings.retain(|v| v != &id);
        }
        Ok(())
    }
}
#[test]
fn independent_meeting_note() -> Result<()> {
    let mut s = Store::default();
    let mut m = Meeting {
        id: uid(),
        uuid: uid(),
        title: "Réunion".into(),
        ..Default::default()
    };
    m.add_task("Préparer le devis", "", "")?;
    s.meetings.push(m);
    let i = s.meeting_note(0)?;
    s.remove_meeting(0)?;
    assert!(s.pages[i].meetings.is_empty());
    assert!(s.pages[i]
        .blocks
        .iter()
        .any(|b| b.kind == Kind::Todo && b.text.contains("devis")));
    Ok(())
}

#[test]
fn purge_note_survives_reload_and_preserves_links() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let mut store = Store::empty_library();
    let id = store.session_page();
    store.pages[id].title = "private-deleted-page".into();
    store.pages[id].session.as_mut().unwrap().notes = "private-body".into();
    store.meetings.push(super::demo());
    store.pages[id].meetings.push(store.meetings[0].id.clone());
    let child = store.new_page(Some(id));
    store.new_page(Some(child));
    let other = store.new_page(None);
    store.new_page(Some(other));
    store.save(root)?;
    assert!(store.purge_notes(root, &[id]).is_err());
    store.pages[id].trashed = true;
    store.save(root)?;
    store.purge_notes(root, &[id])?;
    let saved = Store::load(root)?;
    assert_eq!(saved.pages.len(), 4);
    assert!(saved.pages[0].trashed && saved.pages[0].parent.is_none());
    assert_eq!(saved.pages[1].parent, Some(0));
    assert_eq!(saved.pages[3].parent, Some(2));
    assert_eq!(saved.meetings.len(), 1);
    let db = rusqlite::Connection::open(root.join("studio.db"))?;
    let found:i64=db.query_row("SELECT count(*) FROM records WHERE instr(body,'private-deleted-page') OR instr(body,'private-body')",[],|r|r.get(0))?;
    assert_eq!(found, 0);
    Ok(())
}
#[test]
fn purge_last_page_rolls_back_on_failure() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::empty_library();
    s.new_page(None);
    s.pages[0].trashed = true;
    s.save(dir.path())?;
    assert!(s.purge_notes(&dir.path().join("studio.db"), &[0]).is_err());
    assert!(s.pages[0].trashed);
    s.purge_notes(dir.path(), &[0])?;
    assert!(Store::load(dir.path())?.pages.is_empty());
    Ok(())
}
