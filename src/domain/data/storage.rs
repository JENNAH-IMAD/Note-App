use super::migration::import_legacy;
use super::*;
impl Store {
    pub fn load(root: &Path) -> Result<Self> {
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
        store.save(root)?;
        Ok(store)
    }
    pub fn save(&self, root: &Path) -> Result<()> {
        fs::create_dir_all(root)?;
        let file = root.join("studio.json");
        let mut fresh = NamedTempFile::new_in(root)?;
        serde_json::to_writer(fresh.as_file_mut(), self)
            .context("Enregistrement local impossible")?;
        fresh.as_file().sync_all()?;
        if file.try_exists()? {
            // Validate before rotating. A malformed source must never displace a good backup.
            let old = fs::read(&file)?;
            let _: Store = serde_json::from_slice(&old)
                .context("État sur disque endommagé. Aucune copie remplacée.")?;
            let mut backup = NamedTempFile::new_in(root)?;
            backup.write_all(&old)?;
            replace(backup, &root.join("studio-precedent.json"))?;
        }
        replace(fresh, &file)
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
