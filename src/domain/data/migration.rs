use super::storage::read_json;
use super::*;
#[derive(Deserialize)]
struct OldLibrary {
    meetings: Vec<OldMeeting>,
    #[serde(default)]
    preferences: serde_json::Value,
}
#[derive(Deserialize)]
struct OldMeeting {
    id: String,
    title: String,
    date: String,
    #[serde(default)]
    transcript: String,
    media: Option<String>,
    brief: Option<Brief>,
    completed: Option<Vec<String>>,
    #[serde(default)]
    demo: bool,
}
#[derive(Deserialize)]
struct OldEdit {
    hash: String,
    rows: Vec<OldRow>,
}
#[derive(Deserialize)]
struct OldRow {
    start: f64,
    #[serde(default)]
    speaker: String,
    text: String,
    #[serde(default)]
    drop: bool,
}
pub(super) fn import_legacy(parent: &Path) -> Result<Store> {
    let old: OldLibrary = read_json(&parent.join("reunions.json"))?;
    let p = old.preferences;
    let mode = fs::read_to_string(parent.join("mode-pro.txt")).unwrap_or_default();
    let prefs = Prefs {
        dark: false,
        lang: match p["outputLanguage"].as_str() {
            Some("fr") => "fr",
            Some("en") => "en",
            _ => "ary",
        }
        .into(),
        speech: if p["darijaAudio"].as_bool() == Some(true) {
            "ary"
        } else {
            "auto"
        }
        .into(),
        glossary: p["corrections"].as_str().unwrap_or_default().into(),
        owner: p["owner"].as_str().unwrap_or_default().into(),
        context: p["context"].as_str().unwrap_or_default().into(),
        mini: p["miniAtStart"].as_bool().unwrap_or(true),
        mode: match mode.trim().trim_start_matches('\u{feff}') {
            "Express" => "fast",
            "Équilibré" => "balanced",
            "Précision maximale" => "quality",
            _ => "auto",
        }
        .into(),
        ..Default::default()
    };
    let statuses_path = parent.join("suivi-pro.json");
    let statuses: BTreeMap<String, String> = if statuses_path.try_exists()? {
        read_json(&statuses_path)?
    } else {
        BTreeMap::new()
    };
    let mut meetings = Vec::with_capacity(old.meetings.len());
    for m in old.meetings {
        if m.demo {
            continue;
        }
        // .NET Guid.ToString("N") removes hyphens from the directory name.
        let id = m.id.replace('-', "");
        ensure!(
            !id.is_empty() && id.bytes().all(|x| x.is_ascii_alphanumeric() || x == b'_'),
            "Identifiant de réunion invalide"
        );
        let mut entry = Meeting {
            uuid: uid(),
            id: m.id,
            title: m.title,
            date: m.date,
            transcript: m.transcript,
            brief: m.brief,
            ..Meeting::default()
        };
        if let Some(filename) = m.media.filter(|n| !n.is_empty()) {
            ensure!(
                !filename.contains(['/', '\\', ':', '\0']) && filename != "." && filename != "..",
                "Nom du média historique invalide"
            );
            let media = parent.join("medias").join(&id).join(filename);
            entry.media = Some(std::path::absolute(media)?);
        }
        if let Some(b) = &entry.brief {
            for a in &b.actions {
                let title = canonical(&a.title);
                let old_key = format!("{}|{}|{}", entry.id, a.owner, title);
                if a.mine && m.completed.iter().flatten().any(|x| canonical(x) == title) {
                    entry.statuses.insert(key(a), "Terminé".into());
                } else if let Some(state) = statuses.get(&old_key) {
                    entry.statuses.insert(key(a), state.clone());
                }
            }
        }
        entry.clips = legacy_edits(parent, &id, &entry.transcript)
            .unwrap_or_else(|| crate::edit::clips(&entry.transcript));
        meetings.push(entry);
    }
    meetings.sort_by(|a, b| b.date.cmp(&a.date));
    Ok(Store {
        meetings,
        prefs,
        ..Default::default()
    })
}
fn legacy_edits(parent: &Path, id: &str, transcript: &str) -> Option<Vec<Clip>> {
    use sha2::{Digest, Sha256};
    let saved: OldEdit = read_json(&parent.join("Montages").join(format!("{id}.json"))).ok()?;
    let hash = Sha256::digest(transcript.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    if !hash.eq_ignore_ascii_case(&saved.hash) || saved.rows.is_empty() {
        return None;
    }
    Some(
        saved
            .rows
            .into_iter()
            .map(|r| Clip {
                start: r.start,
                text: if r.speaker.trim().is_empty() {
                    r.text
                } else {
                    format!("{} : {}", r.speaker, r.text)
                },
                drop: r.drop,
            })
            .collect(),
    )
}
