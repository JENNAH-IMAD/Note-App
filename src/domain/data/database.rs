use super::*;
use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};
const SCHEMA:&str="CREATE TABLE records(kind TEXT, pos INTEGER, body BLOB NOT NULL, digest BLOB NOT NULL, PRIMARY KEY(kind,pos));
CREATE VIRTUAL TABLE library USING fts5(pos UNINDEXED, content,tokenize='unicode61 remove_diacritics 2');
PRAGMA user_version=1;";
fn open(path: &Path) -> Result<Connection> {
    let c = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    let v: i64 = c.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    ensure!(
        v == 1,
        "Version SQLite non prise en charge. Original préservé."
    );
    Ok(c)
}
pub(super) fn initialize(root: &Path, s: &Store) -> Result<()> {
    fs::create_dir_all(root)?;
    let temp = NamedTempFile::new_in(root)?;
    {
        let c = Connection::open(temp.path())?;
        c.execute_batch(SCHEMA)?;
    }
    write(temp.path(), s)?;
    let copy = read(temp.path())?;
    ensure!(
        serde_json::to_value(s)? == serde_json::to_value(copy)?,
        "Migration incomplète"
    );
    temp.persist_noclobber(root.join("studio.db"))
        .map_err(|e| e.error)?;
    Ok(())
}
pub(super) fn write(path: &Path, s: &Store) -> Result<()> {
    let mut c = open(path)?;
    c.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;")?;
    let t = c.transaction()?;
    let mut put=t.prepare("INSERT INTO records VALUES(?1,?2,?3,?4) ON CONFLICT(kind,pos) DO UPDATE SET body=excluded.body,digest=excluded.digest WHERE records.digest<>excluded.digest")?;
    let mut add = |kind: &str, i: usize, bytes: Vec<u8>| -> Result<bool> {
        let hash = Sha256::digest(&bytes);
        Ok(put.execute(params![kind, i as i64, bytes, &hash[..]])? != 0)
    };
    add(
        "meta",
        0,
        serde_json::to_vec(&(
            &s.prefs,
            &s.notebook,
            &s.personal,
            s.desktop_layout,
            s.pages.len(),
            s.meetings.len(),
        ))?,
    )?;
    add("messages", 0, serde_json::to_vec(&s.messages)?)?;
    for (i, p) in s.pages.iter().enumerate() {
        add("page", i, serde_json::to_vec(p)?)?;
    }
    for (i, m) in s.meetings.iter().enumerate() {
        if add("meeting", i, serde_json::to_vec(m)?)? {
            let mut body = format!(
                "{}\n{}\n{} {} {}",
                m.title,
                m.transcript,
                m.project,
                m.series,
                m.participants.join(" ")
            );
            for item in &m.items {
                body.push('\n');
                body.push_str(item.corrected.as_ref().unwrap_or(&item.text));
            }
            if let Some(b) = &m.brief {
                body.push_str(&format!("\n{}\n{}", b.summary, b.decisions.join("\n")));
            }
            for a in m.actions() {
                body.push_str(&format!("\n{} {}", a.title, a.evidence));
            }
            t.execute(
                "INSERT OR REPLACE INTO library(rowid,pos,content) VALUES(?1,?2,?3)",
                params![i as i64 + 1, i as i64, body],
            )?;
        }
    }
    drop(put);
    t.execute(
        "DELETE FROM records WHERE (kind='meeting' AND pos>=?1) OR (kind='page' AND pos>=?2)",
        params![s.meetings.len() as i64, s.pages.len() as i64],
    )?;
    t.execute(
        "DELETE FROM library WHERE rowid>?1",
        [s.meetings.len() as i64],
    )?;
    t.commit()?;
    Ok(())
}
pub(super) fn read(path: &Path) -> Result<Store> {
    let c = open(path)?;
    let result: String = c.query_row("PRAGMA quick_check", [], |r| r.get(0))?;
    ensure!(result == "ok", "Base illisible. Restaure une sauvegarde.");
    let mut s = Store::default();
    let mut counts = None;
    let mut q = c.prepare("SELECT kind,pos,body,digest FROM records ORDER BY kind,pos")?;
    let mut rows = q.query([])?;
    while let Some(r) = rows.next()? {
        let bytes: Vec<u8> = r.get(2)?;
        ensure!(
            Sha256::digest(&bytes)[..] == r.get::<_, Vec<u8>>(3)?,
            "Données endommagées"
        );
        let i = usize::try_from(r.get::<_, i64>(1)?).context("Position invalide")?;
        match r.get::<_, String>(0)?.as_str() {
            "messages" => s.messages = serde_json::from_slice(&bytes)?,
            "meta" => {
                let (prefs, notebook, personal, layout, np, nm): (
                    Prefs,
                    Notes,
                    Meeting,
                    bool,
                    usize,
                    usize,
                ) = serde_json::from_slice(&bytes)?;
                s.prefs = prefs;
                s.notebook = notebook;
                s.personal = personal;
                s.desktop_layout = layout;
                counts = Some((np, nm));
            }
            "meeting" if i == s.meetings.len() => s.meetings.push(serde_json::from_slice(&bytes)?),
            "page" if i == s.pages.len() => s.pages.push(serde_json::from_slice(&bytes)?),
            _ => bail!("Structure de bibliothèque invalide"),
        }
    }
    ensure!(
        counts == Some((s.pages.len(), s.meetings.len())),
        "Bibliothèque incomplète"
    );
    Ok(s)
}
/// The preferences alone, without reading the library (the voice listener).
pub fn prefs(root: &Path) -> Result<Prefs> {
    let c = open(&root.join("studio.db"))?;
    let (bytes, digest): (Vec<u8>, Vec<u8>) = c.query_row(
        "SELECT body,digest FROM records WHERE kind='meta' AND pos=0",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    ensure!(
        Sha256::digest(&bytes)[..] == digest[..],
        "Données endommagées"
    );
    use serde::de::IgnoredAny as Skip;
    let (prefs, ..): (Prefs, Skip, Skip, Skip, Skip, Skip) = serde_json::from_slice(&bytes)?;
    Ok(prefs)
}
pub fn search(root: &Path, text: &str) -> Result<Vec<usize>> {
    let c = open(&root.join("studio.db"))?;
    let mut q =
        c.prepare("SELECT pos FROM library WHERE library MATCH ?1 ORDER BY rank LIMIT 100")?;
    let pattern = format!("\"{}\"*", text.replace('"', "\"\""));
    let hits = q
        .query_map([pattern], |r| r.get::<_, i64>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    // Negative positions cannot come from write(); skip them rather than wrap around.
    Ok(hits
        .into_iter()
        .filter_map(|p| usize::try_from(p).ok())
        .collect())
}
#[test]
fn migrate_and_detect_damage() -> Result<()> {
    let d = tempfile::tempdir()?;
    let root = d.path();
    let mut s = Store::default();
    s.session_page();
    for i in 0..500 {
        let mut m = demo();
        m.uuid = uid();
        m.id = i.to_string();
        m.title = format!("Dossier{i}");
        s.meetings.push(m);
    }
    s.pages[0].meetings.push("311".into());
    let bytes = serde_json::to_vec(&s)?;
    fs::write(root.join("studio.json"), &bytes)?;
    let migrated = Store::load(root)?;
    assert_eq!(serde_json::to_value(&migrated)?, serde_json::to_value(&s)?);
    assert_eq!(search(root, "Dossier311")?, vec![311]);
    assert_eq!(fs::read(root.join("avant-sqlite/studio.json"))?, bytes);
    open(&root.join("studio.db"))?.execute("UPDATE records SET body=x'00' WHERE pos=3", [])?;
    assert!(Store::load(root).is_err());
    Ok(())
}
#[test]
fn listener_reads_only_the_preferences() -> Result<()> {
    let d = tempfile::tempdir()?;
    let root = d.path();
    let mut s = Store::default();
    s.prefs.speech = "ma".into();
    s.meetings.push(demo());
    s.save(root)?;
    assert_eq!(prefs(root)?.speech, "ma");
    // A damaged record is not trusted.
    open(&root.join("studio.db"))?
        .execute("UPDATE records SET body=x'00' WHERE kind='meta'", [])?;
    assert!(prefs(root).is_err());
    assert!(prefs(&root.join("absente")).is_err());
    Ok(())
}
