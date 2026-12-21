//! "NoteAI" said out loud opens the Studio. The listener is a small
//! separate process started with Windows (`AppelStudio.exe --ecoute`); it uses
//! the offline Windows speech recognizer through System.Speech, with a grammar
//! limited to a few phrases, so nothing heard leaves the PC or is kept.
use anyhow::{ensure, Context, Result};
use chrono::NaiveDateTime;
use std::{
    io::{BufRead, BufReader},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    ptr::null_mut,
    sync::mpsc,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, ERROR_SUCCESS},
    System::{
        Registry::*,
        Threading::{CreateMutexW, OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE},
    },
};

/// Argument that starts the listener instead of the Studio.
pub const ARG: &str = "--ecoute";
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE: &str = "AppelStudio.Voix";
const NO_WINDOW: u32 = 0x0800_0000;
/// Phrases heard by the French recognizer.
/// « NoteAI » is said « Note A I » or « Note IA »; the old name still works.
pub const PHRASES: [&str; 10] = [
    "Note AI",
    "Ouvre Note AI",
    "Lance Note AI",
    "Note A I",
    "Note IA",
    "Ouvre Note IA",
    "Appel Studio",
    "Ouvre Appel Studio",
    "Apple Studio",
    "Notre AI",
];
/// Phrases heard by the English recognizer: the French one cannot hear
/// "Note AI" said the English way.
pub const ENGLISH: [&str; 5] = [
    "Note AI",
    "Open Note AI",
    "Hey Note AI",
    "Note A I",
    "Apple Studio",
];
/// Wake words that can be followed by an order in the same breath.
const WAKE_FR: [&str; 6] = [
    "Note AI",
    "Notre AI",
    "Note A I",
    "Note IA",
    "Appel Studio",
    "Apple Studio",
];
const WAKE_EN: [&str; 4] = ["Note AI", "Hey Note AI", "Note A I", "Apple Studio"];

/// How many of the first words are the wake words, as Whisper writes them:
/// « NoteAI », « Note AI », « Note A.I. », « Note IA », « نوت إي آي », and the
/// old « NoteAI ». « Note » alone stays: « note : appeler Sara » is a dictation.
fn wake_words(keys: &[&str]) -> usize {
    let mut n = 0;
    loop {
        let rest = &keys[n..];
        let step = match rest {
            ["noteai" | "noteia" | "appel" | "apple" | "studio" | "ابل" | "ستوديو", ..] => {
                1
            }
            ["note" | "notes" | "notre" | "nout" | "نوت", "ai" | "ia" | "aye" | "eye", ..] => 2,
            ["note" | "notes" | "nout" | "نوت", "a" | "i", "i" | "a", ..] => 3,
            ["نوت", "اي" | "ايه", "اي", ..] => 3,
            _ => 0,
        };
        if step == 0 {
            return n;
        }
        n += step;
    }
}

/// What the voice can ask, after « NoteAI ».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// A meeting with the microphone and the sound of the PC.
    Start,
    /// The same, with the screen.
    Screen,
    Pause,
    Resume,
    Marker,
    /// Stops and saves.
    Stop,
    /// « Enregistre » : saves the running capture, or starts one.
    Save,
    /// Deletes the running capture, after the usual confirmation.
    Cancel,
    Note,
}

impl Order {
    pub const ALL: [Order; 9] = [
        Order::Start,
        Order::Screen,
        Order::Pause,
        Order::Resume,
        Order::Marker,
        Order::Stop,
        Order::Save,
        Order::Cancel,
        Order::Note,
    ];
    pub fn code(self) -> &'static str {
        match self {
            Order::Start => "start",
            Order::Screen => "screen",
            Order::Pause => "pause",
            Order::Resume => "resume",
            Order::Marker => "marker",
            Order::Stop => "stop",
            Order::Save => "save",
            Order::Cancel => "cancel",
            Order::Note => "note",
        }
    }
    pub fn parse(code: &str) -> Option<Order> {
        Order::ALL.into_iter().find(|o| o.code() == code)
    }
    /// How Paramètres names it.
    pub fn label(self) -> &'static str {
        match self {
            Order::Start => "lance une réunion",
            Order::Screen => "lance une réunion avec l’écran",
            Order::Pause => "pause",
            Order::Resume => "reprends",
            Order::Marker => "ajoute un repère",
            Order::Stop => "arrête la réunion",
            Order::Save => "enregistre la réunion",
            Order::Cancel => "annule la réunion",
            Order::Note => "nouvelle note",
        }
    }
}

/// The orders, as Paramètres shows them.
pub const HELP: &str = "Dis « NoteAI », puis la commande : d’une traite, ou après le signal de l’île.

Français · lance une réunion · lance une réunion avec l’écran · mets en pause (pause, suspends) · reprends (continue, relance) · ajoute un repère · arrête (stoppe, termine) · enregistre-la (sauvegarde, garde-la) · supprime-la (annule, efface) · nouvelle note

English · start a meeting · start a meeting with the screen · pause (put it on hold) · resume (continue) · add a marker · stop (end it) · save it (keep it) · delete it (cancel, discard) · new note

العربية · ابدأ الاجتماع · ابدأ الاجتماع مع الشاشة · توقف مؤقتًا · تابع · ضع علامة · أنهِ الاجتماع · احفظ الاجتماع · ألغِ الاجتماع · ملاحظة جديدة

Darija · بدا الريونيون · بدا مع الشاشة · وقف شوية · كمل · دير علامة · سالي الريونيون · سجل الريونيون · لغي الريونيون · نوطة جديدة

Darija en lettres latines · bda r-réunion (ou meeting) · wagaf · kamel · dir 3alama · sali · sajjel · msah · nouta jdida

Le français et l’anglais sont compris aussitôt par Windows. L’arabe et la darija passent par Whisper, sur ce PC, en quelques secondes : installe les moteurs et choisis la langue de transcription dans Paramètres. Une réunion démarre toujours après 3-2-1, et « supprime-la » demande avant de supprimer quoi que ce soit, même juste après l’arrêt.";

/// Every verb with every way of naming what it acts on, as one phrase each.
#[cfg(test)]
fn phrases(list: &[Spec]) -> Vec<(String, Order)> {
    let mut out: Vec<(String, Order)> = Vec::new();
    for (verbs, objects, order) in list {
        for verb in *verbs {
            for object in *objects {
                let phrase = verb.replace('_', object).replace("  ", " ");
                let phrase = phrase.trim().to_owned();
                if !out.iter().any(|(p, _)| *p == phrase) {
                    out.push((phrase, *order));
                }
            }
        }
    }
    out
}

/// What a French order acts on: « supprime-la », « mets l'enregistrement en
/// pause ». « _ » in a verb stands for it.
const IT_FR: &[&str] = &[
    "",
    "la",
    "le",
    "la réunion",
    "l'enregistrement",
    "la capture",
    "cette réunion",
    "cet enregistrement",
];
const DARIJA_IT: &[&str] = &["", "réunion", "la réunion", "meeting", "le meeting"];
const MEETING_FR: &[&str] = &[
    "une réunion",
    "la réunion",
    "l'enregistrement",
    "un enregistrement",
    "une capture",
];
const WITH_SCREEN_FR: &[&str] = &[
    "une réunion avec l'écran",
    "la réunion avec l'écran",
    "une réunion avec capture",
    "l'enregistrement avec l'écran",
    "l'enregistrement de l'écran",
];
/// Orders recognized at once by the French recognizer.
/// A verb, the words it acts on, and the order: the listener makes every
/// phrase itself, so that its command line stays short.
type Spec = (&'static [&'static str], &'static [&'static str], Order);
const ORDERS_FR: &[Spec] = &[
    // The infinitive, as people often say it: « reprendre la réunion ».
    (
        &["lancer _", "démarrer _", "commencer _"],
        MEETING_FR,
        Order::Start,
    ),
    (
        &["mettre _ en pause", "pose _", "poser _"],
        IT_FR,
        Order::Pause,
    ),
    (&["reprendre _", "continuer _"], IT_FR, Order::Resume),
    (&["arrêter _", "terminer _"], IT_FR, Order::Stop),
    (&["enregistrer _", "sauvegarder _"], IT_FR, Order::Save),
    (
        &["annuler _", "supprimer _", "effacer _"],
        IT_FR,
        Order::Cancel,
    ),
    // Darija in Latin letters, as it is said: « bda r-réunion », « kamel l meeting ».
    (&["bda _"], DARIJA_IT, Order::Start),
    (&["wagaf _", "wagef _", "wqef _"], DARIJA_IT, Order::Pause),
    (&["kamel _", "kemmel _"], DARIJA_IT, Order::Resume),
    (&["sajjel _", "sejjel _"], DARIJA_IT, Order::Save),
    (&["msah _", "mse7 _"], DARIJA_IT, Order::Cancel),
    (
        &["lance _", "démarre _", "commence _"],
        MEETING_FR,
        Order::Start,
    ),
    (
        &["nouvelle réunion", "enregistre une réunion"],
        &[""],
        Order::Start,
    ),
    (
        &["lance _", "démarre _", "commence _"],
        WITH_SCREEN_FR,
        Order::Screen,
    ),
    (
        &["enregistre l'écran", "capture l'écran", "filme l'écran"],
        &[""],
        Order::Screen,
    ),
    (
        &[
            "pause _",
            "mets _ en pause",
            "mets en pause _",
            "mets pause",
            "fais une pause",
            "on fait une pause",
            "suspends _",
        ],
        IT_FR,
        Order::Pause,
    ),
    (
        &[
            "reprends _",
            "continue _",
            "relance _",
            "enlève la pause",
            "fin de la pause",
            "arrête la pause",
        ],
        IT_FR,
        Order::Resume,
    ),
    (
        &[
            "ajoute un repère",
            "mets un repère",
            "nouveau repère",
            "repère",
            "marque ce moment",
            "marque ça",
        ],
        &[""],
        Order::Marker,
    ),
    (
        &["arrête _", "stoppe _", "termine _", "finis _", "coupe _"],
        IT_FR,
        Order::Stop,
    ),
    (
        &[
            "stop",
            "fin de la réunion",
            "c'est fini",
            "arrête et enregistre",
            "arrête et sauvegarde",
        ],
        &[""],
        Order::Stop,
    ),
    (
        &["enregistre _", "sauvegarde _", "sauve _", "garde _"],
        IT_FR,
        Order::Save,
    ),
    (
        &[
            "annule _",
            "supprime _",
            "efface _",
            "jette _",
            "mets _ à la poubelle",
        ],
        IT_FR,
        Order::Cancel,
    ),
    (
        &[
            "nouvelle note",
            "prends une note",
            "crée une note",
            "ouvre une note",
        ],
        &[""],
        Order::Note,
    ),
];
const IT_EN: &[&str] = &[
    "",
    "it",
    "the meeting",
    "the recording",
    "this meeting",
    "this recording",
];
const NAMED_EN: &[&str] = &[
    "it",
    "the meeting",
    "the recording",
    "this meeting",
    "this recording",
];
/// Orders recognized at once by the English recognizer.
const ORDERS_EN: &[Spec] = &[
    (
        &["start _", "begin _"],
        &["a meeting", "the meeting", "recording", "a recording"],
        Order::Start,
    ),
    (&["new meeting", "record the meeting"], &[""], Order::Start),
    (
        &[
            "start a meeting with screen",
            "start a meeting with the screen",
            "record the screen",
            "record my screen",
        ],
        &[""],
        Order::Screen,
    ),
    (&["pause _"], IT_EN, Order::Pause),
    (&["hold _", "put _ on hold"], NAMED_EN, Order::Pause),
    (
        &["resume _", "continue _", "unpause _"],
        IT_EN,
        Order::Resume,
    ),
    (&["carry on", "end the pause"], &[""], Order::Resume),
    (
        &[
            "add a marker",
            "mark this moment",
            "add a bookmark",
            "bookmark this",
        ],
        &[""],
        Order::Marker,
    ),
    (&["stop _"], IT_EN, Order::Stop),
    (&["end _", "finish _"], NAMED_EN, Order::Stop),
    (&["stop recording", "stop and save"], &[""], Order::Stop),
    (&["save _"], IT_EN, Order::Save),
    (&["keep _"], NAMED_EN, Order::Save),
    (&["cancel _", "delete _", "discard _"], IT_EN, Order::Cancel),
    (&["trash _", "throw _ away"], NAMED_EN, Order::Cancel),
    (&["cancel recording"], &[""], Order::Cancel),
    (&["new note", "take a note"], &[""], Order::Note),
];

