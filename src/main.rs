#![windows_subsystem = "windows"]
mod application;
mod brand;
mod domain;
mod media;
mod platform;
mod presentation;
mod services;
use anyhow::{ensure, Context, Result};
use chrono::Local;
use data::*;
use domain::data;
use media::{capture, edit};
use paint::*;
use platform::host;
use presentation::paint;
use services::{ai, engines, speech};
use std::{
    fs,
    path::{Path, PathBuf},
    ptr::null_mut,
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        mpsc::*,
        Arc,
    },
    thread,
    time::Instant,
};
use windows_sys::Win32::{Foundation::HWND, UI::WindowsAndMessaging::*};
#[derive(PartialEq, Clone, Copy)]
enum Page {
    Dashboard,
    Document,
    Pages,
    Trash,
    Search,
    Home,
    Record,
    Edit,
    Tasks,
    Memory,
    Chat,
    Settings,
    Export,
}
enum Event {
    Image(Evidence),
    Note(String),
    Done(Result<Done>),
    Live(String, bool),
    Partial(String),
    Talk(application::talk::TalkEvent),
}
enum Done {
    Recovered(Vec<PathBuf>),
    Text(Vec<Evidence>, bool),
    Brief(ai::Brief),
    Answer(Exchange),
    Recorded(PathBuf),
    Ok(String),
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Exchange {
    question: String,
    answer: String,
    passages: String,
    #[serde(default)]
    previous_question: Option<String>,
}
#[derive(Clone, Copy, PartialEq)]
enum Planner {
    Agenda,
    Review,
    List,
    Board,
    Calendar,
    Notes,
}
struct Studio {
    deck: media::player::Deck,
    desktop: application::desktop::Workspace,
    link: Option<application::mobile::Link>,
    transcript_view: bool,
    expanded_note: bool,
    processing_doc: Option<usize>,
    doc: usize,
    side_scroll: i32,
    side_max: i32,
    side_width: i32,
    pending_edit: Option<String>,
    pending_y: Option<i32>,
    search_hits: Vec<usize>,
    search: String,
    /// Last keystroke in the search field. The full-text query runs once typing pauses.
    search_due: Option<std::time::Instant>,
    planner: Planner,
    detail: Option<(usize, usize)>,
    calendar_day: chrono::NaiveDate,
    alarm_check: i64,
    list_bounds: (i32, i32),
    compact: bool,

