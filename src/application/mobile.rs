//! The desktop remains the sole writer of its SQLite library.
//! Only an explicitly started local companion may submit requests.
use super::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    os::windows::process::CommandExt,
    process::{Child, Command, Stdio},
};

pub(crate) struct Link {
    dir: tempfile::TempDir,
    child: Child,
}
impl Drop for Link {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
const ASSETS: &[(&str, &[u8])] = &[
    ("server.mjs", include_bytes!("../../mobile/server.mjs")),
    ("index.html", include_bytes!("../../mobile/index.html")),
    ("app.js", include_bytes!("../../mobile/app.js")),
    ("style.css", include_bytes!("../../mobile/style.css")),
    ("sw.js", include_bytes!("../../mobile/sw.js")),
    ("icon-180.png", include_bytes!("../../mobile/icon-180.png")),
    ("icon-192.png", include_bytes!("../../mobile/icon-192.png")),
    ("icon-512.png", include_bytes!("../../mobile/icon-512.png")),
    ("icon.svg", include_bytes!("../../mobile/icon.svg")),
    (
        "app.webmanifest",
        include_bytes!("../../mobile/app.webmanifest"),
    ),
];
fn revision<T: serde::Serialize>(item: &T) -> Result<String> {
    Ok(Sha256::digest(serde_json::to_vec(item)?)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>())
}
fn snapshot(s: &Store) -> Result<Value> {
    let mut rows = Vec::new();
    for i in s.recent_pages() {
        let p = &s.pages[i];
        let text = p
            .session
            .as_ref()
            .map(|r| r.notes.clone())
            .unwrap_or_else(|| {
                p.blocks
                    .iter()
                    .map(|b| b.text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n")
            });
        let editable = p.session.is_some() || p.blocks.iter().all(|b| b.kind == Kind::Text);
        rows.push(json!({"kind":"note","id":i,"rev":revision(p)?,"title":p.display_name(),"body":text,"editable":editable}));
    }
    for (i, m) in s
        .meetings
        .iter()
        .chain([&s.personal])
        .enumerate()
        .filter(|(_, m)| !m.demo)
    {
        if i < s.meetings.len() {
            rows.push(json!({"kind":"meeting","id":m.id,"title":m.title,"body":m.transcript,"date":m.date,"state":m.media_status(),"playable":m.media.is_some()}));
        }
        for a in m.actions() {
            rows.push(json!({"kind":"task","id":a.id,"title":a.title,"body":a.owner,"date":a.due,"done":status(m,a)=="Terminé"}));
        }
    }
    Ok(json!({"rows":rows}))
}
// Internal reply for the companion only. Never accept a path from the browser.
fn playback(root: &std::path::Path, file: &std::path::Path) -> Result<Value> {
    let media = fs::canonicalize(root.join("medias")).context("Médias indisponibles")?;
    let file = fs::canonicalize(file).context("Fichier absent sur le PC")?;
    ensure!(
        file.parent() == Some(media.as_path()),
        "Fichier externe. Ouvre-le sur le PC."
    );
    let mime = match file
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "wav" => "audio/wav",
        "m4a" => "audio/mp4",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "ogg" => "audio/ogg",
        "mp3" => "audio/mpeg",
        _ => anyhow::bail!("Format à ouvrir sur le PC"),
    };
    let meta = file.metadata()?;
    ensure!(
        meta.is_file() && meta.len() <= 256 * 1024 * 1024,
        "Ouvre ce fichier volumineux sur le PC."
    );
    Ok(json!({"stream":file,"mime":mime}))
}

#[test]
fn external_files_are_never_shared() -> Result<()> {
    let root = tempfile::tempdir()?;
    fs::create_dir(root.path().join("medias"))?;
    for path in ["out.wav", "medias/studio.db"] {
        let file = root.path().join(path);
        fs::write(&file, b"sample")?;
        assert!(playback(root.path(), &file).is_err());
    }
    Ok(())
}

fn apply(store: &mut Store, q: &Value) -> Result<()> {
    let title = q["title"].as_str().unwrap_or_default().trim();
    let body = q["body"].as_str().unwrap_or_default();
    ensure!(
        title.chars().count() <= 250
            && body.len() <= 200_000
            && !body.contains('\0')
            && !title.contains('\0'),
        "Texte invalide ou trop long."
    );
    match q["op"].as_str() {
        Some("note") | Some("trash") => {
            let trash = q["op"] == "trash";
            ensure!(trash || !title.is_empty(), "Titre requis.");
            let i = if q["id"].is_null() && !trash {
                store.new_page(None)
            } else {
                let i = q["id"].as_u64().context("Note absente")? as usize;
                ensure!(
                    store.depth(i).is_some() && q["rev"] == revision(&store.pages[i])?,
                    "Note modifiée sur le PC. Actualise avant de continuer."
                );
                i
            };
            let p = &mut store.pages[i];
            if trash {
                p.trashed = true;
                return Ok(());
            }
            if let Some(room) = p.session.as_mut() {
                room.notes = body.into();
            } else {
                ensure!(
                    p.blocks.iter().all(|b| b.kind == Kind::Text),
                    "Ouvre cette note structurée sur le PC."
                );
                p.blocks = body
                    .split('\n')
                    .map(|t| Block::new(Kind::Text, t))
                    .collect();
            }
            p.title = title.to_string();
            p.touch();
        }
        Some("task") => store
            .personal
            .add_task(title, "", q["date"].as_str().unwrap_or(""))?,
        Some("done") => {
            let id = q["id"].as_str().context("Tâche absente")?;
            let done = q["done"].as_bool().context("Statut absent")?;
            for m in store
                .meetings
                .iter_mut()
                .chain([&mut store.personal])
                .filter(|m| !m.demo)
            {
                let k = m.actions().find(|a| a.id == id).map(key);
                if let Some(k) = k {
                    if let Some(p) = m.plans.get_mut(&k) {
                        p.notified = done;
                    }
                    m.statuses
                        .insert(k, if done { "Terminé" } else { "À suivre" }.into());
                    return Ok(());
                }
            }
            anyhow::bail!("Tâche absente")
        }
        _ => anyhow::bail!("Action inconnue"),
    }
    Ok(())
}

impl Link {
    fn start(code: &str) -> Result<(Self, String)> {
        let dir = tempfile::tempdir()?;
        for (name, data) in ASSETS {
            fs::write(dir.path().join(name), data)?;
        }
        let sounds = dir.path().join("sounds");
        fs::create_dir(&sounds)?;
        for (name, bytes) in crate::platform::sounds::CLIPS {
            fs::write(sounds.join(format!("{name}.wav")), bytes)?;
        }
        let node = PathBuf::from(std::env::var_os("ProgramFiles").context("Dossier Windows")?)
            .join("nodejs/node.exe");
        let mut cmd = Command::new(node);
        cmd.arg("server.mjs")
            .current_dir(dir.path())
            .env("STUDIO_CODE", code)
            .env_remove("NODE_OPTIONS")
            .stdin(Stdio::piped())
            .creation_flags(0x08000000);
        #[cfg(test)]
        cmd.env("STUDIO_HOST", "127.0.0.1")
            .env("STUDIO_PORT", "48429")
            .env_remove("STUDIO_CERT")
            .env_remove("STUDIO_KEY");
        let child = cmd
            .spawn()
            .context("Installe Node.js 22 dans Program Files.")?;
        let mut link = Link { child, dir };
        let ready = link.dir.path().join("ready");
        for _ in 0..60 {
            if ready.is_file() || link.child.try_wait()?.is_some() {
                break;
            }
            thread::sleep(std::time::Duration::from_millis(25));
        }
        let address = fs::read_to_string(ready)
            .context("Liaison impossible. Vérifie le port 48217 et la configuration HTTPS.")?;
        Ok((link, address))
    }
}
impl Studio {
    #[cfg(test)]
    pub(crate) fn check_link(&mut self) -> Result<()> {
        use std::time::{Duration, Instant};
        let code = uid();
        let (link, address) = Link::start(&code)?;
        self.link = Some(link);
        let mut test = Command::new("node")
            .arg("scripts/test-link.mjs")
            .env("LINK_ORIGIN", address)
            .env("LINK_CODE", code)
            .creation_flags(0x08000000)
            .spawn()?;
        let start = Instant::now();
        loop {
            self.mobile_tick(false);
            if let Some(result) = test.try_wait()? {
                ensure!(result.success(), "Échec du client de test");
                break;
            }
            if start.elapsed() > Duration::from_secs(20) {
                let _ = test.kill();
                let _ = test.wait();
                anyhow::bail!("Délai du test mobile dépassé");
            }
            thread::sleep(Duration::from_millis(15));
        }
        self.link = None;
        let stored = Store::load(&self.root)?;
        assert!(stored.pages.iter().any(|p| p.title == "Essai mobile"));
        let media = stored.meetings.last().unwrap().media.as_ref().unwrap();
        assert_eq!(fs::read(media)?, vec![0; 64]);
        Ok(())
    }