/// Text in a comparable form: lower case, no accents nor Arabic vowel marks,
/// the Arabic letters that are written in several ways brought to one.
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.to_lowercase().chars() {
        let c = match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ى' | 'ئ' => 'ي',
            'ة' => 'ه',
            'ؤ' => 'و',
            // Short vowels, tanween, shadda, sukun, superscript alif, tatweel.
            '\u{64b}'..='\u{65f}' | '\u{670}' | '\u{640}' => continue,
            c if c.is_alphanumeric() => c,
            _ => ' ',
        };
        out.push(c);
    }
    out
}

/// The order in a sentence transcribed by Whisper, in French, English,
/// Arabic or Moroccan Darija (Arabic or Latin letters). None if unclear.
/// A word ending with « * » in the lists stands for every word it begins:
/// Whisper writes « arrêt », « arrête » or « arrêter » for the same order.
pub fn understand(text: &str) -> Option<Order> {
    let plain = plain(text);
    // « NoteAI, … »: the wake words are not part of the order (« note » is one).
    let said: Vec<&str> = plain
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|w| !w.is_empty())
        .collect();
    let mut words: Vec<&str> = Vec::new();
    for &w in &said[wake_words(&said)..] {
        words.push(w);
        // « والريونيون », « الشاشه » : the same word without « و » and « ال ».
        let mut rest = w;
        if let Some(r) = rest.strip_prefix('و').filter(|r| r.chars().count() > 2) {
            words.push(r);
            rest = r;
        }
        if let Some(r) = rest.strip_prefix("ال").filter(|r| r.chars().count() > 1) {
            words.push(r);
        }
    }
    let any = |list: &[&str]| {
        words.iter().any(|w| {
            list.iter().any(|k| match k.strip_suffix('*') {
                Some(stem) => w.starts_with(stem),
                None => w == k,
            })
        })
    };
    const CANCEL: &[&str] = &[
        "الغ",
        "الغي",
        "الغاء",
        "لغي*",
        "احذف*",
        "حذف*",
        "امسح*",
        "مسح*",
        "حيد*",
        "annul*",
        "supprim*",
        "effac*",
        "jett*",
        "poubelle",
        "detrui*",
        "cancel*",
        "discard*",
        "delete*",
        "trash*",
        "throw",
        "lghi*",
        "l8i*",
        "mse7*",
        "msah*",
        "7ayed*",
        "hayed*",
    ];
    const PAUSE: &[&str] = &[
        "موقت*",
        "شوي*",
        "تسن*",
        "بوز",
        "pause*",
        "وقف*",
        "wqef*",
        "wqf",
        "wag*",
        "weg*",
        "wa9*",
        "w9ef*",
        "pose",
        "poser",
        "suspend*",
        "hold",
        "chwi*",
        "chouia",
        "chouiya",
        "tsen*",
    ];
    const RESUME: &[&str] = &[
        "تابع*",
        "استانف*",
        "كمل*",
        "زيد",
        "واصل*",
        "repren*",
        "repris",
        "continu*",
        "relanc*",
        "unpaus*",
        "carry",
        "resum*",
        "kemm*",
        "kamel*",
        "kaml*",
        "kamm*",
        "kmel*",
        "zid",
    ];
    const MARKER: &[&str] = &[
        "علام*",
        "مارك*",
        "repere*",
        "marqu*",
        "marker*",
        "mark",
        "bookmark*",
        "3alam*",
        "alama",
        "marki*",
    ];
    const SCREEN: &[&str] = &[
        "شاش*",
        "ايكران",
        "اكران",
        "لايكران",
        "ecran*",
        "screen*",
        "chach*",
        "ikran*",
    ];
    const START: &[&str] = &[
        "ابدا*",
        "بدا*",
        "بدي",
        "ابدي",
        "شعل*",
        "طلق",
        "لانسي*",
        "lanc*",
        "demarr*",
        "commenc*",
        "start*",
        "begin*",
        "bda*",
        "ebda*",
        "tle9*",
    ];
    const STOP: &[&str] = &[
        "اوقف*",
        "توقف*",
        "حبس*",
        "سالي*",
        "صالي*",
        "كفي",
        "انهي*",
        "انهاء",
        "اختم*",
        "arret*",
        "stop*",
        "termin*",
        "fini*",
        "fin",
        "coupe*",
        "end",
        "finish*",
        "7bes*",
        "hbes*",
        "sali*",
    ];
    const SAVE: &[&str] = &[
        "سجل*",
        "احفظ*",
        "حفظ*",
        "سيفي*",
        "enregistr*",
        "sauvegard*",
        "sauve",
        "garde*",
        "conserv*",
        "save*",
        "keep",
        "sejjel*",
        "sajjel*",
        "sjel*",
        "sayvi*",
    ];
    const NOTE: &[&str] = &["ملاحظ*", "نوط*", "note*", "nouta*", "noute*"];
    const NEW: &[&str] = &["nouvel*", "nouveau*", "new", "جديد*", "jdid*"];
    const MEETING: &[&str] = &["اجتماع*", "ريونيون*", "تسجيل*", "reunion*", "meeting*"];
    let found = [
        CANCEL, PAUSE, RESUME, MARKER, SCREEN, START, STOP, SAVE, NOTE,
    ]
    .map(any);
    // A sentence that names most orders is not one: Whisper repeating its hint.
    if found.iter().filter(|&&f| f).count() >= 4 {
        return None;
    }
    let [cancel, pause, resume, marker, screen, start, stop, save, note] = found;
    // « ne supprime pas », « don't delete it » : never a deletion. Darija
    // says it with « ma…ch » around the verb: « ma tmse7ch », « ماتمسحش ».
    const NOT: &[&str] = &[
        "pas", "not", "dont", "don", "never", "jamais", "لا", "ماشي", "machi",
    ];
    let denied = any(NOT)
        || words.iter().any(|w| {
            (w.starts_with("ما") && w.ends_with("ش") && w.chars().count() > 4)
                || (w.starts_with("ma") && w.ends_with("ch") && w.len() > 5)
        });
    let cancel = cancel && !denied;
    // « arrête la pause », « fin de la pause », « end the pause » : it goes on.
    // « record the meeting » starts one; « stop recording » still stops it.
    let record = any(&["record*"]);
    // « enregistre une réunion » : a new one, not the running one.
    let fresh = save && any(MEETING) && any(&["une", "un", "nouvelle", "nouveau"]);
    // « lance une réunion avec capture » : the capture of the screen.
    let screen = screen || words.windows(2).any(|w| w == ["avec", "capture"]);
    let pause_ends = pause
        && !cancel
        && (0..words.len()).any(|i| {
            let at = |k: usize| words.get(i + k).copied().unwrap_or("");
            matches!(
                at(0),
                "fin" | "end" | "enleve" | "arrete" | "stop" | "termine"
            ) && (at(1) == "pause"
                || (matches!(at(1), "la" | "de" | "the") && at(2) == "pause")
                || (at(1) == "de" && at(2) == "la" && at(3) == "pause"))
        });
    if pause_ends {
        return Some(Order::Resume);
    }
    // « أنهِ الاجتماع » : « انه » alone is too common to stop anything.
    let finish = words.contains(&"انه") && any(MEETING);
    if cancel {
        Some(Order::Cancel)
    } else if pause {
        Some(Order::Pause)
    } else if resume {
        Some(Order::Resume)
    } else if marker {
        Some(Order::Marker)
    } else if screen && !stop {
        Some(Order::Screen)
    } else if start || fresh || (any(NEW) && any(MEETING) && !note) {
        Some(Order::Start)
    } else if stop || finish {
        Some(Order::Stop)
    } else if record && !save {
        Some(Order::Start)
    } else if save {
        Some(Order::Save)
    } else if note {
        Some(Order::Note)
    } else {
        None
    }
}

/// Words said after the order, kept for the Studio: a note, a task, the
/// title of the meeting being stopped or a question for the assistant.
#[derive(Clone, Debug, PartialEq)]
pub enum Dictation {
    Note(String),
    Task { title: String, due: Option<String> },
    Title(String),
    Ask(String),
}

/// Whether a word in plain form is in a list (« * » ends a stem).
fn listed(word: &str, list: &[&str]) -> bool {
    list.iter().any(|k| match k.strip_suffix('*') {
        Some(stem) => word.starts_with(stem),
        None => word == *k,
    })
}

/// The words of a sentence, as said and in plain form, punctuation gone.
fn tokens(text: &str) -> Vec<(String, String)> {
    text.split_whitespace()
        .filter_map(|w| {
            let said = w
                .trim_matches(|c: char| !c.is_alphanumeric() && c != '\'' && c != '’')
                .to_owned();
            let key = plain(&said).split_whitespace().next()?.to_owned();
            Some((said, key))
        })
        .collect()
}

