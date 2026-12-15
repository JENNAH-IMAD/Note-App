use super::migration::import_legacy;
use super::*;
impl Store {
    pub fn empty_library() -> Self {
        Self {
            pages: vec![],
            desktop_layout: true,
            prefs: Prefs {
                mini: true,
                dark: true,
                lang: "mix".into(),
                ..Default::default()
            },
            ..Default::default()
        }
    }
    pub fn load(root: &Path) -> Result<Self> {
        let db = root.join("studio.db");
        if db.try_exists()? {
            return super::database::read(&db);
        }
        fs::create_dir_all(root)?;
        let mut store = Self::load_snapshot(root)?;
        // Older files treated urgency as a workflow state. Keep it through later status changes.
        for m in store.meetings.iter_mut().chain([&mut store.personal]) {
            m.statuses.retain(|k, state| {
                if state != "Urgent" {
                    return true;
                }
                m.plans.entry(k.clone()).or_default().priority = Priority::Urgent;
                false
            });
        }
        let parent = root.parent().unwrap_or(root);
        for p in [
            root.join("studio.json"),
            root.join("studio-precedent.json"),
            parent.join("reunions.json"),
            parent.join("suivi-pro.json"),
            parent.join("mode-pro.txt"),
        ] {
            if p.try_exists()? {
                let dir = root.join("avant-sqlite");
                fs::create_dir_all(&dir)?;
                let copy = dir.join(p.file_name().unwrap());
                if !copy.try_exists()? {
                    fs::copy(&p, &copy)?;
                }
                ensure!(
                    fs::read(&p)? == fs::read(&copy)?,
                    "Copie de migration différente. Vérifie avant-sqlite."
                );
            }
        }
        super::database::initialize(root, &store)?;
        Ok(store)
    }
    fn load_snapshot(root: &Path) -> Result<Self> {
        let file = root.join("studio.json");
        if file.try_exists()? {
            return read_json(&file).context("État local illisible. Le fichier original est conservé. Vérifie la copie studio-precedent.json.");
        }
        let backup = root.join("studio-precedent.json");
        if backup.try_exists()? {
            return read_json(&backup)
                .context("La copie de secours est illisible. Aucune donnée écrasée.");
        }
        let mut store = if let Some(parent) = root.parent().filter(|_| {
            root.file_name()
                .is_some_and(|n| n.eq_ignore_ascii_case("Rust"))
        }) {
            if parent.join("reunions.json").try_exists()? {
                import_legacy(parent).context("Impossible de reprendre les anciennes réunions. Les données existantes restent intactes.")?
            } else {
                Self::default()
            }
        } else {
            Self::default()
        };
        if store.meetings.is_empty() {
            store.meetings.push(demo());
        }
        if store.pages.is_empty() {
            store.pages = welcome();
        }

        Ok(store)
    }
    pub fn save(&self, root: &Path) -> Result<()> {
        if !root.join("studio.db").try_exists()? {
            ensure!(
                !root.join("studio.json").try_exists()?
                    && !root.join("studio-precedent.json").try_exists()?,
                "Ouvre la bibliothèque avant de sauvegarder."
            );
            return super::database::initialize(root, self);
        }
        super::database::write(&root.join("studio.db"), self)
    }
}

pub(super) fn read_json<T: serde::de::DeserializeOwned>(file: &Path) -> Result<T> {
    let raw =
        fs::read(file).with_context(|| format!("Lecture impossible de {}", file.display()))?;
    serde_json::from_slice(raw.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&raw))
        .with_context(|| format!("JSON incorrect dans {}", file.display()))
}
pub(super) fn replace(mut f: NamedTempFile, file: &Path) -> Result<()> {
    f.flush()?;
    f.as_file().sync_all()?;
    f.persist(file).map_err(|e| e.error).with_context(|| {
        format!(
            "Ferme le fichier s’il est ouvert puis réessaie. Écriture impossible dans {}",
            file.display()
        )
    })?;
    Ok(())
}
#[test]
fn empty_library_stays_empty() -> Result<()> {
    let d = tempfile::tempdir()?;
    let root = d.path().join("Rust");
    fs::create_dir(&root)?;
    fs::write(d.path().join("reunions.json"), "[]")?;
    Store::empty_library().save(&root)?;
    let s = Store::load(&root)?;
    assert!(
        s.meetings.is_empty()
            && s.pages.is_empty()
            && s.personal.actions().count() == 0
            && s.messages.is_empty()
            && s.prefs.mini
    );
    Ok(())
}