    pub(super) fn mobile_toggle(&mut self) -> Result<()> {
        if self.link.take().is_some() {
            self.status = "Liaison coupée".into();
            return Ok(());
        }
        if !host::confirm(self.main,"Autoriser une connexion par code à tes notes, tâches, transcriptions et fichiers audio et vidéo du Studio ? Les appareils associés pourront modifier les notes simples, gérer les tâches et envoyer des enregistrements. Active uniquement sur un PC de confiance."){return Ok(())}
        let code = uid().replace('-', "");
        let (link, address) = Link::start(&code)?;
        self.link = Some(link);
        host::message(self.main,&format!("Ouvre {address}\n\nCode privé de cette session\n{code}\n\nSur un autre appareil, utilise une adresse HTTPS privée configurée sur le PC. Le code expire après 8 heures et est révoqué après 10 essais incorrects. Coupe la liaison après utilisation."));
        Ok(())
    }
    pub(crate) fn mobile_tick(&mut self, editing: bool) {
        let Some(link) = &mut self.link else { return };
        if !matches!(link.child.try_wait(), Ok(None)) {
            let reason = fs::read_to_string(link.dir.path().join("closed")).unwrap_or_default();
            self.link = None;
            self.status = match reason.as_str() {
                "locked" => "Liaison coupée après des codes incorrects",
                "expired" => "Code de liaison expiré. Réactive la liaison.",
                _ => "Liaison interrompue",
            }
            .into();
            host::redraw(self.main);
            return;
        }
        let dir = link.dir.path().to_owned();
        let file = dir.join("request");
        if !file.is_file() {
            return;
        }
        let result = (|| -> Result<Value> {
            let q: Value = serde_json::from_slice(&fs::read(&file)?)?;
            fs::remove_file(&file)?;
            if q["op"] == "play" {
                let id = q["id"].as_str().context("Réunion absente")?;
                let file = self
                    .store
                    .meetings
                    .iter()
                    .find(|m| !m.demo && m.id == id)
                    .and_then(|m| m.media.as_ref())
                    .context("Fichier absent")?;
                return playback(&self.root, file);
            }
            if q["op"] == "list" {
                return snapshot(&self.store);
            }
            ensure!(
                !editing && !self.busy && self.picked.is_empty(),
                "PC occupé. Termine la saisie ou le traitement et réessaie."
            );
            let mut draft = self.store.clone();
            let mut upload = None;
            if q["op"] == "audio" {
                let ext = q["ext"].as_str().context("Format absent")?;
                ensure!(
                    matches!(ext, "webm" | "ogg" | "mp4" | "m4a" | "wav"),
                    "Format incorrect"
                );
                let title = q["title"].as_str().context("Titre requis")?.trim();
                ensure!(
                    !title.is_empty() && title.len() <= 1000 && !title.contains('\0'),
                    "Titre incorrect"
                );
                let dest = self.root.join("medias").join(format!("{}.{ext}", uid()));
                fs::copy(dir.join("upload"), &dest)?;
                draft.meetings.push(Meeting {
                    id: uid(),
                    uuid: uid(),
                    title: title.into(),
                    media: Some(dest.clone()),
                    capture_source: "Téléphone".into(),
                    date: Local::now().format("%Y-%m-%d").to_string(),
                    state: if self.installed.0 {
                        "En file".into()
                    } else {
                        String::new()
                    },
                    ..Default::default()
                });
                upload = Some(dest);
            } else {
                apply(&mut draft, &q)?;
            }
            if let Err(e) = draft.save(&self.root) {
                if let Some(path) = upload {
                    let _ = fs::remove_file(path);
                }
                return Err(e);
            }
            self.store = draft;
            if self.page == Page::Document && self.store.depth(self.doc).is_none() {
                self.page = Page::Pages;
                self.track_view();
            }
            self.hits.clear();
            self.status = "Mise à jour depuis le navigateur".into();
            host::redraw(self.main);
            Ok(json!({"ok":true}))
        })();
        let value = result.unwrap_or_else(|e| json!({"error":e.to_string()}));
        let tmp = dir.join("out.tmp");
        if fs::write(&tmp, value.to_string())
            .and_then(|_| fs::rename(tmp, dir.join("response")))
            .is_err()
        {
            self.link = None;
        }
    }
}
#[test]
fn mobile_conflicts_and_task_roundtrip() -> Result<()> {
    let mut store = Store::empty_library();
    apply(
        &mut store,
        &json!({"op":"note","title":"Projet","body":"مرحبا"}),
    )?;
    let first = snapshot(&store)?["rows"][0].clone();
    let update = json!({"op":"note","id":first["id"],"rev":first["rev"],"title":"Projet","body":"Version 2"});
    apply(&mut store, &update)?;
    assert!(apply(&mut store, &update).is_err());
    apply(&mut store, &json!({"op":"task","title":"Revoir"}))?;
    let id = store.personal.manual[0].id.clone();
    apply(&mut store, &json!({"op":"done","id":id,"done":true}))?;
    let root = tempfile::tempdir()?;
    store.save(root.path())?;
    let rows = snapshot(&Store::load(root.path())?)?;
    assert_eq!(rows["rows"][1]["done"], true);
    assert_eq!(rows["rows"][0]["body"], "Version 2");
    Ok(())
}