fn joined(words: &[(String, String)]) -> String {
    words
        .iter()
        .map(|(w, _)| w.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

/// « note : appeler Sara », « tâche : envoyer le devis demain »,
/// « arrête et appelle-la Point hebdo », « quand est la démo ? ».
/// None for a bare order: understand() then reads it.
pub fn is_followup(text: &str) -> bool {
    let text = plain(text);
    ["et ", "and ", "what about ", "و ", "وبالنسبة ", "بالنسبة "]
        .iter()
        .any(|prefix| text.starts_with(prefix))
}

pub fn overdue_heading(text: &str) -> Option<&'static str> {
    let text = plain(text);
    if text.contains("en retard") && text.contains("tache") {
        Some("Tâches en retard")
    } else if text.contains("overdue") && text.contains("task") {
        Some("Overdue tasks")
    } else if text.contains("المهام") && text.contains("متاخر") {
        Some("المهام المتأخرة")
    } else if text.contains("تاش") && text.contains("تخر") {
        Some("التاشات اللي تأخرو")
    } else {
        None
    }
}

#[test]
fn conversation_distinguishes_followups_and_note_drafts_from_actions() {
    assert!(matches!(
        dictation("Et pour Karim"),
        Some(Dictation::Ask(_))
    ));
    assert!(matches!(
        dictation("Crée une note avec les décisions d’hier"),
        Some(Dictation::Ask(_))
    ));
    assert!(
        matches!(dictation("Crée une tâche : envoyer le devis vendredi"),
        Some(Dictation::Task { title, due: Some(_) }) if title == "envoyer le devis")
    );
    assert_eq!(
        overdue_heading("Quelles tâches sont en retard ?"),
        Some("Tâches en retard")
    );
}

pub fn dictation(text: &str) -> Option<Dictation> {
    let request = plain(text);
    if (request.starts_with("fais une note avec ")
        || request.starts_with("cree une note avec ")
        || request.starts_with("draft a note from "))
        && (request.contains("decision")
            || request.contains("reunion")
            || request.contains("meeting"))
    {
        return Some(Dictation::Ask(text.trim().to_owned()));
    }
    let mut words = tokens(text);
    // « NoteAI » repeated by Whisper at the start of the clip.
    let keys: Vec<&str> = words.iter().map(|(_, k)| k.as_str()).collect();
    let wake = wake_words(&keys);
    words.drain(..wake);
    if words.is_empty() {
        return None;
    }
    const NAMING: &[&str] = &[
        "appelle*", "appele*", "appeler", "nomm*", "intitul*", "titre", "call", "name", "title*",
        "سمي*", "smmi*", "semmi*", "sammi*",
    ];
    const STOPS: &[&str] = &[
        "arret*",
        "stop*",
        "termin*",
        "end",
        "enregistr*",
        "save",
        "اوقف*",
        "وقف*",
        "سالي*",
        "انهي*",
        "سجل*",
        "sali*",
        "wqef*",
        "7bes*",
        "hbes*",
        "sejjel*",
    ];
    const FILLER: &[&str] = &[
        "la", "le", "les", "l", "it", "her", "this", "comme", "as", "en", "ها", "هي", "ليها",
        "lih*", "et", "and", "و", "que", "qu", "that",
    ];
    const NOTE: &[&str] = &["note*", "nouta*", "noute*", "ملاحظ*", "نوط*"];
    const TASK: &[&str] = &["tache*", "task*", "todo", "مهم*", "mohim*", "mahamm*"];
    const LEAD: &[&str] = &[
        "prends",
        "prend",
        "prenez",
        "une",
        "un",
        "nouvelle",
        "nouveau",
        "ajoute",
        "cree",
        "take",
        "a",
        "new",
        "add",
        "create",
        "dir",
        "diri",
        "zid",
        "زيد",
        "دير",
        "ضع",
        "اضف",
        "جديده",
        "جديد",
        "jdida",
        "jdid",
    ];
    const ASK: &[&str] = &[
        "quand", "quel*", "quoi", "qu", "qui", "combien", "comment", "pourquoi", "est", "what*",
        "when", "which", "who", "how", "did", "does", "شنو", "اشنو", "واش", "متى", "كيف", "ماذا",
        "هل", "chno", "achno", "wach", "imta", "kifach",
    ];
    let rest = |from: usize| -> Vec<(String, String)> {
        let mut out = words[from..].to_vec();
        while out.first().is_some_and(|(_, k)| listed(k, FILLER)) {
            out.remove(0);
        }
        out
    };
    // The title of the meeting being stopped: an order of stop, then a name.
    let head = words.len().min(4);
    if words[..head].iter().any(|(_, k)| listed(k, STOPS)) {
        if let Some(at) = words.iter().position(|(_, k)| listed(k, NAMING)) {
            let name = rest(at + 1);
            if !name.is_empty() {
                return Some(Dictation::Title(joined(&name)));
            }
        }
    }
    // A note or a task: its word among the first ones, then what to keep.
    let lead = words
        .iter()
        .take(4)
        .position(|(_, k)| !listed(k, LEAD))
        .unwrap_or(0);
    let first = &words[lead].1;
    let note = listed(first, NOTE);
    let task = listed(first, TASK);
    if note || task {
        let body = rest(lead + 1);
        // « nouvelle note » alone opens an empty page.
        if body.is_empty() || (note && body.len() < 2) {
            return None;
        }
        if note {
            return Some(Dictation::Note(joined(&body)));
        }
        let (title, due) = undated(body);
        return (!title.is_empty()).then(|| Dictation::Task {
            title: joined(&title),
            due,
        });
    }
    // A question for the assistant, not an order.
    let asked = text.trim_end().ends_with(['?', '؟']) || overdue_heading(text).is_some();
    if words.len() >= 2
        && (is_followup(&joined(&words))
            || (words.len() >= 3
                && (asked || (listed(&words[0].1, ASK) && understand(text).is_none()))))
    {
        return Some(Dictation::Ask(joined(&words)));
    }
    None
}

/// A task said with its day: « …demain », « …today », « …غدا ».
fn undated(mut words: Vec<(String, String)>) -> (Vec<(String, String)>, Option<String>) {
    use chrono::Datelike;
    let today = chrono::Local::now().date_naive();
    let day = match words.last().map(|(_, k)| k.as_str()) {
        Some("demain" | "tomorrow" | "غدا" | "غدوه" | "ghedda" | "ghda" | "ghadda") => {
            Some(1)
        }
        Some("aujourd" | "today" | "اليوم" | "lyoum" | "lyom" | "hui") => Some(0),
        Some(word) => match word {
            "lundi" | "monday" | "الاثنين" => Some(0),
            "mardi" | "tuesday" | "الثلاثاء" => Some(1),
            "mercredi" | "wednesday" | "الاربعاء" => Some(2),
            "jeudi" | "thursday" | "الخميس" => Some(3),
            "vendredi" | "friday" | "الجمعة" => Some(4),
            "samedi" | "saturday" | "السبت" => Some(5),
            "dimanche" | "sunday" | "الاحد" => Some(6),
            _ => None,
        }
        .map(|weekday| (weekday + 7 - today.weekday().num_days_from_monday()) % 7),
        None => None,
    };
    let Some(days) = day else {
        return (words, None);
    };
    words.pop();
    // « aujourd’hui » may be two words once its apostrophe is gone.
    if words.last().is_some_and(|(_, k)| k == "aujourd") {
        words.pop();
    }
    while words.last().is_some_and(|(_, k)| {
        matches!(
            k.as_str(),
            "pour" | "for" | "avant" | "by" | "d" | "dici" | "ici" | "ل" | "قبل"
        )
    }) {
        words.pop();
    }
    (
        words,
        Some((today + chrono::Days::new(u64::from(days))).to_string()),
    )
}

const DICTATION_FILE: &str = "dictee.txt";

/// The listener leaves the words for the Studio: the wake message only carries a number.
fn keep_dictation(dir: &Path, said: &Dictation) -> Result<()> {
    let (kind, due, text) = match said {
        Dictation::Note(t) => ("note", "", t),
        Dictation::Task { title, due } => ("task", due.as_deref().unwrap_or(""), title),
        Dictation::Title(t) => ("title", "", t),
        Dictation::Ask(t) => ("ask", "", t),
    };
    let body = format!("{kind}\n{due}\n{}", text.replace(['\r', '\n'], " "));
    let tmp = dir.join("dictee.tmp");
    std::fs::write(&tmp, body)?;
    std::fs::rename(&tmp, dir.join(DICTATION_FILE))?;
    Ok(())
}

fn read_dictation(dir: &Path) -> Option<Dictation> {
    let path = dir.join(DICTATION_FILE);
    let fresh = std::fs::metadata(&path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .is_some_and(|age| age < Duration::from_secs(30));
    let body = std::fs::read_to_string(&path).ok();
    let _ = std::fs::remove_file(&path);
    let body = body.filter(|_| fresh)?;
    let mut lines = body.splitn(3, '\n');
    let (kind, due, text) = (
        lines.next()?,
        lines.next()?,
        lines.next()?.trim().to_owned(),
    );
    if text.is_empty() {
        return None;
    }
    Some(match kind {
        "note" => Dictation::Note(text),
        "task" => Dictation::Task {
            title: text,
            due: (!due.is_empty()).then(|| due.to_owned()),
        },
        "title" => Dictation::Title(text),
        "ask" => Dictation::Ask(text),
        _ => return None,
    })
}

/// The words of the last « said:dictation », read once and only if fresh.
pub fn take_dictation() -> Option<Dictation> {
    read_dictation(&clips_dir())
}

/// Whether the island answers aloud (Paramètres).
fn spoken() -> bool {
    crate::data::live_root()
        .and_then(|root| crate::data::prefs(&root))
        .is_ok_and(|p| p.spoken)
}

/// Says a short answer with the voices of Windows, in the background. The
/// text travels in the environment: it is never part of the script.
pub fn say(text: &str) {
    if !spoken() {
        return;
    }
    speak(text);
}

/// Reads a text aloud now, whatever the voice setting: the assistant answers
/// the user who asked it to speak. Markdown marks are not read.
pub fn speak(text: &str) {
    if cfg!(test) {
        return;
    }
    let text: String = text
        .replace(['*', '#', '`', '_'], "")
        .replace("\n- ", ". ")
        .replace(['·', '«', '»'], ", ")
        .chars()
        .take(600)
        .collect();
    let arabic = text.chars().any(|c| ('\u{600}'..='\u{6ff}').contains(&c));
    let culture = if arabic {
        "ar"
    } else if order_language() == "en" && text.is_ascii() {
        "en"
    } else {
        "fr"
    };
    let script = "Add-Type -AssemblyName System.Speech
$s = New-Object System.Speech.Synthesis.SpeechSynthesizer
try { $v = $s.GetInstalledVoices() | Where-Object { $_.Enabled -and $_.VoiceInfo.Culture.Name -like ($env:APPEL_SAY_LANG + '*') } | Select-Object -First 1
if ($v) { $s.SelectVoice($v.VoiceInfo.Name) } } catch {}
$s.Speak($env:APPEL_SAY)";
    let _ = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-EncodedCommand",
            &encoded(script),
        ])
        .env("APPEL_SAY", text)
        .env("APPEL_SAY_LANG", culture)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(NO_WINDOW)
        .spawn();
}

/// The language Whisper hears the orders in: the one chosen for the
/// transcriptions in Paramètres, Darija written in Arabic letters. A fixed
/// language is quicker and surer on a few words than detection.
fn order_language() -> &'static str {
    let speech = crate::data::live_root()
        .and_then(|root| crate::data::prefs(&root))
        .map(|p| p.speech)
        .unwrap_or_default();
    match speech.as_str() {
        "fr" => "fr",
        "en" => "en",
        "ar" | "ary" | "ma" => "ar",
        _ => "auto",
    }
}

/// The words Whisper should expect, in the language of the orders.
fn order_hint(language: &str) -> &'static str {
    match language {
        "fr" => "NoteAI : lance une réunion, avec l'écran, mets en pause, reprends, ajoute un repère, arrête la réunion, enregistre-la, sauvegarde, supprime-la, annule, nouvelle note.",
        "en" => "NoteAI: start a meeting, with the screen, pause, resume, add a marker, stop the meeting, save it, delete it, cancel, new note.",
        "ar" => "نوت إي آي: ابدأ الاجتماع، مع الشاشة، توقف مؤقتا، تابع، ضع علامة، أنهِ الاجتماع، احفظ، ألغِ، ملاحظة جديدة. بدا الريونيون، وقف شوية، كمل، دير علامة، سالي، سجل، لغي، نوطة جديدة.",
        _ => "",
    }
}

