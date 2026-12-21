//! Local state, read-only migration, grounded retrieval and user-requested exports.
//! Neither starting nor saving an edition copies or deletes meeting recordings.
use crate::{
    ai::{Action, Brief},
    edit::Clip,
};
use anyhow::{bail, ensure, Context, Result};
use chrono::{Days, Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;
use zip::{write::SimpleFileOptions, ZipWriter};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Store {
    #[serde(default)]
    pub(crate) messages: Vec<crate::Exchange>,
    #[serde(default)]
    pub desktop_layout: bool,
    #[serde(default = "welcome")]
    pub pages: Vec<Document>,
    #[serde(default)]
    pub notebook: Notes,
    #[serde(default)]
    pub personal: Meeting,
    pub meetings: Vec<Meeting>,
    #[serde(default)]
    pub prefs: Prefs,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Meeting {
    #[serde(default = "uid")]
    pub uuid: String,
    pub project: String,
    pub series: String,
    pub participants: Vec<String>,
    pub duration_ms: u64,
    pub capture_source: String,
    pub recorded_at: Option<chrono::NaiveDateTime>,
    pub language: String,
    pub state: String,
    pub items: Vec<Evidence>,
    pub proposals: Vec<Action>,
    pub rejected: Vec<String>,
    pub id: String,
    pub title: String,
    pub date: String,
    pub transcript: String,
    pub media: Option<PathBuf>,
    pub brief: Option<Brief>,
    pub history: Vec<Revision>,
    pub manual: Vec<Action>,
    pub plans: BTreeMap<String, Plan>,
    pub statuses: BTreeMap<String, String>,
    pub clips: Vec<Clip>,
    pub demo: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub lang: String,
    pub speech: String,
    /// Darija of the transcript in "latin" letters (3, 7, 9, French words in French) or "arabic".
    pub darija_script: String,
    pub glossary: String,
    pub owner: String,
    pub context: String,
    pub mini: bool,
    pub dark: bool,
    pub mode: String,
    pub snapshots: usize,
    pub interval: u64,
    pub exclusions: String,
    pub distance: u32,
    pub minimum: usize,
    /// Shows 3-2-1 in the island before the capture starts.
    pub countdown: bool,
    /// Stops and saves the capture after this many silent minutes; 0 turns it off.
    pub silence_stop: u64,
    /// Stops and saves the capture after this many minutes; 0 means no limit.
    pub max_minutes: u64,
    /// Endpoint id of the chosen microphone; empty follows the Windows default.
    pub microphone: String,
    /// Name shown for the chosen microphone.
    pub microphone_name: String,
    /// "Plus tard" on the home card that offers the voice launch.
    pub voice_hint_hidden: bool,
    /// The island says its voice answers aloud.
    pub spoken: bool,
    pub ui_sounds: bool,
    pub capture_sounds: bool,
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            lang: "ary".into(),
            speech: "auto".into(),
            darija_script: "latin".into(),
            glossary: String::new(),
            owner: String::new(),
            context: String::new(),
            mini: false,
            dark: false,
            mode: "auto".into(),
            snapshots: 0,
            interval: 30,
            distance: 6,
            minimum: 8,
            countdown: true,
            silence_stop: 15,
            max_minutes: 0,
            microphone: String::new(),
            microphone_name: String::new(),
            voice_hint_hidden: false,
            spoken: true,
            ui_sounds: true,
            capture_sounds: false,
            exclusions: "KeePass,Bitwarden,1Password,Banque,Password Manager".into(),
        }
    }
}