    picked: std::collections::BTreeSet<(usize, usize)>,
    task_filter: usize,
    task_sort: usize,
    main: HWND,
    mini: HWND,
    hits: Vec<Hit>,
    mini_hits: Vec<Hit>,
    hover: String,
    key_focus: String,
    down: String,
    over: HWND,
    expanded: bool,
    seek_x: i32,
    scroll: i32,
    media_filter: u8,
    list_scroll: i32,
    max_scroll: i32,
    list_max: i32,
    store: Store,
    root: PathBuf,
    page: Page,
    index: usize,
    tab: usize,
    clip: usize,
    query: String,
    answer: String,
    exchanges: Vec<Exchange>,
    passages: String,
    status: String,
    live: String,
    live_transcript: String,
    live_summary: bool,
    tx: Sender<Event>,
    rx: Receiver<Event>,
    busy: bool,
    cancel: Arc<AtomicBool>,
    rec: Option<Arc<capture::Control>>,
    pending_items: Vec<Evidence>,
    record_doc: Option<usize>,
    record_title: Option<String>,
    /// The pending answer was asked by voice: the island says it.
    voice_asked: bool,
    /// Set when the running capture is thrown away instead of saved.
    record_discard: bool,
    /// The meeting a capture just became, and when: « supprime-la » said
    /// right after the stop offers to remove it.
    last_capture: Option<(String, Instant)>,
    /// Capture confirmed and waiting for the 3-2-1: start time, page link, encoder.
    countdown: Option<(Instant, bool, Option<PathBuf>)>,
    /// When the captured sound last fell silent, for the automatic stop.
    quiet_since: Option<Instant>,
    /// Island notification: text, when it appeared, tone (0 info, 1 done, 2 removed).
    toast: Option<(String, Instant, u8)>,
    mic: bool,
    pc: bool,
    video: bool,
    clean: bool,
    history: Vec<Vec<edit::Clip>>,
    redo: Vec<Vec<edit::Clip>>,
    pulse_frame: usize,
    /// Dynamic Island morph: 0 is the compact pill, 1 the unfolded panel. A spring
    /// drives it, so it briefly overshoots like the Apple animation.
    island_t: f32,
    island_v: f32,
    /// The island stays open until this instant (hover grace, intro on opening).
    island_hold: Option<std::time::Instant>,
    /// Set after "Replier": hovering does not reopen until the cursor leaves.
    island_dismissed: bool,
    island_running: bool,
    meter: Vec<i32>,
    file: PathBuf,
    job_index: usize,
    ff: Option<PathBuf>,
    peaks: Vec<f32>,
    total: f64,
    playing: bool,
    installed: (bool, bool),
    live_busy: Arc<AtomicBool>,
    last_live: u64,
    talk: application::talk::Talk,
}
fn stamp() -> String {
    Local::now().format("%Y%m%d-%H%M%S-%f").to_string()
}
fn clock(t: f64) -> String {
    if t < 0. {
        return "—".into();
    }
    let t = t as usize;
    format!("{:02}:{:02}", t / 60, t % 60)
}
fn main() {
    if let Err(e) = run() {
        host::message(null_mut(), &format!("{e:#}"))
    }
}
fn run() -> Result<()> {
    if !cfg!(test) && std::env::args().nth(1).as_deref() == Some(platform::voice::ARG) {
        return platform::voice::listen();
    }
    if std::env::args().nth(1).as_deref() == Some("--empty-library") {
        let dir = PathBuf::from(std::env::args_os().nth(2).context("Dossier absent")?);
        fs::create_dir(&dir)?;
        Store::empty_library().save(&dir)?;
        let check = Store::load(&dir)?;
        ensure!(
            check.meetings.is_empty() && check.pages.is_empty() && check.messages.is_empty(),
            "La nouvelle base doit être vide"
        );
        return Ok(());
    }
    let preview = std::env::args()
        .nth(1)
        .filter(|s| s == "--preview")
        .and_then(|_| std::env::args().nth(2));
    let tmp = tempfile::tempdir()?;
    // Acquire before touching the real library, including its first migration.
    let isolated = cfg!(test) || preview.is_some();
    // Opened by the voice listener: say it was heard, or do the order.
    if !isolated && std::env::args().nth(1).as_deref() == Some(platform::voice::WOKEN) {
        let what = std::env::args().nth(2);
        host::WOKEN.store(
            platform::voice::signal(what.as_deref()),
            std::sync::atomic::Ordering::Relaxed,
        );
    }
    let _instance = if isolated {
        None
    } else {
        // Already open: the open Studio comes to the front instead.
        match host::acquire_instance()? {
            Some(instance) => Some(instance),
            None => return Ok(()),
        }
    };
    let root = if isolated {
        tmp.path().join("test")
    } else {
        data::live_root()?
    };
    fs::create_dir_all(root.join("medias"))?;
    if !isolated
        && !root.join("studio.db").try_exists()?
        && !root.join("studio.json").try_exists()?
        && !root.join("studio-precedent.json").try_exists()?
        && root
            .parent()
            .is_some_and(|dir| matches!(dir.join("reunions.json").try_exists(), Ok(false)))
    {
        Store::empty_library().save(&root)?;
    }
    let mut store = Store::load(&root)?;
    for m in &mut store.meetings {
        if m.demo && m.id == "demo-atlas" {
            m.brief = Some(data::example(&store.prefs.lang));
            m.title = "Studio Atlas".into();
        }
    }
    for m in &mut store.meetings {
        if m.state == "Transcription" {
            m.state = "En file".into();
        }
    }
    let (tx, rx) = channel();
    let mut s = Studio {
        deck: Default::default(),
        desktop: Default::default(),
        link: None,
        transcript_view: false,
        expanded_note: false,
        processing_doc: None,
        doc: 0,
        side_scroll: 0,
        side_max: 0,
        side_width: 0,
        pending_edit: None,
        pending_y: None,
        search_hits: vec![],
        search: String::new(),
        search_due: None,
        main: null_mut(),
        mini: null_mut(),
        hits: vec![],
        mini_hits: vec![],
        hover: String::new(),
        key_focus: String::new(),
        down: String::new(),
        over: null_mut(),
        expanded: false,
        seek_x: 0,
        scroll: 0,
        media_filter: 0,
        list_scroll: 0,
        max_scroll: 0,
        list_max: 0,
        exchanges: store.messages.clone(),
        store,
        root,
        page: Page::Dashboard,
        list_bounds: (0, 0),
        compact: false,

        planner: Planner::List,
        detail: None,
        calendar_day: Local::now().date_naive(),
        alarm_check: 0,
        picked: Default::default(),
        task_filter: 0,
        task_sort: 0,
        index: 0,
        tab: 0,
        clip: 0,
        query: String::new(),
        answer: String::new(),

        passages: String::new(),
        status: "Prêt  ·  Données conservées sur cet ordinateur".into(),
        live: String::new(),
        live_transcript: String::new(),
        live_summary: false,
        tx,
        rx,
        busy: false,
        cancel: Arc::default(),
        rec: None,
        pending_items: vec![],
        record_doc: None,
        record_title: None,
        voice_asked: false,
        record_discard: false,
        last_capture: None,
        countdown: None,
        quiet_since: None,
        toast: None,
        mic: true,
        pc: true,
        video: false,
        clean: false,
        history: vec![],
        redo: vec![],
        pulse_frame: 0,
        island_t: 0.,
        island_v: 0.,
        island_hold: None,
        island_dismissed: false,
        island_running: false,
        meter: vec![0; 37],
        file: PathBuf::new(),
        job_index: 0,
        ff: engines::local_ffmpeg(),
        peaks: vec![],
        total: 0.,
        playing: false,
        installed: engines::available(),
        live_busy: Arc::default(),
        last_live: 0,
        talk: Default::default(),
    };
    if !s.store.desktop_layout {
        s.store.desktop_layout = true;
        s.store.prefs.dark = true;
    }
    let doc = s
        .store
        .recent_pages()
        .into_iter()
        .find(|&i| s.store.pages[i].session.is_some());
    let doc = doc.or_else(|| preview.as_ref().map(|_| s.store.session_page()));
    s.doc = doc.unwrap_or_default();
    s.page = if s.store.meetings.is_empty() || doc.is_none() {
        Page::Dashboard
    } else {
        Page::Document
    };
    if let Some(d) = preview {
        let p = Path::new(&d);
        fs::create_dir_all(p)?;
        host::check_window_icons()?;
        host::previews(p)?;
        for (w, h) in [(1315, 851), (930, 610), (1536, 900)] {
            let mut canvas = Canvas::new(w, h, 1.);
            s.draw(&mut canvas);
            canvas.png(&p.join(format!("Bureau-{w}.png")))?;
        }
        s.transcript_view = true;
        s.store.prefs.dark = false;
        let mut transcript = Canvas::new(1315, 851, 1.);
        s.draw(&mut transcript);
        transcript.png(&p.join("Bureau-clair.png"))?;
        s.transcript_view = false;
        s.doc = 0;
        for (id, page) in [
            ("Accueil", Page::Dashboard),
            ("Page", Page::Document),
            ("Recherche", Page::Search),
            ("Pages", Page::Pages),
            ("Reunions", Page::Home),
            ("Capture", Page::Record),
            ("Montage", Page::Edit),
            ("Taches", Page::Tasks),
            ("Reglages", Page::Settings),
            ("Memoire", Page::Memory),
            ("Exports", Page::Export),
        ] {
            s.page = page;
            for (w, h) in [(1260, 805), (930, 610)] {
                let mut c = Canvas::new(w, h, 1.);
                s.draw(&mut c);
                c.png(&p.join(format!("{id}-{w}.png")))?
            }
        }
        // The Assistant: its welcome, then a fictional conversation.
        s.page = Page::Chat;
        let mut c = Canvas::new(1260, 805, 1.);
        s.draw(&mut c);
        c.png(&p.join("Assistant-accueil.png"))?;
        for (role, text) in [
            ("user", "Résume ma dernière réunion et dis-moi ce qui reste à faire"),
            ("assistant", "Lors du « Point hebdo » du 12 décembre, l’équipe a validé les maquettes et fixé la démonstration client à mardi.\n\nIl reste :\n• Envoyer le devis au client (Karim, vendredi)\n• Préparer la démonstration (Sofia, mardi)"),
            ("user", "Ajoute une tâche : rappeler Nadia demain"),
            ("assistant", "C’est noté : « Rappeler Nadia » pour demain."),
            ("user", "شنو خاصني نوجد للاجتماع ديال الاثنين؟"),
        ] {
            s.talk.turns.push(services::chat::Turn { role: role.into(), text: text.into() });
        }
        s.talk.busy = true;
        s.talk.live = "خاصك توجد ثلاثة ديال الحوايج: جدول الأعمال، الأرقام ديال الميزانية".into();
        for (w, h) in [(1260, 805), (930, 610)] {
            s.scroll = i32::MAX / 2;
            let mut c = Canvas::new(w, h, 1.);
            s.draw(&mut c);
            s.draw(&mut c);
            c.png(&p.join(format!("Assistant-{w}.png")))?;
        }
        s.talk = Default::default();
        s.scroll = 0;
        // A page transition caught a third of the way, Accueil to Tâches.
        let mut before = Vec::new();
        s.page = Page::Dashboard;
        let mut c = Canvas::new(1260, 805, 1.);
        s.draw(&mut c);
        c.snapshot_into(&mut before);
        s.page = Page::Tasks;
        let mut c = Canvas::new(1260, 805, 1.);
        s.draw(&mut c);
        let left = s.side_width.max(0);
        c.reveal(&before, [left, 40, 1260 - left, 765], 0.35);
        c.png(&p.join("Transition.png"))?;
        s.page = Page::Tasks;
        s.planner = Planner::Review;
        let mut m = Meeting {
            title: "Point hebdomadaire".into(),
            ..Default::default()
        };
        m.propose(&mut example("fr"));
        s.store.meetings.push(m);
        let mut sample = Canvas::new(930, 610, 1.);
        s.draw(&mut sample);
        sample.png(&p.join("Validation.png"))?;
        s.store.meetings.pop();
        s.planner = Planner::Board;
        s.page = Page::Tasks;
        s.compact = true;
        for (title, owner, state) in [
            ("Envoyer le devis", "Samira", "À suivre"),
            ("Vérifier les dates", "Youssef", "En cours"),
            ("Écrire le brief", "Sara", "Terminé"),
        ] {
            s.store.personal.add_task(title, owner, "")?;
            let k = key(s.store.personal.manual.last().unwrap());
            s.store.personal.statuses.insert(k, state.into());
        }
        s.store.personal.title = "Mes tâches personnelles".into();
        for (i, a) in s.store.personal.manual.iter().enumerate() {
            let start = s.calendar_day.and_hms_opt(9 + i as u32 * 3, 0, 0).unwrap();
            let duration = if i == 1 {
                chrono::Duration::days(2)
            } else {
                chrono::Duration::minutes(45)
            };
            let mut plan = Plan {
                category: "Client".into(),
                priority: Priority::ALL[i],
                alarm: (i == 0).then_some(start),
                ..Default::default()
            };
            plan.set_interval(Some(start), Some(start + duration))?;
            plan.notes.requirements =
                "Vérifier les quantités et la date de livraison avant l’envoi du devis.".into();
            plan.notes.log =
                "Tarifs confirmés. Il reste à relire les conditions de paiement.".into();
            s.store.personal.plans.insert(key(a), plan);
        }
        s.store.notebook = Notes {
            requirements:
                "Préparer le bilan de la semaine.\nVérifier les engagements de chaque réunion."
                    .into(),
            log: "Les maquettes sont validées.\nProchaine étape : préparer la démonstration."
                .into(),
        };
        let mut board = Canvas::new(930, 610, 1.);
        s.draw(&mut board);
        board.png(&p.join("Kanban.png"))?;
        s.compact = false;
        for (name, mode, detail) in [
            ("Calendrier", Planner::Calendar, None),
            ("Horaire", Planner::Agenda, None),
            ("Notes", Planner::Notes, None),
            ("Priorites", Planner::List, None),
            ("Fiche", Planner::List, Some((s.store.meetings.len(), 0))),
        ] {
            s.planner = mode;
            s.detail = detail;
            for (w, h) in [(1260, 805), (930, 610)] {
                let mut c = Canvas::new(w, h, 1.);
                s.draw(&mut c);
                c.png(&p.join(format!("{name}-{w}.png")))?;
            }
        }
        s.detail = None;
        s.store.pages[0].favorite = true;
        s.page = Page::Document;
        s.store.prefs.dark = true;
        let mut night = Canvas::new(1260, 805, 1.);
        s.draw(&mut night);
        night.png(&p.join("Page-sombre.png"))?;
        let mut table_dark = Canvas::new(1260, 805, 1.);
        s.page = Page::Tasks;
        s.planner = Planner::List;
        s.draw(&mut table_dark);
        table_dark.png(&p.join("Table-sombre.png"))?;
        s.store.prefs.dark = false;
        let page_id = s.store.new_page(None);
        s.doc = page_id;
        s.store.pages[page_id].apply_template(0);
        s.store.pages[page_id].blocks[1].text =
            "Valider le calendrier et les responsabilités.".into();
        s.store.pages[page_id].blocks[3].text =
            "Envoyer le devis avant la prochaine réunion.".into();
        s.store.pages[page_id].blocks[5].text = "Confirmer les dates avec le client".into();
        s.store.pages[page_id]
            .meetings
            .push(s.store.meetings[0].id.clone());
        s.page = Page::Document;
        let mut linked = Canvas::new(1260, 805, 1.);
        s.draw(&mut linked);
        linked.png(&p.join("Page-reunion.png"))?;
        let mut scaled = Canvas::new(1395, 915, 1.5);
        s.draw(&mut scaled);
        scaled.png(&p.join("Page-150.png"))?;
        s.doc = 0;
        s.store.personal = Default::default();
        s.store.prefs.dark = true;
        s.page = Page::Dashboard;
        let mut c = Canvas::new(930, 610, 1.);
        s.draw(&mut c);
        c.png(&p.join("Sombre.png"))?;
        s.store.prefs.dark = false;
        s.page = Page::Home;
        for code in ["mix", "fr", "en", "ary"] {
            s.act(&format!("lang:{code}"))?;
            let mut c = Canvas::new(1260, 805, 1.);
            s.draw(&mut c);
            c.png(&p.join(format!("Brief-{code}.png")))?;
        }
        for exp in [true, false] {
            s.expanded = exp;
            // Unfolded panel, or the resting pill.
            let mut c = if exp {
                Canvas::new(780, 552, 2.)
            } else {
                Canvas::new(464, 76, 2.)
            };
            s.draw_mini(&mut c);
            c.png(&p.join(format!("Mini-{exp}.png")))?;
            if exp {
                s.store.prefs.dark = true;
                let mut dark = Canvas::new(780, 552, 2.);
                let old = s.video;
                s.video = true;
                s.draw_mini(&mut dark);
                s.video = old;
                dark.png(&p.join("Mini-dark.png"))?;
                let ctrl = Arc::new(capture::Control::default());
                ctrl.started.store(true, Relaxed);
                s.rec = Some(ctrl.clone());
                s.pulse_frame = 5;
                for paused in [false, true] {
                    ctrl.paused.store(paused, Relaxed);
                    s.expanded = false;
                    for (i, v) in [35, 20, 48, 94, 30, 67, 51, 23, 60].iter().enumerate() {
                        s.meter[28 + i] = *v;
                    }
                    let mut strip = Canvas::new(424, 76, 2.);
                    s.draw_mini(&mut strip);
                    strip.png(&p.join(if paused {
                        "Barre-pause.png"
                    } else {
                        "Barre-direct.png"
                    }))?;
                    if paused {
                        // The answer to « NoteAI, mets en pause » during the meeting.
                        s.toast = Some((
                            "Pause · « NoteAI, reprends » pour continuer".into(),
                            Instant::now()
                                .checked_sub(std::time::Duration::from_secs(1))
                                .unwrap_or_else(Instant::now),
                            3,
                        ));
                        let ((w, _), _) = s.island_size();
                        let mut said = Canvas::new(w as i32 * 2, 76, 2.);
                        s.draw_mini(&mut said);
                        said.png(&p.join("Barre-ordre-vocal.png"))?;
                        s.toast = None;
                    }
                    if !paused {
                        // Frame of the morph, 70 % of the way from pill to panel.
                        let mut wide = Canvas::new(672, 410, 2.);
                        s.draw_mini(&mut wide);
                        wide.png(&p.join("Barre-commandes.png"))?;
                    }
                    s.expanded = true;
                    let mut state = Canvas::new(390, 276, 1.);
                    s.draw_mini(&mut state);
                    state.png(&p.join(if paused {
                        "Mini-pause.png"
                    } else {
                        "Mini-actif.png"
                    }))?;
                }
                s.rec = None;
                s.store.prefs.dark = false;
            }
        }
        let mut bar = Canvas::new(232, 38, 1.);
        s.draw_mini(&mut bar);
        bar.png(&p.join("Mini-100.png"))?;
        // 3-2-1 before a capture, in the island and on the capture page.
        s.countdown = Some((Instant::now(), false, None));
        s.expanded = true;
        let mut count = Canvas::new(390, 276, 1.);
        s.draw_mini(&mut count);
        count.png(&p.join("Mini-decompte.png"))?;
        s.expanded = false;
        s.page = Page::Record;
        let mut count = Canvas::new(1260, 805, 1.);
        s.draw(&mut count);
        count.png(&p.join("Capture-decompte.png"))?;
        s.countdown = None;
        // Island notification, held open, in the window and in the resting pill.
        let shown = Instant::now()
            .checked_sub(std::time::Duration::from_secs(1))
            .unwrap_or_else(Instant::now);
        for (text, tone) in [
            ("Transcription prête", 1),
            ("Enregistrement supprimé · rien n’a été sauvegardé", 2),
        ] {
            s.toast = Some((text.into(), shown, tone));
            let mut note = Canvas::new(1260, 805, 1.);
            s.draw(&mut note);
            note.png(&p.join(format!("Notification-{tone}.png")))?;
        }
        let ((pill_w, _), _) = s.island_size();
        let mut pill = Canvas::new(pill_w as i32 * 2, 76, 2.);
        s.draw_mini(&mut pill);
        pill.png(&p.join("Mini-notification.png"))?;
        s.toast = None;
        s.page = Page::Dashboard;
        for title in [
            "Revue du calendrier",
            "Préparation du devis",
            "Point hebdomadaire",
            "Suivi des commandes",
        ] {
            s.store.meetings.push(Meeting {
                title: title.into(),
                date: Local::now().date_naive().to_string(),
                ..Default::default()
            });
        }
        s.status.clear();
        s.page = Page::Home;
        s.tab = 4;
        s.store.meetings[0].project = "Atlas".into();
        s.store.meetings[0].items.push(Evidence {
            id: uid(),
            kind: "repère".into(),
            start: 65000,
            text: "Budget et validation".into(),
            ..Default::default()
        });
        let mut view = Canvas::new(930, 610, 1.);
        s.draw(&mut view);
        view.png(&p.join("Chronologie.png"))?;
        s.tab = 3;
        s.store.meetings[0].items.push(Evidence {
            id: uid(),
            kind: "capture".into(),
            start: 142000,
            caption: "Manuelle".into(),
            text: "Budget validé · 12 450 MAD".into(),
            thumbnail: (0..14400)
                .map(|i| {
                    if i % 160 < 6 {
                        0x2383df
                    } else if (12..26).contains(&(i / 160)) && (15..109).contains(&(i % 160)) {
                        0x263147
                    } else if i / 160 > 36 && i / 160 < 70 && i % 160 > 15 && i % 160 < 140 {
                        0x97bddf
                    } else {
                        0xf2f6fa
                    }
                })
                .collect(),
            ..Default::default()
        });
        let mut gallery = Canvas::new(930, 610, 1.);
        s.draw(&mut gallery);
        gallery.png(&p.join("Captures.png"))?;
        s.tab = 0;
        s.page = Page::Dashboard;
        let mut desk = Canvas::new(1284, 816, 1.);
        s.draw(&mut desk);
        desk.png(&p.join("Studio-100.png"))?;
        s.page = Page::Home;
        s.tab = 1;
        s.store.meetings[0].media = Some("Exemple.wav".into());
        s.store.meetings[0].duration_ms = 93000;
        for (start, speaker, text) in [
            (2000, "Moi", "On confirme le lancement du projet vendredi ?"),
            (
                12500,
                "Interlocuteurs",
                "Oui, je prépare les éléments pour la présentation.",
            ),
            (
                43200,
                "Moi",
                "Je m’occupe du budget et des prochaines étapes.",
            ),
        ] {
            s.store.meetings[0].items.push(Evidence {
                id: uid(),
                kind: "segment".into(),
                text: text.into(),
                speaker: speaker.into(),
                start,
                ..Default::default()
            });
        }
        s.store.meetings[0].demo = false;
        s.deck.state = media::player::State {
            ready: true,
            ms: 15400,
            duration: 93000,
            peaks: Arc::new(
                (0..270)
                    .map(|i| {
                        let a = i as f32;
                        (a * 0.82).sin().abs() * (a * 0.093).cos().abs() * (a * 0.37).cos().abs()
                    })
                    .collect(),
            ),
            ..Default::default()
        };
        let mut c = Canvas::new(1260, 805, 1.);
        s.draw(&mut c);
        c.png(&p.join("Sequences.png"))?;
        s.store.prefs.dark = true;
        let mut dark = Canvas::new(1310, 850, 1.);
        s.draw(&mut dark);
        dark.png(&p.join("Lecteur-audio.png"))?;
        let mut slide = Canvas::new(1024, 576, 4. / 3.);
        slide.round(0, 0, 768, 432, 0, 0xf4f6fb);
        slide.round(0, 0, 768, 10, 0, 0x3458c3);
        slide.txt(
            45,
            42,
            680,
            "STUDIO ATLAS     /     RÉUNION DE SUIVI",
            18,
            true,
            0x3458c3,
        );
        slide.txt(45, 92, 700, "Préparation du lancement", 40, true, 0x142043);
        for (i, (label, progress)) in [
            ("Conception", 100),
            ("Développement", 80),
            ("Validation", 40),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 195 + i as i32 * 57;
            slide.txt(45, y, 200, label, 20, true, 0x364364);
            slide.round(250, y + 5, 380, 16, 8, 0xdce3f3);
            slide.round(250, y + 5, 380 * progress / 100, 16, 8, 0x3458c3);
            slide.txt(655, y, 90, &format!("{progress} %"), 18, true, 0x142043);
        }
        slide.txt(
            45,
            378,
            660,
            "Jalon suivant   /   Présentation de vendredi",
            17,
            false,
            0x364364,
        );
        s.deck.state.video = true;
        s.deck.state.frame = Some(Arc::new(
            slide
                .pixels()
                .as_chunks::<3>()
                .0
                .iter()
                .flat_map(|v| [v[2], v[1], v[0], 255])
                .collect(),
        ));
        s.store.meetings[0].media = Some("Exemple.mp4".into());
        for (width, height, dark) in [(1310, 850, true), (930, 610, false), (1470, 960, false)] {
            s.store.prefs.dark = dark;
            let mut c = Canvas::new(width, height, 1.);
            s.draw(&mut c);
            c.png(&p.join(format!("Lecteur-video-{width}.png")))?;
            if width == 1310 {
                s.deck.large = true;
                let mut big = Canvas::new(width, height, 1.);
                s.draw(&mut big);
                big.png(&p.join("Lecteur-agrandi.png"))?;
                s.deck.large = false;
            }
        }
        s.store.meetings[0].id = "test-screen".into();
        s.store.meetings[0].capture_source = "Micro + PC".into();
        s.store.meetings[0].recorded_at =
            chrono::NaiveDateTime::parse_from_str("2026-12-16 09:41", "%Y-%m-%d %H:%M").ok();
        s.store.meetings[1].id = "test-audio".into();
        s.store.meetings[1].media = Some("20261216-084300-000000000.wav".into());
        s.store.meetings[1].duration_ms = 208000;
        s.store.meetings[1].capture_source = "Micro".into();
        s.doc = s.store.session_page();
        let doc = &mut s.store.pages[s.doc];
        doc.meetings = vec!["test-audio".into(), "test-screen".into()];
        let room = doc.session.as_mut().unwrap();
        room.name = "Point de lancement".into();
        room.participants = "Nadia, Karim".into();
        room.notes = "Valider le budget et confirmer la date de présentation.".into();
        s.store.pages[0].favorite = true;
        s.page = Page::Document;
        s.scroll = 0;
        s.expanded_note = false;
        s.transcript_view = false;
        for (w, h, dark) in [(1307, 841, true), (930, 610, false)] {
            s.store.prefs.dark = dark;
            let mut view = Canvas::new(w, h, 1.);
            s.draw(&mut view);
            view.png(&p.join(format!("Reunion-sources-{w}.png")))?;
        }
        let ctrl = Arc::new(capture::Control::default());
        ctrl.started.store(true, Relaxed);
        s.rec = Some(ctrl);
        s.busy = true;
        s.status = "Capture en cours".into();
        for (page, name) in [
            (Page::Document, "Reunion-direct"),
            (Page::Record, "Capture-direct"),
        ] {
            s.page = page;
            let mut canvas = Canvas::new(930, 650, 1.);
            s.draw(&mut canvas);
            canvas.png(&p.join(format!("{name}.png")))?;
        }
        s.rec = None;
        s.busy = false;
        s.status.clear();
        s.store.prefs.dark = true;
        s.page = Page::Home;
        s.tab = 5;
        let mut detail = Canvas::new(1307, 841, 1.);
        s.draw(&mut detail);
        detail.png(&p.join("Fiche-media.png"))?;
        s.page = Page::Record;
        let mut capture = Canvas::new(1307, 920, 1.);
        s.draw(&mut capture);
        capture.png(&p.join("Historique-captures.png"))?;
        s.page = Page::Document;
        s.busy = true;
        s.status = "Transcription en cours…".into();
        let mut busy = Canvas::new(1307, 841, 1.);
        s.draw(&mut busy);
        busy.png(&p.join("Reunion-traitement.png"))?;
        s.busy = false;
        s.status.clear();
        s.store.prefs.dark = false;
        s.page = Page::Pages;
        let mut notes = Canvas::new(1150, 750, 1.);
        s.draw(&mut notes);
        notes.png(&p.join("Gestion-notes.png"))?;
        s.store.prefs.dark = true;
        for (page, name) in [
            (Page::Pages, "Notes-actions"),
            (Page::Settings, "Mix-Maroc"),
        ] {
            s.page = page;
            s.store.prefs.speech = "ma".into();
            let mut canvas = Canvas::new(930, 650, 1.);
            s.draw(&mut canvas);
            canvas.png(&p.join(format!("{name}.png")))?;
        }
        s.planner = Planner::List;
        s.task_filter = 0;
        s.detail = None;
        s.store.personal.add_task("Préparer le suivi", "", "")?;
        for (page, name) in [
            (Page::Tasks, "Lot-taches"),
            (Page::Pages, "Lot-notes"),
            (Page::Home, "Lot-reunions"),
        ] {
            s.page = page;
            s.act("bulk:all")?;
            let mut canvas = Canvas::new(930, 650, 1.);
            s.draw(&mut canvas);
            canvas.png(&p.join(format!("{name}.png")))?;
            s.picked.clear();
        }
        s.page = Page::Trash;
        for p in &mut s.store.pages {
            p.trashed = true;
        }
        for (dark, width) in [(true, 930), (false, 1300)] {
            s.store.prefs.dark = dark;
            let mut c = Canvas::new(width, 650, 1.);
            s.draw(&mut c);
            c.png(&p.join(format!("Corbeille-{width}.png")))?;
            if dark {
                s.act("bulk:pick:0:0")?;
                let mut pick = Canvas::new(width, 650, 1.);
                s.draw(&mut pick);
                pick.png(&p.join("Lot-corbeille.png"))?;
                s.picked.clear();
            }
        }
        s.store.prefs.dark = false;
        s.store = Store::empty_library();
        s.doc = s.store.session_page();
        s.select(0);
        for page in [
            Page::Dashboard,
            Page::Home,
            Page::Tasks,
            Page::Export,
            Page::Edit,
            Page::Record,
        ] {
            s.page = page;
            let mut c = Canvas::new(930, 610, 1.);
            s.draw(&mut c);
            if page == Page::Dashboard {
                c.png(&p.join("Accueil-vide.png"))?;
            }
            if page == Page::Home {
                c.png(&p.join("Vide.png"))?;
            }
        }
        return Ok(());
    }
    if !isolated {
        platform::voice::heal();
    }
    host::run(s)
}
fn note(tx: &Sender<Event>, s: &str) {
    let _ = tx.send(Event::Note(s.into()));
}
impl Studio {
    fn m(&self) -> &Meeting {
        static EMPTY: std::sync::LazyLock<Meeting> = std::sync::LazyLock::new(Meeting::default);
        self.store.meetings.get(self.index).unwrap_or(&EMPTY)
    }
    fn has_list(&self) -> bool {
        self.page == Page::Home
    }
    fn save(&self) -> Result<()> {
        self.store.save(&self.root)
    }
    fn select(&mut self, n: usize) {
        if !self.main.is_null() {
            unsafe {
                KillTimer(self.main, 2);
            }
        }
        self.deck = Default::default();
        self.index = n;
        self.tab = 0;
        self.clip = 0;
        self.scroll = 0;
        self.history.clear();
        self.redo.clear();
        self.total = 0.;
        self.peaks.clear()
    }
    fn add(&mut self, title: &str, txt: &str, media: Option<PathBuf>) -> Result<()> {
        self.add_to_page(title, txt, media, None)
    }
    fn add_to_page(
        &mut self,
        title: &str,
        txt: &str,
        media: Option<PathBuf>,
        page: Option<usize>,
    ) -> Result<()> {
        self.store.meetings.insert(
            0,
            Meeting {
                uuid: uid(),
                id: uid(),
                date: Local::now().format("%Y-%m-%d").to_string(),
                title: title.to_owned(),
                transcript: txt.into(),
                media,
                clips: edit::clips(txt),
                ..Default::default()
            },
        );
        if let Some(doc) = page.and_then(|i| self.store.pages.get_mut(i)) {
            doc.meetings.push(self.store.meetings[0].id.clone());
            doc.touch();
        }
        self.detail = None;
        self.select(0);
        self.page = Page::Home;
        self.media_filter = 0;
        self.list_scroll = 0;
        self.query.clear();
        self.save()
    }
    fn timeline(&mut self) {
        self.ff = engines::local_ffmpeg();
        if let Some(path) = self.m().media.clone() {
            self.total = edit::duration(&path, self.ff.as_deref()).unwrap_or_default();
            self.peaks = edit::peaks(&path, self.ff.as_deref()).unwrap_or_default();
        }
    }
}

#[cfg(test)]
mod integration {
    use super::*;
    #[test]
    fn local_storage_and_office() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().join("Rust");
        let mut store = Store::load(&root)?;
        store.meetings[0].demo = false;
        store.prefs.owner = "سميرة".into();
        store
            .personal
            .add_task("Validation externe", "Sara", "2030-10-05")?;
        store.prefs.dark = true;
        store.save(&root)?;
        let loaded = Store::load(&root)?;
        assert_eq!(loaded.prefs.owner, "سميرة");
        assert!(loaded.prefs.dark);
        assert_eq!(loaded.personal.manual.len(), 1);
        let csv = root.join("tasks.csv");
        data::export(&loaded, 0, &csv, "csv")?;
        assert!(fs::read_to_string(csv)?.contains("Validation externe"));
        for (ext, entry) in [
            ("xlsx", "xl/worksheets/sheet1.xml"),
            ("docx", "word/document.xml"),
        ] {
            let dest = root.join(format!("brief.{ext}"));
            data::export(&loaded, 0, &dest, ext)?;
            let mut archive = zip::ZipArchive::new(fs::File::open(dest)?)?;
            assert!(archive.by_name(entry)?.size() > 100);
        }
        Ok(())
    }
    #[test]
    fn previous_data_kept() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let old = dir.path().join("reunions.json");
        let json = r#"{"meetings":[{"id":"a","title":"Test","date":"2026-12-14","transcript":"غدا مع 10"}]}"#;
        fs::write(&old, json)?;
        let loaded = Store::load(&dir.path().join("Rust"))?;
        assert_eq!(loaded.meetings[0].transcript, "غدا مع 10");
        assert_eq!(fs::read_to_string(old)?, json);
        Ok(())
    }
    #[test]
    fn wav_edit_srt_sync() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let original = dir.path().join("original.wav");
        let out = dir.path().join("cut.wav");
        let sub = dir.path().join("cut.srt");
        let mut wav = b"RIFF".to_vec();
        wav.extend(96036u32.to_le_bytes());
        wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
        wav.extend(16000u32.to_le_bytes());
        wav.extend(32000u32.to_le_bytes());
        wav.extend(b"\x02\0\x10\0data");
        wav.extend(96000u32.to_le_bytes());
        wav.resize(96044, 0);
        fs::write(&original, &wav)?;
        let clips = ["اليوم", "supprimer", "Tomorrow"]
            .iter()
            .enumerate()
            .map(|(i, t)| edit::Clip {
                start: i as f64,
                text: t.to_string(),
                drop: i == 1,
            })
            .collect::<Vec<_>>();
        for dest in [&out, &sub] {
            edit::export(&original, dest, &clips, None, false)?;
        }
        assert_eq!(fs::read(&original)?, wav);
        assert!((edit::duration(&out, None)? - 2.).abs() < 0.001);
        let srt = fs::read_to_string(sub)?;
        assert!(
            srt.contains("00:00:01,000 --> 00:00:02,000")
                && srt.contains("Tomorrow")
                && !srt.contains("supprimer"),
            "{srt}"
        );
        Ok(())
    }
}
#[test]
fn hidden_native_windows() {
    run().unwrap();
}