/// The listener: a French and, when Windows has it, an English recognizer on
/// the same microphone. In each, free dictation competes with the phrases, so
/// ordinary speech is not forced onto "NoteAI". A real voice is less
/// clean than a test voice: the phrase also counts among the alternates, in
/// a rejected result, or in the words of the dictation. The script writes its
/// state to STATUS (sound heard, last detection with its confidence; never
/// the words said), which Paramètres shows.
///
/// After the wake words, an order (ORDERS) is recognized at once in French and
/// English, in the same breath or within 8 seconds. Any other sentence in that
/// moment, and the words that follow the wake words in a language Windows does
/// not know (Arabic, Darija), are written to a WAV in CLIPS for Whisper.
/// Lines: PRET, APPEL, CMD <order>, AUDIO <file>.
const SCRIPT: &str = r#"
$ErrorActionPreference = 'Stop'
$status = 'STATUS'
$file = INPUT
$clips = CLIPS
$state = [ordered]@{ etat = 'demarrage'; protocole = 'PROTOCOL'; debut = (Get-Date).ToString('s'); son = ''; entendu = ''; ordre = ''; erreur = ''; langues = '' }
function Save { try { [IO.File]::WriteAllLines($status, [string[]]@($state.GetEnumerator() | ForEach-Object { "$($_.Key)=$($_.Value)" })) } catch {} }
Save
$ears = @{}
# Each verb with each word it acts on: « supprime _ » and « la » → « supprime la ».
function Expand([object[]]$specs) {
  $seen = @{}; $out = New-Object System.Collections.ArrayList
  foreach ($s in $specs) { foreach ($v in $s[0]) { foreach ($w in $s[1]) {
    $p = (($v -replace '_', $w) -replace '\s+', ' ').Trim()
    if (-not $seen.ContainsKey($p)) { $seen[$p] = 1; [void]$out.Add(@($p, $s[2])) }
  } } }
  return ,$out.ToArray()
}
function Orders([Globalization.CultureInfo]$culture, [object[]]$orders) {
  $choices = New-Object System.Speech.Recognition.Choices
  foreach ($o in $orders) {
    $words = $GB::new([string]$o[0])
    $words.Culture = $culture
    $value = [System.Speech.Recognition.SemanticResultValue]::new($words, [string]$o[1])
    $choices.Add([System.Speech.Recognition.GrammarBuilder[]]@($value.ToGrammarBuilder()))
  }
  $key = [System.Speech.Recognition.SemanticResultKey]::new('ordre', [System.Speech.Recognition.GrammarBuilder[]]@($GB::new($choices)))
  $built = $key.ToGrammarBuilder()
  $built.Culture = $culture
  return $built
}
function Ear([string]$name, [string[]]$phrases, [string[]]$wake, [object[]]$orders) {
  $culture = [Globalization.CultureInfo]$name
  $engine = New-Object System.Speech.Recognition.SpeechRecognitionEngine($culture)
  $choices = New-Object System.Speech.Recognition.Choices
  $choices.Add($phrases)
  $builder = New-Object System.Speech.Recognition.GrammarBuilder($choices)
  $builder.Culture = $culture
  $command = New-Object System.Speech.Recognition.Grammar($builder)
  $command.Name = 'appel'
  $engine.LoadGrammar($command)
  # « NoteAI, lance une réunion » in one breath.
  $calls = New-Object System.Speech.Recognition.Choices
  $calls.Add($wake)
  $both = $GB::new($calls)
  $both.Culture = $culture
  $both.Append((Orders $culture $orders))
  $order = New-Object System.Speech.Recognition.Grammar($both)
  $order.Name = 'ordre'
  $engine.LoadGrammar($order)
  # « NoteAI » and words Windows cannot read: the sentence goes to Whisper.
  $open = $GB::new($calls)
  $open.Culture = $culture
  $open.AppendWildcard()
  $more = New-Object System.Speech.Recognition.Grammar($open)
  $more.Name = 'appel+'
  $engine.LoadGrammar($more)
  # The order alone: only counts just after the wake words.
  $alone = New-Object System.Speech.Recognition.Grammar((Orders $culture $orders))
  $alone.Name = 'suite'
  $engine.LoadGrammar($alone)
  $minimum = 0.9
  try { $engine.LoadGrammar((New-Object System.Speech.Recognition.DictationGrammar)); $minimum = 0.5 } catch {}
  # More results reach the script, which decides on its own.
  try { $engine.UpdateRecognizerSetting('CFGConfidenceRejectionThreshold', 20) } catch {}
  # Always listening, it hears meetings and videos: they must not reshape
  # the voice profile of the user, and a test voice neither.
  try { $engine.UpdateRecognizerSetting('AdaptationOn', 0) } catch {}
  if ($file) { $engine.SetInputToWaveFile($file) } else { $engine.SetInputToDefaultAudioDevice() }
  foreach ($kind in 'SpeechRecognized', 'SpeechRecognitionRejected', 'AudioLevelUpdated', 'RecognizeCompleted') {
    Register-ObjectEvent $engine $kind -SourceIdentifier "$name|$kind" -MessageData $minimum | Out-Null
  }
  $engine.RecognizeAsync([System.Speech.Recognition.RecognizeMode]::Multiple)
  $script:ears[$name] = $engine
}
try {
  Add-Type -AssemblyName System.Speech
  $GB = [System.Speech.Recognition.GrammarBuilder]
OBJECTS
  Ear 'fr-FR' @(PHRASES) @(WAKE_FR) (Expand @(ORDERS_FR))
  try {
    if ([System.Speech.Recognition.SpeechRecognitionEngine]::InstalledRecognizers() | Where-Object { $_.Culture.Name -eq 'en-US' }) { Ear 'en-US' @(ENGLISH) @(WAKE_EN) (Expand @(ORDERS_EN)) }
  } catch {}
} catch {
  $state.etat = 'erreur'; $state.erreur = $_.Exception.Message; Save
  exit 1
}
function Plain([string]$text) {
  $t = $text.ToLowerInvariant().Normalize([Text.NormalizationForm]::FormD) -replace '\p{Mn}', ''
  return (($t -replace '[^a-z]+', ' ').Trim())
}
# "appel studio", "apple studio", "appelle le studio", "a pel studio"...
# "note ai", "note a i", "note ia", "noteai", and the old name.
$spoken = '(^| )((h?a+p+[aeiou]*l+e*s?|a pel+e?) (le )?st[ouy]+d[iy]?o|no+t(re|e?s?) ?(a ?i|i ?a|aye?|eye))( |$)'
# The best reading of a grammar among the result and its alternates.
function Best($r, [string]$name) {
  $best = $null
  foreach ($p in @($r) + @($r.Alternates)) {
    if ($p -and $p.Grammar -and $p.Grammar.Name -eq $name -and (-not $best -or $p.Confidence -gt $best.Confidence)) { $best = $p }
  }
  return $best
}
function Code($p) { try { return [string]$p.Semantics['ordre'].Value } catch { return '' } }
function Stamp([double]$confidence, [string]$ok) { $state.entendu = (Get-Date).ToString('s') + ';' + [int]($confidence * 100) + ';' + $ok }
$said = @{}
function Recent([string]$group, [double]$seconds = 3) { $t = $said[$group]; return [bool]($t -and ((Get-Date) - $t).TotalSeconds -lt $seconds) }
# The two recognizers hear the same sentence: each line is said once.
function Say([string]$line, [string]$group) {
  if (Recent $group) { return }
  $said[$group] = Get-Date
  [Console]::Out.WriteLine($line)
}
function Clip($r) {
  # The other recognizer already understood the order, or wrote the sentence.
  if (-not $clips -or -not $r.Audio -or (Recent 'cmd') -or (Recent 'audio')) { return }
  # What Windows wrote of it, read at once by the Studio: an order in other
  # words goes without waiting for Whisper.
  [Console]::Out.WriteLine('TEXTE ' + ($r.Text -replace '[\r\n]', ' '))
  try {
    $path = Join-Path $clips ([guid]::NewGuid().ToString('N') + '.wav')
    $out = [IO.File]::Create($path)
    try { $r.Audio.WriteToWaveStream($out) } finally { $out.Close() }
    Say "AUDIO $path" 'audio'
  } catch {}
}
$state.langues = ($ears.Keys | Sort-Object) -join ','
$state.etat = 'ecoute'; Save
[Console]::Out.WriteLine('PRET')
$done = 0; $saved = Get-Date; $since = Get-Date
$window = $null
while ($true) {
  $e = Wait-Event -Timeout 5
  if ($e) {
    Remove-Event -EventIdentifier $e.EventIdentifier
    $ear, $kind = $e.SourceIdentifier -split '\|'
    $a = $e.SourceEventArgs
    if ($kind -eq 'AudioLevelUpdated') {
      if ($a.AudioLevel -ge 3) { $state.son = (Get-Date).ToString('s') }
    } elseif ($kind -eq 'RecognizeCompleted') {
      $done++
      # The microphone went away: the listener starts a new recognizer.
      if (-not $file) { $state.erreur = 'micro interrompu'; Save; exit 2 }
    } elseif ($a.Result) {
      $r = $a.Result
      $min = $e.MessageData
      $top = if ($r.Grammar) { $r.Grammar.Name } else { '' }
      # An order counts only as the reading Windows prefers: among the
      # alternates of « NoteAI » there is often « NoteAI pause ».
      $order = if ($top -eq 'ordre') { $r } else { $null }
      $alone = if ($top -eq 'suite') { $r } else { $null }
      $wake = Best $r 'appel'
      $score = if ($wake) { $wake.Confidence } else { 0.0 }
      $text = Plain $r.Text
      $words = $text -match $spoken
      # « NoteAI … » : the wildcard took words Windows cannot read. It
      # wins over dictation even when unsure of them, as for a French order.
      $rest = $top -eq 'appel+' -and $r.Text -match '\.\.\.' -and $r.Confidence -ge 0.25
      $said_more = $false
      if ($words) {
        # Only the words after « NoteAI »: « Ouvre Note AI » is a call.
        $said_more = ($text -replace ('^.*?' + $spoken), '').Trim().Length -ge 2
      }
      $at = if ($r.Audio) { $r.Audio.AudioPosition } else { [TimeSpan]::Zero }
      if ($order -and $order.Confidence -ge $min) {
        $code = Code $order
        Stamp $order.Confidence 'oui'
        $state.ordre = (Get-Date).ToString('s') + ';' + $code
        Say "CMD $code" 'cmd'
        $window = $null
        Save; $saved = Get-Date
      } elseif ($rest -or $said_more) {
        # Words after « NoteAI » that Windows could not read: Arabic, Darija...
        Stamp $r.Confidence 'oui'
        if (-not (Recent 'cmd')) { Say 'APPEL' 'appel'; Clip $r; $window = $null }
        Save; $saved = Get-Date
      } elseif (($score -ge $min) -or $words) {
        Stamp ([Math]::Max($score, $r.Confidence)) 'oui'
        # The same sentence as an order the other recognizer understood, or a
        # call it already heard: the moment that follows stays the first one.
        if (-not (Recent 'cmd') -and -not (Recent 'appel' 4)) {
          Say 'APPEL' 'appel'
          $end = if ($r.Audio) { $at + $r.Audio.Duration } else { $at }
          $window = @{ ear = $ear; until = (Get-Date).AddSeconds(8); after = $end }
        }
        Save; $saved = Get-Date
      } elseif ($window -and (Get-Date) -lt $window.until) {
        if ($alone -and $alone.Confidence -ge $min) {
          $code = Code $alone
          $state.ordre = (Get-Date).ToString('s') + ';' + $code
          Say "CMD $code" "cmd"
          $window = $null
          Save; $saved = Get-Date
        } elseif ($ear -eq $window.ear -and $r.Audio -and $at -ge $window.after -and $r.Audio.Duration.TotalSeconds -ge 0.3) {
          Clip $r
          $window = $null
        }
      } elseif ($score -gt 0.2) {
        Stamp $score 'non'
      }
    }
  }
  if (((Get-Date) - $saved).TotalSeconds -ge 5) { Save; $saved = Get-Date }
  # A file ends: every recognizer has finished.
  if ($file -and ($done -ge $ears.Count -or ((Get-Date) - $since).TotalSeconds -gt 40)) { Save; break }
}
"#;

/// Where the listener writes its state: next to the library.
pub fn status_path() -> Option<PathBuf> {
    Some(
        PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
            .join("AppelStudio")
            .join("voix.txt"),
    )
}

fn quoted(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

/// The listener script; [input] is a WAV file instead of the microphone (tests),
/// [clips] the folder of the sentences left to Whisper.
fn script_for(status: &Path, input: Option<&Path>, clips: Option<&Path>) -> String {
    let list = |l: &[&str]| l.iter().map(|p| quoted(p)).collect::<Vec<_>>().join(",");
    // Each list of words is written once, then named: $o0, $o1…
    let mut lists: Vec<&[&str]> = Vec::new();
    for (_, objects, _) in ORDERS_FR.iter().chain(ORDERS_EN) {
        if !lists.contains(objects) {
            lists.push(objects);
        }
    }
    let named = lists
        .iter()
        .enumerate()
        .map(|(i, l)| format!("$o{i} = @({})", list(l)))
        .collect::<Vec<_>>()
        .join("\n");
    let orders = |l: &[Spec]| {
        l.iter()
            .map(|(verbs, objects, o)| {
                let at = lists.iter().position(|x| x == objects).unwrap_or(0);
                format!("@(@({}),$o{at},{})", list(verbs), quoted(o.code()))
            })
            .collect::<Vec<_>>()
            .join(",")
    };
    let path = |p: Option<&Path>| p.map_or("$null".into(), |p| quoted(&p.display().to_string()));
    SCRIPT
        .replace("PHRASES", &list(&PHRASES))
        .replace("ENGLISH", &list(&ENGLISH))
        .replace("WAKE_FR", &list(&WAKE_FR))
        .replace("WAKE_EN", &list(&WAKE_EN))
        .replace("OBJECTS", &named)
        .replace("ORDERS_FR", &orders(ORDERS_FR))
        .replace("ORDERS_EN", &orders(ORDERS_EN))
        .replace("'STATUS'", &quoted(&status.display().to_string()))
        .replace("INPUT", &path(input))
        .replace("CLIPS", &path(clips))
        .replace("PROTOCOL", &PROTOCOL.to_string())
        // The comments and the indentation stay here: Windows limits the
        // length of the command line that carries the script.
        .lines()
        .map(str::trim_start)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Sentences waiting for Whisper: deleted as soon as they are read.
fn clips_dir() -> PathBuf {
    std::env::temp_dir().join("AppelStudio-voix")
}

pub fn script() -> String {
    script_for(
        &status_path().unwrap_or_else(|| PathBuf::from("voix.txt")),
        None,
        Some(&clips_dir()),
    )
}

/// PowerShell's -EncodedCommand: base64 of the UTF-16LE script.
fn encoded(script: &str) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes: Vec<u8> = script.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let mut out = String::with_capacity(bytes.len() * 4 / 3 + 4);
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | (*b as u32) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= chunk.len() {
                ABC[(n >> (18 - 6 * i) & 63) as usize] as char
            } else {
                '='
            });
        }
    }
    out
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// Whether the listener starts with Windows.
pub fn enabled() -> bool {
    let (key, name) = (wide(RUN), wide(VALUE));
    let mut size = 0u32;
    // Reads only the size of the value: present or not.
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            &mut size,
        ) == ERROR_SUCCESS
    }
}