pub mod archive;
pub mod calendar;
mod database;
mod migration;
mod storage;
pub use database::{prefs, search};
/// The library of the Studio: `%LOCALAPPDATA%\AppelStudio\Rust`, or the
/// restored copy that bibliotheque.txt names.
pub fn live_root() -> Result<PathBuf> {
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA").context("Dossier local absent")?)
        .join("AppelStudio");
    let n = fs::read_to_string(base.join("bibliotheque.txt")).unwrap_or_default();
    if n.starts_with("restauration-") && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        ensure!(
            base.join(&n).join("studio.db").is_file(),
            "Restauration introuvable"
        );
        Ok(base.join(n))
    } else {
        Ok(base.join("Rust"))
    }
}
pub fn uid() -> String {
    uuid::Uuid::new_v4().to_string()
}
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Evidence {
    pub thumbnail: Vec<u32>,
    #[serde(default = "uid")]
    pub id: String,
    pub start: u64,
    pub end: Option<u64>,
    pub kind: String,
    pub text: String,
    pub corrected: Option<String>,
    pub language: String,
    pub speaker: String,
    pub file: Option<PathBuf>,
    pub links: Vec<String>,
    pub fingerprint: String,
    pub caption: String,
}
pub fn example(language: &str) -> Brief {
    let mut b = demo().brief.unwrap();
    b.language = language.into();
    let (summary,point,decision,question,action)=match language{
 "fr"=>("Samira enverra le devis à Sara mardi. L’équipe attendra son accord avant de commencer.","Sara doit valider le devis.","Attendre la validation de Sara avant de commencer.","Qui préparera les photos ?","Envoyer le devis à Sara"),
 "en"=>("Samira will send Sara the quote on Tuesday. The team will wait for approval before starting.","Sara needs to approve the quote.","Wait for Sara’s approval before starting.","Who will prepare the photos?","Send the quote to Sara"),
 "mix"=>("Samira enverra le devis mardi. خاصنا نتسناو الموافقة ديال سارة.","Sara doit valider le devis.","ما نبداوش الخدمة حتى توافق سارة.","Who will prepare the photos?","Envoyer le devis à Sara"),
 _=>return b};
    b.summary = summary.into();
    b.highlights = vec![point.into()];
    b.decisions = vec![decision.into()];
    b.questions = vec![question.into()];
    b.actions[0].title = action.into();
    b
}
fn demo() -> Meeting {
    let transcript="Samira : غادي نصيفط الدّڤي لسارة نهار التلات.\nYassine : ما تبداش الخدمة دابا، خاصنا نتسناو الموافقة ديالها.\nSamira : شكون غادي يوجّد التصاور؟";
    Meeting{uuid:uid(),id:"demo-atlas".into(),title:"Studio Atlas".into(),
        date:Local::now().date_naive().to_string(),transcript:transcript.into(),clips:crate::edit::clips(transcript),demo:true,
        brief:Some(Brief{language:"ary".into(),
            summary:"سميرة غادي تصيفط الدّڤي لسارة نهار التلات. الفريق غادي يتسنى الموافقة ديال سارة قبل ما يبدا الخدمة.".into(),
            highlights:vec!["سارة هي اللي خاصها توافق على الدّڤي.".into()],
            decisions:vec!["ما نبداوش الخدمة حتى توافق سارة.".into()],
            questions:vec!["شكون غادي يوجّد التصاور؟".into()],
            actions:vec![Action{id:uid(),title:"تصيفط الدّڤي لسارة".into(),owner:"Samira".into(),evidence:"غادي نصيفط الدّڤي لسارة نهار التلات.".into(),due:None,mine:false}],
        }),..Meeting::default()}
}

// C# serialized camelCase keys. The original archives remain owned by the legacy library.
fn canonical(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}
pub fn key(a: &Action) -> String {
    let owner = canonical(&a.owner);
    format!("{}:{}:{}", owner.len(), owner, canonical(&a.title))
}
pub fn status(m: &Meeting, a: &Action) -> String {
    let state = m.statuses.get(&key(a)).map(String::as_str).unwrap_or("");
    if state == "Terminé" {
        return state.into();
    }
    let late = a
        .due
        .as_deref()
        .and_then(|s| s.parse::<NaiveDate>().ok())
        .is_some_and(|d| d < Local::now().date_naive());
    if late {
        "En retard".into()
    } else if !state.is_empty() && state != "En retard" {
        state.into()
    } else if crate::ai::waiting(&a.evidence) {
        "En attente".into()
    } else {
        "À suivre".into()
    }
}

mod history;
pub use history::Revision;
mod documents;
mod exports;
mod recordings;
pub use documents::*;
mod planning;
mod retrieval;
mod tasks;
pub(crate) use exports::{export, Lang};
pub use planning::*;
pub use retrieval::{followup_sources, sources};
impl Meeting {
    pub fn replace_segments(&mut self, rows: Vec<Evidence>) {
        let old: BTreeSet<_> = self
            .items
            .iter()
            .filter(|r| r.kind == "segment")
            .map(|r| r.id.clone())
            .collect();
        self.items.retain(|v| v.kind != "segment");
        for shot in self
            .items
            .iter_mut()
            .filter(|e| matches!(e.kind.as_str(), "capture" | "repère"))
        {
            shot.links.retain(|id| !old.contains(id));
            if let Some(v) = rows
                .iter()
                .min_by_key(|v| v.start.abs_diff(shot.start))
                .filter(|v| v.start.abs_diff(shot.start) < 15000)
            {
                shot.links.push(v.id.clone());
            }
        }
        self.items.extend(rows);
        self.transcript = self.segment_text();
    }
    pub fn segment_text(&self) -> String {
        self.items
            .iter()
            .filter(|r| r.kind == "segment")
            .map(|r| {
                let t = r.start / 1000;
                let prefix = if r.speaker.is_empty() {
                    String::new()
                } else {
                    format!("{} : ", r.speaker)
                };
                format!(
                    "[{:02}:{:02}:{:02}] {prefix}{}",
                    t / 3600,
                    t / 60 % 60,
                    t % 60,
                    r.corrected.as_ref().unwrap_or(&r.text)
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}