/// Registers or removes the listener at Windows start, and starts it now.
/// A running listener sees the value disappear and stops on its own.
pub fn set(on: bool) -> Result<()> {
    ensure!(
        !cfg!(test),
        "Les tests ne modifient pas le démarrage de Windows"
    );
    let (key, name) = (wide(RUN), wide(VALUE));
    if on {
        let exe = std::env::current_exe()?;
        let line = wide(&format!("\"{}\" {ARG}", exe.display()));
        let status = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                REG_SZ,
                line.as_ptr().cast(),
                (line.len() * 2) as u32,
            )
        };
        ensure!(
            status == ERROR_SUCCESS,
            "Démarrage de Windows inaccessible ({status})"
        );
        Command::new(exe)
            .arg(ARG)
            .creation_flags(NO_WINDOW)
            .spawn()
            .context("Écoute impossible à lancer")?;
    } else {
        let status = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()) };
        ensure!(
            status == ERROR_SUCCESS || status == 2,
            "Démarrage de Windows inaccessible ({status})"
        );
    }
    Ok(())
}

/// What the listener says to the Studio. A listener of an older Studio, one
/// that only opens it, is replaced by heal() after an update.
/// 4: the words Windows wrote of a sentence (TEXTE) and the new phrases.
const PROTOCOL: u32 = 4;

/// Argument the listener gives to the Studio it opens: it takes the front and says it heard.
/// An order or a state may follow: « --voix start », « --voix wait ».
pub const WOKEN: &str = "--voix";

/// What the listener tells the Studio, as the number the wake message carries:
/// 1 « NoteAI » heard, then the orders, then the states of Whisper.
pub fn signal(what: Option<&str>) -> usize {
    let Some(what) = what else { return 1 };
    if let Some(i) = Order::ALL.iter().position(|o| o.code() == what) {
        return 2 + i;
    }
    match what {
        "wait" => 20,
        "unknown" => 21,
        "noengine" => 22,
        "dictation" => 23,
        _ => 1,
    }
}

/// The command of the Studio for a signal of the listener.
pub fn command(signal: usize) -> Option<String> {
    match signal {
        1 => Some("voice-heard".into()),
        20 => Some("said:wait".into()),
        21 => Some("said:unknown".into()),
        22 => Some("said:noengine".into()),
        23 => Some("said:dictation".into()),
        n => Order::ALL
            .get(n.checked_sub(2)?)
            .map(|o| format!("said:{}", o.code())),
    }
}

/// Whether the Studio takes the front: for a call or a new note. An order
/// keeps the screen as it is, a meeting may be on it; the island answers.
pub fn comes_forward(signal: usize) -> bool {
    signal <= 1 || signal == signal_of(Order::Note)
}

fn signal_of(order: Order) -> usize {
    signal(Some(order.code()))
}

/// Starts the recognizer; its lines (PRET, APPEL) arrive on the channel.
fn engine(script: &str) -> Result<(std::process::Child, mpsc::Receiver<String>)> {
    let mut child = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-EncodedCommand",
            &encoded(script),
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(NO_WINDOW)
        .spawn()
        .context("PowerShell introuvable")?;
    let out = child.stdout.take().context("Écoute indisponible")?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    Ok((child, rx))
}

/// The listener process: waits for the phrase, then opens the Studio.
pub fn listen() -> Result<()> {
    // One listener per session.
    let mutex = unsafe {
        CreateMutexW(
            std::ptr::null(),
            0,
            wide("Local\\AppelStudio.Voix").as_ptr(),
        )
    };
    if mutex.is_null() || unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        if !mutex.is_null() {
            unsafe { CloseHandle(mutex) };
        }
        return Ok(());
    }
    let exe = std::env::current_exe()?;
    let clips = clips_dir();
    // Sentences of a previous session are never read.
    let _ = std::fs::remove_dir_all(&clips);
    std::fs::create_dir_all(&clips)?;
    let script = script();
    // Opens the Studio, or tells the open one: « --voix [order] ».
    let wake = |what: Option<&str>| {
        let mut cmd = Command::new(&exe);
        cmd.arg(WOKEN);
        if let Some(w) = what {
            cmd.arg(w);
        }
        let _ = cmd.spawn();
    };
    let mut last: Option<Instant> = None;
    let mut warmed: Option<Instant> = None;
    let mut last_order: Option<(Order, Instant)> = None;
    let mut ordered_at: Option<Instant> = None;
    let (done_tx, done_rx) = mpsc::channel::<(Instant, Heard)>();
    // The recognizer is restarted if it stops (microphone unplugged, audio service restarted).
    'engine: while enabled() {
        let (mut child, rx) = engine(&script)?;
        loop {
            match rx.recv_timeout(Duration::from_millis(300)) {
                Ok(line) => {
                    let line = line.trim();
                    if line == "APPEL" {
                        if last.is_none_or(|t| t.elapsed() > Duration::from_secs(4)) {
                            last = Some(Instant::now());
                            wake(None);
                        }
                        // An order may follow in Arabic or Darija: Whisper ready sooner.
                        if warmed.is_none_or(|t| t.elapsed() > Duration::from_secs(120)) {
                            warmed = Some(Instant::now());
                            std::thread::spawn(warm_up);
                        }
                    } else if let Some(order) = line
                        .strip_prefix("CMD ")
                        .and_then(Order::parse)
                        .or_else(|| line.strip_prefix("TEXTE ").and_then(at_once))
                    {
                        ordered_at = Some(Instant::now());
                        // Both recognizers, or a sentence said twice: one order.
                        if last_order
                            .is_none_or(|(o, t)| o != order || t.elapsed() > Duration::from_secs(4))
                        {
                            last_order = Some((order, Instant::now()));
                            wake(Some(order.code()));
                        }
                    } else if let Some(file) = line.strip_prefix("AUDIO ").map(PathBuf::from) {
                        // The words Windows wrote were already an order.
                        if ordered_at.is_some_and(|t| t.elapsed() < Duration::from_secs(2)) {
                            if file.parent() == Some(clips.as_path()) {
                                let _ = std::fs::remove_file(&file);
                            }
                        // Only a sentence the listener wrote in its own folder.
                        } else if file.parent() == Some(clips.as_path()) {
                            wake(Some("wait"));
                            let tx = done_tx.clone();
                            let asked = Instant::now();
                            std::thread::spawn(move || {
                                let heard = hear(&file);
                                let _ = std::fs::remove_file(&file);
                                let _ = tx.send((asked, heard));
                            });
                        }
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
            while let Ok((asked, heard)) = done_rx.try_recv() {
                // An order Windows understood meanwhile has already been given;
                // dictated words never are: Windows only knows the bare orders.
                if ordered_at.is_some_and(|t| t + Duration::from_secs(2) >= asked)
                    && !matches!(heard, Heard::Dictation(_))
                {
                    continue;
                }
                match heard {
                    Heard::Dictation(said) => {
                        if keep_dictation(&clips, &said).is_ok() {
                            wake(Some("dictation"));
                        }
                    }
                    Heard::Order(order) => {
                        last_order = Some((order, Instant::now()));
                        wake(Some(order.code()));
                    }
                    Heard::Unclear => wake(Some("unknown")),
                    Heard::NoEngine => wake(Some("noengine")),
                }
            }
            if !enabled() {
                let _ = child.kill();
                break 'engine;
            }
        }
        let _ = child.wait();
        std::thread::sleep(Duration::from_secs(10));
    }
    if let Some(path) = status_path() {
        let _ = std::fs::remove_file(path);
    }
    let _ = std::fs::remove_dir_all(&clips);
    unsafe { CloseHandle(mutex) };
    Ok(())
}

/// An order in what Windows wrote of a sentence, carried out without waiting
/// for Whisper. Words to keep (a note, a task, a title) still wait for it:
/// Windows writes them less well.
fn at_once(text: &str) -> Option<Order> {
    if text.trim().is_empty() || dictation(text).is_some() {
        return None;
    }
    understand(text)
}

/// Reads the model once so that Windows keeps it in memory: Whisper then
/// starts in about two seconds instead of ten.
fn warm_up() {
    let Some((_, model, _)) = crate::engines::local_audio() else {
        return;
    };
    if let Ok(mut file) = std::fs::File::open(model) {
        let mut buffer = vec![0u8; 1 << 20];
        while matches!(std::io::Read::read(&mut file, &mut buffer), Ok(n) if n > 0) {}
    }
}

/// What Whisper made of a sentence said after « NoteAI ».
#[derive(Debug, PartialEq)]
enum Heard {
    Order(Order),
    /// Words to keep: a note, a task, a title or a question.
    Dictation(Dictation),
    Unclear,
    /// The transcription engines are not installed (Paramètres → Moteurs).
    NoEngine,
}

fn hear(clip: &Path) -> Heard {
    let Some((whisper, model, _)) = crate::engines::local_audio() else {
        return Heard::NoEngine;
    };
    let language = order_language();
    match transcribe(clip, &whisper, &model, language) {
        // Anything else is a sentence for the assistant: it understands free speech.
        Ok(text) => dictation(&text).map_or_else(
            || {
                understand(&text).map_or_else(
                    || match conversation(&text) {
                        Some(said) => Heard::Dictation(Dictation::Ask(said)),
                        None => Heard::Unclear,
                    },
                    Heard::Order,
                )
            },
            Heard::Dictation,
        ),
        Err(_) => Heard::Unclear,
    }
}

/// A sentence worth an answer: at least two words once « NoteAI » and the
/// marks Whisper writes for noise (« [Musique] », « (rires) ») are gone.
fn conversation(text: &str) -> Option<String> {
    let clean = BRACKETS.replace_all(text, " ");
    let all: Vec<&str> = clean.split_whitespace().collect();
    let keys: Vec<String> = all
        .iter()
        .map(|w| plain(w.trim_matches(|c: char| !c.is_alphanumeric())))
        .collect();
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    let words = &all[wake_words(&keys)..];
    (words.len() >= 2).then(|| words.join(" ").trim_matches([',', '،', ' ']).to_owned())
}
static BRACKETS: std::sync::LazyLock<regex::Regex> =
    std::sync::LazyLock::new(|| regex::Regex::new(r"\[[^\]]*\]|\([^)]*\)").unwrap());

/// Whisper on a short spoken message of the assistant (the microphone of the chat).
pub fn hear_message(clip: &Path) -> Result<String> {
    let (whisper, model, _) = crate::engines::local_audio()
        .context("Installe d’abord Whisper dans Réglages → Moteurs.")?;
    let text = transcribe(clip, &whisper, &model, order_language())?;
    let text = BRACKETS
        .replace_all(&text, " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    ensure!(
        !text.is_empty(),
        "Je n’ai rien entendu. Réessaie un peu plus près du micro."
    );
    Ok(text)
}

/// Samples of a PCM 16-bit WAV, mixed to mono and brought to 16 kHz for Whisper.
fn mono_16k(bytes: &[u8]) -> Option<Vec<i16>> {
    if bytes.len() < 12 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let (mut format, mut channels, mut rate, mut bits) = (0u16, 0usize, 0u32, 0u16);
    let mut data: Option<&[u8]> = None;
    let mut at = 12;
    while at + 8 <= bytes.len() {
        let size = u32::from_le_bytes(bytes[at + 4..at + 8].try_into().ok()?) as usize;
        let body = &bytes[at + 8..(at + 8).saturating_add(size).min(bytes.len())];
        match &bytes[at..at + 4] {
            b"fmt " if body.len() >= 16 => {
                format = u16::from_le_bytes([body[0], body[1]]);
                channels = u16::from_le_bytes([body[2], body[3]]) as usize;
                rate = u32::from_le_bytes(body[4..8].try_into().ok()?);
                bits = u16::from_le_bytes([body[14], body[15]]);
            }
            b"data" => data = Some(body),
            _ => {}
        }
        at = at.saturating_add(8 + size + (size & 1));
    }
    if !matches!(format, 1 | 0xfffe) || bits != 16 || channels == 0 || rate < 8000 {
        return None;
    }
    let frames: Vec<f32> = data?
        .chunks_exact(2 * channels)
        .map(|f| {
            f.as_chunks::<2>()
                .0
                .iter()
                .map(|s| i16::from_le_bytes([s[0], s[1]]) as f32)
                .sum::<f32>()
                / channels as f32
        })
        .collect();
    let count = (frames.len() as u64 * 16_000 / rate as u64) as usize;
    Some(
        (0..count)
            .map(|i| {
                let x = i as f64 * rate as f64 / 16_000.;
                let j = x as usize;
                let a = frames[j.min(frames.len() - 1)];
                let b = frames.get(j + 1).copied().unwrap_or(a);
                (a + (b - a) * (x - j as f64) as f32) as i16
            })
            .collect(),
    )
}

/// The words of a short sentence, with the Whisper of the Studio. The audio is
/// a few seconds long: a shorter context keeps the answer within seconds.
fn transcribe(clip: &Path, whisper: &Path, model: &Path, language: &str) -> Result<String> {
    let samples = mono_16k(&std::fs::read(clip)?).context("Format audio inattendu")?;
    // Too short or silent: nothing to read.
    ensure!(
        samples.len() >= 4_800 && samples.iter().any(|s| s.unsigned_abs() > 600),
        "Phrase inaudible"
    );
    let dir = tempfile::Builder::new().prefix("appel-ordre-").tempdir()?;
    let mut wav = Vec::with_capacity(44 + samples.len() * 2);
    let data = (samples.len() * 2) as u32;
    for part in [
        &b"RIFF"[..],
        &(36 + data).to_le_bytes(),
        b"WAVEfmt ",
        &16u32.to_le_bytes(),
        &1u16.to_le_bytes(),
        &1u16.to_le_bytes(),
        &16_000u32.to_le_bytes(),
        &32_000u32.to_le_bytes(),
        &2u16.to_le_bytes(),
        &16u16.to_le_bytes(),
        b"data",
        &data.to_le_bytes(),
    ] {
        wav.extend_from_slice(part);
    }
    wav.extend(samples.iter().flat_map(|s| s.to_le_bytes()));
    std::fs::write(dir.path().join("ordre.wav"), wav)?;
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get().clamp(1, 16));
    let mut cmd = Command::new(whisper);
    cmd.current_dir(dir.path())
        .arg("-m")
        .arg(std::path::absolute(model)?)
        .args(["-l", language, "-t", &threads.to_string()])
        .args(["-nt", "-np", "-bs", "1", "-bo", "1", "-ac", "512"]);
    let hint = order_hint(language);
    if !hint.is_empty() {
        cmd.arg("--prompt").arg(hint);
    }
    let mut child = cmd
        .args(["-f", "ordre.wav"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(NO_WINDOW)
        .spawn()
        .context("Whisper indisponible")?;
    let mut out = child.stdout.take().context("Whisper indisponible")?;
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = std::io::Read::read_to_string(&mut out, &mut text);
        text
    });
    let started = Instant::now();
    while child.try_wait()?.is_none() {
        if started.elapsed() > Duration::from_secs(60) {
            let _ = child.kill();
            anyhow::bail!("Whisper trop lent");
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(reader.join().unwrap_or_default().trim().to_owned())
}

/// What the listener last wrote, for Paramètres.
#[derive(Debug, Default, PartialEq)]
pub struct Status {
    pub state: String,
    pub error: String,
    pub start: Option<NaiveDateTime>,
    /// Last time the microphone carried sound.
    pub sound: Option<NaiveDateTime>,
    /// Last "NoteAI" heard: when, confidence in %, and whether it opened the Studio.
    pub heard: Option<(NaiveDateTime, u32, bool)>,
    /// Last order understood at once, and when.
    pub order: Option<(NaiveDateTime, Order)>,
    /// What the listener says to the Studio: 0 before the orders.
    pub protocol: u32,
    /// When the file was written: the listener rewrites it every few seconds.
    pub written: Option<NaiveDateTime>,
}

fn time(s: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(s.trim(), "%Y-%m-%dT%H:%M:%S").ok()
}

impl Status {
    pub fn parse(text: &str) -> Self {
        let mut s = Status::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            match key.trim() {
                "etat" => s.state = value.trim().to_owned(),
                "protocole" => s.protocol = value.trim().parse().unwrap_or(0),
                "erreur" => s.error = value.trim().to_owned(),
                "debut" => s.start = time(value),
                "son" => s.sound = time(value),
                "ordre" => {
                    s.order = value
                        .split_once(';')
                        .and_then(|(t, c)| time(t).zip(Order::parse(c.trim())));
                }
                "entendu" => {
                    let mut parts = value.split(';');
                    if let (Some(t), Some(c), Some(ok)) = (parts.next(), parts.next(), parts.next())
                    {
                        s.heard = time(t)
                            .zip(c.trim().parse().ok())
                            .map(|(t, c)| (t, c, ok.trim() == "oui"));
                    }
                }
                _ => {}
            }
        }
        s
    }

    /// One line for Paramètres, with its tone: 1 fine, 2 to look at, 3 broken.
    pub fn summary(&self, now: NaiveDateTime) -> (String, u8) {
        let ago = |t: NaiveDateTime| (now - t).num_seconds();
        if self.state == "erreur" {
            return (format!("L’écoute ne démarre pas : {}", self.error), 3);
        }
        // Rewritten at least every 10 seconds while it runs.
        if self.written.is_none_or(|t| ago(t) > 40) {
            return (
                "L’écoute est arrêtée. Désactive puis réactive l’option pour la relancer.".into(),
                3,
            );
        }
        if self.state != "ecoute" {
            return ("L’écoute démarre…".into(), 2);
        }
        if let Some((t, order)) = self
            .order
            .filter(|o| ago(o.0) < 6 * 3600 && self.heard.is_none_or(|h| h.0 <= o.0))
        {
            return (
                format!(
                    "À l’écoute · dernière commande « {} » à {}",
                    order.label(),
                    t.format("%H:%M")
                ),
                1,
            );
        }
        if let Some((t, confidence, opened)) = self.heard.filter(|h| ago(h.0) < 6 * 3600) {
            let at = t.format("%H:%M");
            return if opened {
                (
                    format!("À l’écoute · « NoteAI » reconnu à {at} ({confidence} %)"),
                    1,
                )
            } else {
                (format!("Entendu à {at} mais pas assez net ({confidence} %) : parle plus près du micro"), 2)
            };
        }
        if self.start.is_some_and(|t| ago(t) > 60) && self.sound.is_none_or(|t| ago(t) > 3600) {
            return (
                "Le micro ne capte aucun son : vérifie le micro par défaut de Windows".into(),
                2,
            );
        }
        ("À l’écoute · dis « NoteAI » pour ouvrir NoteAI".into(), 1)
    }
}

/// The state of the running listener, if it wrote one.
pub fn status() -> Option<Status> {
    let path = status_path()?;
    let text = std::fs::read_to_string(&path).ok()?;
    let mut s = Status::parse(&text);
    s.written = std::fs::metadata(&path)
        .and_then(|m| m.modified())
        .ok()
        .map(|t| chrono::DateTime::<chrono::Local>::from(t).naive_local());
    Some(s)
}

/// Run by the Studio at start. A listener of an older version (it writes no
/// state) or one that stopped is replaced, so an update takes effect at once.
pub fn heal() {
    if cfg!(test) || !enabled() {
        return;
    }
    std::thread::spawn(|| {
        // A listener that has just started needs a moment to write its state.
        std::thread::sleep(Duration::from_secs(5));
        let now = chrono::Local::now().naive_local();
        // A listener that writes its state, and speaks the orders of this Studio.
        if status().is_some_and(|s| {
            s.protocol == PROTOCOL && s.written.is_some_and(|t| (now - t).num_seconds() < 40)
        }) {
            return;
        }
        let name = wide("Local\\AppelStudio.Voix");
        let running = unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, name.as_ptr()) };
        if !running.is_null() {
            unsafe { CloseHandle(running) };
            if !enabled() {
                return;
            }
            // The old listener sees the value gone within 3 seconds and leaves.
            let key = wide(RUN);
            let value = wide(VALUE);
            unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), value.as_ptr()) };
            std::thread::sleep(Duration::from_secs(5));
        }
        let _ = set(true);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dictated_notes_tasks_titles_and_questions() {
        let tomorrow = (chrono::Local::now().date_naive() + chrono::Days::new(1)).to_string();
        let today = chrono::Local::now().date_naive().to_string();
        let note = |t: &str| Some(Dictation::Note(t.into()));
        assert_eq!(
            dictation("Note : rappeler Sara pour le devis."),
            note("rappeler Sara pour le devis")
        );
        assert_eq!(
            dictation("Prends une note, appeler Karim"),
            note("appeler Karim")
        );
        assert_eq!(dictation("ملاحظة: اتصل بسارة"), note("اتصل بسارة"));
        assert_eq!(
            dictation("Note AI, tâche : envoyer le devis demain"),
            Some(Dictation::Task {
                title: "envoyer le devis".into(),
                due: Some(tomorrow.clone())
            })
        );
        assert_eq!(
            dictation("tâche appeler Karim aujourd'hui"),
            Some(Dictation::Task {
                title: "appeler Karim".into(),
                due: Some(today)
            })
        );
        assert_eq!(
            dictation("task: book the room for tomorrow"),
            Some(Dictation::Task {
                title: "book the room".into(),
                due: Some(tomorrow)
            })
        );
        assert_eq!(
            dictation("Arrête et appelle-la Point hebdo"),
            Some(Dictation::Title("Point hebdo".into()))
        );
        assert_eq!(
            dictation("Stop the meeting and call it weekly sync"),
            Some(Dictation::Title("weekly sync".into()))
        );
        assert_eq!(
            dictation("Quand est la prochaine démo ?"),
            Some(Dictation::Ask("Quand est la prochaine démo".into()))
        );
        assert_eq!(
            dictation("What did we decide about the budget?"),
            Some(Dictation::Ask("What did we decide about the budget".into()))
        );
        // Bare orders stay orders.
        for order in [
            "nouvelle note",
            "new note",
            "lance une réunion",
            "arrête la réunion",
            "annule",
            "stop",
        ] {
            assert_eq!(dictation(order), None, "{order}");
        }
        assert_eq!(understand("nouvelle note"), Some(Order::Note));
    }
    #[test]
    fn dictation_reaches_the_studio_once() {
        let dir = std::env::temp_dir().join(format!("appel-dictee-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let said = Dictation::Task {
            title: "envoyer\nle devis".into(),
            due: Some("2026-12-19".into()),
        };
        keep_dictation(&dir, &said).unwrap();
        assert_eq!(
            read_dictation(&dir),
            Some(Dictation::Task {
                title: "envoyer le devis".into(),
                due: Some("2026-12-19".into())
            })
        );
        // Read once: a second order never repeats it.
        assert_eq!(read_dictation(&dir), None);
        keep_dictation(&dir, &Dictation::Ask("quand ?".into())).unwrap();
        assert_eq!(read_dictation(&dir), Some(Dictation::Ask("quand ?".into())));
        let _ = std::fs::remove_dir_all(&dir);
    }
    /// Windows refuses a command line over 32 767 characters: the listener
    /// would never start.
    #[test]
    fn listener_command_line_fits_windows() {
        let line = encoded(&script()).len() + 64;
        assert!(line < 30_000, "{line} caractères");
        let fr = phrases(ORDERS_FR);
        let en = phrases(ORDERS_EN);
        assert!(fr.len() > 150 && en.len() > 60, "{} {}", fr.len(), en.len());
        let mut apart = Vec::new();
        for list in [&fr, &en] {
            for (i, (p, o)) in list.iter().enumerate() {
                assert!(!p.contains("  ") && p == p.trim(), "{p:?}");
                // A phrase never means two orders.
                assert!(list[i + 1..].iter().all(|(q, r)| q != p || r == o), "{p}");
                // Every phrase Windows may hear is also understood from Whisper.
                if understand(p) != Some(*o) {
                    apart.push(format!("{p} → {:?} au lieu de {o:?}", understand(p)));
                }
            }
        }
        assert!(apart.is_empty(), "{}", apart.join("\n"));
    }
    #[test]
    fn encoded_command_roundtrip() {
        // "Ab" in UTF-16LE is 41 00 62 00.
        assert_eq!(encoded("Ab"), "QQBiAA==");
        assert_eq!(encoded("A"), "QQA=");
        let out = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-EncodedCommand",
                &encoded("'Ecoute ' + (1+1)"),
            ])
            .creation_flags(NO_WINDOW)
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "Ecoute 2");
    }
    #[test]
    fn listener_script_is_valid_powershell() {
        let script = script();
        assert!(script.contains("'Note AI','Ouvre Note AI'"));
        // Parse only: nothing listens to the microphone in tests.
        let check = format!(
            "$e=$null;[void][Management.Automation.Language.Parser]::ParseInput(@'\n{script}\n'@,[ref]$null,[ref]$e);if($e.Count){{$e|%{{$_.Message}};exit 1}}"
        );
        let out = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &check])
            .creation_flags(NO_WINDOW)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stdout)
        );
    }
}

#[cfg(test)]
mod hearing {
    use super::*;
    /// What the listener should say for a spoken file.
    #[derive(Debug, PartialEq)]
    enum Expect {
        Nothing,
        Wake,
        Does(&'static str),
        /// « NoteAI », then a sentence left to Whisper.
        WakeAndClip,
    }
    /// The real script on spoken files instead of the microphone. Skipped
    /// where Windows has no French recognizer or no voice for the sentence.
    /// Parts of a case are said with a pause between them.
    #[test]
    fn listener_hears_the_phrase_and_the_orders() {
        use Expect::*;
        let dir = tempfile::tempdir().unwrap();
        let clips = dir.path().join("clips");
        std::fs::create_dir_all(&clips).unwrap();
        let cases: &[(&str, &[&str], Expect)] = &[
            ("fr", &["Note AI"], Wake),
            ("fr", &["Appel Studio"], Wake),
            ("fr", &["Ouvre Note AI"], Wake),
            ("en", &["Note AI"], Wake),
            ("fr", &["Il faut envoyer le devis demain matin"], Nothing),
            (
                "fr",
                &["La réunion du studio commence à dix heures"],
                Nothing,
            ),
            ("fr", &["On rappelle le client après le déjeuner"], Nothing),
            ("fr", &["Note IA"], Wake),
            ("fr", &["Prends une note à la fin de la réunion"], Nothing),
            ("en", &["Open Note AI"], Wake),
            ("en", &["Take a note about the budget"], Nothing),
            ("fr", &["Appelle-moi demain pour le studio photo"], Nothing),
            ("en", &["The meeting starts at ten in the studio"], Nothing),
            ("en", &["I bought an apple at the store"], Nothing),
            // The old name still works in one breath.
            ("fr", &["Appel Studio, lance une réunion"], Does("start")),
            (
                "fr",
                &["Note AI, lance une réunion avec l'écran"],
                Does("screen"),
            ),
            ("fr", &["Appel Studio, mets en pause"], Does("pause")),
            ("fr", &["Appel Studio, reprends"], Does("resume")),
            ("fr", &["Appel Studio, ajoute un repère"], Does("marker")),
            ("fr", &["Appel Studio, arrête la réunion"], Does("stop")),
            ("fr", &["Appel Studio, enregistre la réunion"], Does("save")),
            ("fr", &["Appel Studio, annule la réunion"], Does("cancel")),
            // In French, « NoteAI », then the order after the signal of the island.
            ("fr", &["Note AI", "lance une réunion"], Does("start")),
            ("fr", &["Note AI", "arrête la réunion"], Does("stop")),
            ("fr", &["Note AI", "nouvelle note"], Does("note")),
            ("en", &["Note AI, start a meeting"], Does("start")),
            ("en", &["Note AI, pause the meeting"], Does("pause")),
            ("en", &["Note AI, stop the meeting"], Does("stop")),
            ("en", &["Note AI", "cancel the meeting"], Does("cancel")),
            // The same orders in the words people use.
            ("fr", &["Note AI", "supprime la"], Does("cancel")),
            (
                "fr",
                &["Note AI", "efface l'enregistrement"],
                Does("cancel"),
            ),
            (
                "fr",
                &["Note AI", "mets l'enregistrement en pause"],
                Does("pause"),
            ),
            ("fr", &["Note AI", "suspends la réunion"], Does("pause")),
            ("fr", &["Note AI", "sauvegarde la réunion"], Does("save")),
            ("fr", &["Note AI", "stoppe l'enregistrement"], Does("stop")),
            (
                "fr",
                &["Appel Studio, supprime l'enregistrement"],
                Does("cancel"),
            ),
            ("en", &["Note AI, delete the recording"], Does("cancel")),
            ("en", &["Note AI, save it"], Does("save")),
            ("en", &["Note AI, put it on hold"], Does("pause")),
            // The same verbs in ordinary sentences trigger nothing.
            ("fr", &["Il faut supprimer la page du site"], Nothing),
            (
                "fr",
                &["On garde le budget pour la prochaine réunion"],
                Nothing,
            ),
            ("en", &["We should delete the old files"], Nothing),
            // A sentence Windows cannot read after the wake words goes to Whisper.
            (
                "fr",
                &["Note AI", "Bonjour à toute l'équipe du matin"],
                WakeAndClip,
            ),
            // Orders without the wake words are ignored.
            ("fr", &["Arrête la réunion"], Nothing),
            ("en", &["Stop the meeting"], Nothing),
        ];
        let mut report = String::new();
        let (mut heard, mut missed, mut false_alarms) = (0usize, 0usize, 0usize);
        for (n, (lang, parts, expected)) in cases.iter().enumerate() {
            let wav = dir.path().join(format!("{n}.wav"));
            let said = parts
                .iter()
                .map(|p| format!("$p.AppendText({});", quoted(p)))
                .collect::<Vec<_>>()
                .join("$p.AppendBreak([TimeSpan]::FromMilliseconds(1300));");
            // A synthetic voice of the language, 16 kHz mono like a headset.
            let speak = format!(
                "Add-Type -AssemblyName System.Speech;$s=New-Object System.Speech.Synthesis.SpeechSynthesizer;\
                 $v=$s.GetInstalledVoices()|?{{$_.VoiceInfo.Culture.TwoLetterISOLanguageName -eq '{lang}'}}|select -first 1;\
                 if(-not $v){{exit 3}};$s.SelectVoice($v.VoiceInfo.Name);$s.Rate=-1;\
                 $f=New-Object System.Speech.AudioFormat.SpeechAudioFormatInfo(16000,[System.Speech.AudioFormat.AudioBitsPerSample]::Sixteen,[System.Speech.AudioFormat.AudioChannel]::Mono);\
                 $s.SetOutputToWaveFile({},$f);$p=New-Object System.Speech.Synthesis.PromptBuilder;{said}\
                 $p.AppendBreak([TimeSpan]::FromMilliseconds(600));$s.Speak($p);$s.Dispose()",
                quoted(&wav.display().to_string()),
            );
            let made = Command::new("powershell.exe")
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-EncodedCommand",
                    &encoded(&speak),
                ])
                .stderr(Stdio::null())
                .creation_flags(NO_WINDOW)
                .status()
                .unwrap();
            if !made.success() {
                report += &format!("{parts:?}: pas de voix {lang}, ignoré\n");
                continue;
            }
            // Same process as the real listener, stopped if a file never ends.
            let listen = |attempt: usize| {
                let status = dir.path().join(format!("{n}-{attempt}.txt"));
                let (mut child, rx) =
                    engine(&script_for(&status, Some(&wav), Some(&clips))).unwrap();
                let started = Instant::now();
                let mut lines = Vec::new();
                loop {
                    match rx.recv_timeout(Duration::from_millis(200)) {
                        Ok(line) if line.trim() != "PRET" => lines.push(line.trim().to_owned()),
                        Ok(_) => {}
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                        Err(mpsc::RecvTimeoutError::Timeout)
                            if started.elapsed() > Duration::from_secs(60) =>
                        {
                            let _ = child.kill();
                            panic!("L’écoute ne s’arrête pas à la fin du fichier : {parts:?}");
                        }
                        Err(_) => {}
                    }
                }
                let _ = child.wait();
                let state = Status::parse(&std::fs::read_to_string(&status).unwrap_or_default());
                (lines, state)
            };
            let judge = |lines: &[String]| {
                // As the Studio reads them: an order, or the words of a sentence.
                let orders: Vec<&str> = lines
                    .iter()
                    .filter_map(|l| {
                        l.strip_prefix("CMD ")
                            .or_else(|| l.strip_prefix("TEXTE ").and_then(at_once).map(Order::code))
                    })
                    .collect();
                let mut clip = lines.iter().find_map(|l| l.strip_prefix("AUDIO "));
                if let (Some(file), false) = (clip, orders.is_empty()) {
                    let _ = std::fs::remove_file(file);
                    clip = None;
                }
                let woke = lines.iter().any(|l| l == "APPEL");
                if let Some(file) = clip {
                    // The sentence is a real WAV that Whisper can read.
                    let bytes = std::fs::read(file).unwrap();
                    assert!(mono_16k(&bytes).is_some_and(|s| s.len() > 8_000), "{file}");
                    let _ = std::fs::remove_file(file);
                }
                match (orders.as_slice(), clip, woke) {
                    ([one], None, _) => Does(Order::parse(one).map_or("?", Order::code)),
                    ([], Some(_), true) => WakeAndClip,
                    ([], None, true) => Wake,
                    ([], None, false) => Nothing,
                    _ => Does("plusieurs"),
                }
            };
            // An order Windows could not read is a sentence for Whisper.
            let fine = |got: &Expect| {
                got == expected || (matches!(expected, Does(_)) && *got == WakeAndClip)
            };
            let (mut lines, state) = listen(0);
            if state.state == "erreur" {
                report += &format!("{parts:?}: pas de reconnaissance ({})\n", state.error);
                continue;
            }
            // The Studio knows this listener speaks its orders.
            assert_eq!(state.protocol, PROTOCOL, "{parts:?}");
            let mut got = judge(&lines);
            // A recognizer under load can miss a phrase it hears otherwise: one
            // more try. Never for a sentence that must trigger nothing.
            if !fine(&got) && *expected != Nothing {
                report += &format!("{parts:?}: {lines:?} au premier essai\n");
                lines = listen(1).0;
                got = judge(&lines);
            }
            if *expected == Nothing {
                false_alarms += usize::from(got != Nothing);
            } else {
                heard += 1;
                missed += usize::from(!fine(&got));
            }
            report += &format!("{parts:?}: {lines:?} attendu={expected:?}\n");
        }
        println!("{report}");
        // Nothing ordinary may ever trigger the Studio. What Windows hears of a
        // synthetic voice also depends on the voice profile of this PC, which
        // changes with use: a miss or two among the phrases is not a fault.
        assert_eq!(false_alarms, 0, "{report}");
        assert!(
            missed * 8 <= heard,
            "{missed} sur {heard} manquées\n{report}"
        );
    }

    /// The whole road of an Arabic or Darija order, with a French sentence
    /// (Windows has no Arabic voice): sentence → WAV → Whisper → order.
    /// Needs the engines of Paramètres; run with --ignored.
    #[test]
    #[ignore]
    fn whisper_understands_a_spoken_order() {
        let Some((whisper, model, _)) = crate::engines::local_audio() else {
            println!("Moteurs absents : ignoré");
            return;
        };
        let dir = tempfile::tempdir().unwrap();
        let wav = dir.path().join("ordre.wav");
        let speak = format!(
            "Add-Type -AssemblyName System.Speech;$s=New-Object System.Speech.Synthesis.SpeechSynthesizer;\
             $v=$s.GetInstalledVoices()|?{{$_.VoiceInfo.Culture.TwoLetterISOLanguageName -eq 'fr'}}|select -first 1;\
             $s.SelectVoice($v.VoiceInfo.Name);$f=New-Object System.Speech.AudioFormat.SpeechAudioFormatInfo(22050,[System.Speech.AudioFormat.AudioBitsPerSample]::Sixteen,[System.Speech.AudioFormat.AudioChannel]::Stereo);\
             $s.SetOutputToWaveFile({},$f);$s.Speak('Mets la réunion en pause, s''il te plaît.');$s.Dispose()",
            quoted(&wav.display().to_string())
        );
        let made = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-EncodedCommand",
                &encoded(&speak),
            ])
            .stderr(Stdio::null())
            .creation_flags(NO_WINDOW)
            .status()
            .unwrap();
        assert!(made.success());
        let started = Instant::now();
        let text = transcribe(&wav, &whisper, &model, "fr").unwrap();
        println!("Whisper : « {text} » en {:?}", started.elapsed());
        assert_eq!(understand(&text), Some(Order::Pause), "{text}");
    }
}

#[test]
fn orders_in_four_languages() {
    let cases: &[(&str, Option<Order>)] = &[
        // Arabic.
        ("ابدأ الاجتماع", Some(Order::Start)),
        ("ابدأ الاجتماع مع الشاشة", Some(Order::Screen)),
        ("توقف مؤقتًا", Some(Order::Pause)),
        ("تابع", Some(Order::Resume)),
        ("ضع علامة", Some(Order::Marker)),
        ("أنهِ الاجتماع", Some(Order::Stop)),
        ("احفظ الاجتماع", Some(Order::Save)),
        ("ألغِ الاجتماع", Some(Order::Cancel)),
        ("ملاحظة جديدة", Some(Order::Note)),
        // Darija, Arabic letters.
        ("بدا الريونيون", Some(Order::Start)),
        ("بدا مع الشاشة", Some(Order::Screen)),
        ("وقف شوية", Some(Order::Pause)),
        ("كمل", Some(Order::Resume)),
        ("دير علامة", Some(Order::Marker)),
        ("سالي الريونيون", Some(Order::Stop)),
        ("سجل الريونيون", Some(Order::Save)),
        ("لغي الريونيون", Some(Order::Cancel)),
        ("نوطة جديدة", Some(Order::Note)),
        ("وحبس التسجيل", Some(Order::Stop)),
        ("سجل الشاشة", Some(Order::Screen)),
        // Darija, Latin letters.
        ("bda r-réunion", Some(Order::Start)),
        ("bda m3a chacha", Some(Order::Screen)),
        ("wqef chwiya", Some(Order::Pause)),
        ("kemmel", Some(Order::Resume)),
        ("dir 3alama", Some(Order::Marker)),
        ("sali r-réunion", Some(Order::Stop)),
        ("sejjel r-réunion", Some(Order::Save)),
        ("lghi r-réunion", Some(Order::Cancel)),
        ("nouta jdida", Some(Order::Note)),
        // French and English, as Whisper writes them.
        ("Lance une réunion.", Some(Order::Start)),
        ("Lance une réunion avec l'écran.", Some(Order::Screen)),
        (
            "Mets la réunion en pause, s'il te plaît.",
            Some(Order::Pause),
        ),
        ("Reprends.", Some(Order::Resume)),
        ("Arrête et enregistre.", Some(Order::Stop)),
        ("Annule la réunion !", Some(Order::Cancel)),
        ("Start a meeting with the screen.", Some(Order::Screen)),
        ("Save the meeting.", Some(Order::Save)),
        ("Nouvelle réunion", Some(Order::Start)),
        // What Whisper wrote for a synthetic French voice.
        ("Arrêt la réunion.", Some(Order::Stop)),
        ("Annulare union.", Some(Order::Cancel)),
        ("et enregistrer la réunion.", Some(Order::Save)),
        ("Metz en pause.", Some(Order::Pause)),
        ("Ajout un repère.", Some(Order::Marker)),
        ("L'Anse en réunion avec l'écran.", Some(Order::Screen)),
        // The same orders said in other words, as the user says them.
        ("Supprime-la.", Some(Order::Cancel)),
        ("Supprime l'enregistrement.", Some(Order::Cancel)),
        ("Efface tout.", Some(Order::Cancel)),
        ("Jette-la à la poubelle.", Some(Order::Cancel)),
        ("Delete it.", Some(Order::Cancel)),
        ("Enregistre-la.", Some(Order::Save)),
        ("Sauvegarde-la.", Some(Order::Save)),
        ("Garde-la.", Some(Order::Save)),
        ("Keep the recording.", Some(Order::Save)),
        ("Ne supprime pas, enregistre-la.", Some(Order::Save)),
        ("Don't delete it, save it.", Some(Order::Save)),
        ("Ne supprime pas la réunion.", None),
        ("Mets l'enregistrement en pause.", Some(Order::Pause)),
        ("Pause l'enregistrement.", Some(Order::Pause)),
        ("Suspends la réunion.", Some(Order::Pause)),
        ("Pose la réunion.", Some(Order::Pause)),
        ("Put it on hold.", Some(Order::Pause)),
        ("Fin de la pause.", Some(Order::Resume)),
        ("Arrête la pause.", Some(Order::Resume)),
        ("Relance l'enregistrement.", Some(Order::Resume)),
        ("Unpause.", Some(Order::Resume)),
        ("Stoppe l'enregistrement.", Some(Order::Stop)),
        ("Coupe l'enregistrement.", Some(Order::Stop)),
        ("C'est fini.", Some(Order::Stop)),
        ("Finish the recording.", Some(Order::Stop)),
        ("Arrête, mets en pause.", Some(Order::Pause)),
        // The examples of the user, with the wake words as Whisper writes them.
        ("Notre AI, lance une réunion.", Some(Order::Start)),
        ("Note AI, pose réunion.", Some(Order::Pause)),
        ("Notre AI, enregistre la réunion.", Some(Order::Save)),
        ("Notre AI, annule la réunion.", Some(Order::Cancel)),
        ("Note AI, reprendre la réunion.", Some(Order::Resume)),
        ("Notre AI, stop the meeting.", Some(Order::Stop)),
        ("Note AI, start the meeting.", Some(Order::Start)),
        ("Note AI, pause the meeting.", Some(Order::Pause)),
        ("Note AI, save the meeting.", Some(Order::Save)),
        ("Note AI, resume the meeting.", Some(Order::Resume)),
        ("Note AI, cancel the meeting.", Some(Order::Cancel)),
        ("Note AI bda meeting", Some(Order::Start)),
        ("Note AI bda la réunion", Some(Order::Start)),
        ("Note AI wagaf meeting", Some(Order::Pause)),
        ("Note AI wagef la réunion", Some(Order::Pause)),
        ("Note AI save meeting", Some(Order::Save)),
        ("Note AI enregistrée la réunion", Some(Order::Save)),
        ("Note AI msah meeting", Some(Order::Cancel)),
        ("Note AI msah la réunion", Some(Order::Cancel)),
        ("Note AI kamel meeting", Some(Order::Resume)),
        ("Note AI kamel la réunion", Some(Order::Resume)),
        ("وقف الريونيون", Some(Order::Pause)),
        ("Notre AI", None),
        // Nothing to do.
        ("Appel Studio.", None),
        ("NoteAI.", None),
        ("Note AI", None),
        ("آبل ستوديو", None),
        ("Bonjour à toute l'équipe du matin", None),
        ("أنه يوم جميل", None),
        ("On se voit demain au bureau.", None),
        // The hint repeated by Whisper on a noise.
        (order_hint("fr"), None),
        (order_hint("en"), None),
        (order_hint("ar"), None),
        ("", None),
    ];
    for (text, expected) in cases {
        assert_eq!(understand(text), *expected, "{text}");
    }
    for o in Order::ALL {
        assert_eq!(Order::parse(o.code()), Some(o));
    }
}

#[test]
fn every_signal_reaches_the_studio() {
    assert_eq!(command(signal(None)).as_deref(), Some("voice-heard"));
    for o in Order::ALL {
        let n = signal(Some(o.code()));
        assert_eq!(command(n), Some(format!("said:{}", o.code())));
        assert_eq!(comes_forward(n), o == Order::Note, "{o:?}");
    }
    for state in ["wait", "unknown", "noengine", "dictation"] {
        assert_eq!(command(signal(Some(state))), Some(format!("said:{state}")));
    }
    assert!(!comes_forward(signal(Some("dictation"))));
    // Anything else is only a call; nothing is not a signal.
    assert_eq!(signal(Some("rm -rf")), 1);
    assert_eq!(command(0), None);
    assert_eq!(command(11), None);
    assert!(comes_forward(0) && comes_forward(1));
}

#[test]
fn sentence_brought_to_16_khz_mono() {
    // 0.1 s of 48 kHz stereo: 4800 frames, left 1000 and right 3000.
    let frames = 4_800u32;
    let mut wav = Vec::new();
    for part in [
        &b"RIFF"[..],
        &(36 + frames * 4).to_le_bytes(),
        b"WAVEfmt ",
        &16u32.to_le_bytes(),
        &1u16.to_le_bytes(),
        &2u16.to_le_bytes(),
        &48_000u32.to_le_bytes(),
        &192_000u32.to_le_bytes(),
        &4u16.to_le_bytes(),
        &16u16.to_le_bytes(),
        b"data",
        &(frames * 4).to_le_bytes(),
    ] {
        wav.extend_from_slice(part);
    }
    for _ in 0..frames {
        wav.extend(1000i16.to_le_bytes());
        wav.extend(3000i16.to_le_bytes());
    }
    let mono = mono_16k(&wav).unwrap();
    assert_eq!(mono.len(), 1_600);
    assert!(mono.iter().all(|&s| s == 2000));
    assert!(mono_16k(b"RIFF....WAVEjunk").is_none());
}

#[test]
fn status_line_for_settings() {
    let now = NaiveDateTime::parse_from_str("2026-12-18T10:00:00", "%Y-%m-%dT%H:%M:%S").unwrap();
    let mut s = Status::parse(
        "etat=ecoute\ndebut=2026-12-18T09:00:00\nson=2026-12-18T09:59:50\nentendu=2026-12-18T09:58:00;87;oui\nerreur=\n",
    );
    s.written = Some(now);
    assert_eq!(s.heard.map(|h| (h.1, h.2)), Some((87, true)));
    let (line, tone) = s.summary(now);
    assert!(
        line.contains("09:58") && line.contains("87 %") && tone == 1,
        "{line}"
    );
    s.heard = s.heard.map(|h| (h.0, 41, false));
    assert_eq!(s.summary(now).1, 2);
    s.heard = None;
    s.sound = None;
    assert!(s.summary(now).0.contains("aucun son"));
    s.written = Some(now - chrono::Duration::minutes(5));
    assert_eq!(s.summary(now).1, 3);
    assert_eq!(
        Status::parse("etat=erreur\nerreur=Pas de micro")
            .summary(now)
            .1,
        3
    );
}
