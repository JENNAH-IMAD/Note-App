//! Test-only robot: opens every page, clicks every control it can see, redraws after
//! each click and writes a report. It runs on the isolated test library.
use super::*;
use std::{
    collections::HashSet,
    fmt::Write as _,
    panic::{catch_unwind, AssertUnwindSafe},
};

/// Commands the robot never sends: they record the microphone or the screen, play
/// sound, start network jobs or downloads, touch the clipboard or leave the app.
const SKIPPED: &[&str] = &[
    "mobile",
    "caption",
    "exit",
    "return-studio",
    "voice",
    "mini",
    "more",
    "open",
    "hide-mini",
    "mini-settings",
    "record",
    "doc-record",
    "snap",
    "diagnose",
    "backup",
    "recover",
    "clean",
    "orphans",
    "enqueue",
    "transcribe",
    "analyze",
    "prepare",
    "ff",
    "ask",
    "ask-session",
    "questions",
    "media-open",
    "deck",
    "jump-slot",
    "play",
    "listen",
    "full",
    "seek",
    "clip",
    "mail",
    "copy",
    "paste",
    "import",
    "guide",
    "tray",
    "view-image",
    "original",
    "evidence",
];

fn skipped(id: &str) -> bool {
    let cmd = id.split(':').next().unwrap_or(id);
    SKIPPED.contains(&cmd)
        || matches!(id, "session:record" | "session:share")
        || id.starts_with("bulk:")
}

/// Pages the robot visits, with the command that opens each one.
const PAGES: &[(&str, &str)] = &[
    ("Accueil", "page:dashboard"),
    ("Réunions", "page:all"),
    ("Enregistrer", "page:rec"),
    ("Mes notes", "pages"),
    ("Mes tâches", "page:tasks"),
    ("Kanban", "kanban"),
    ("Mon horaire", "planner:agenda"),
    ("Calendrier", "planner:calendar"),
    ("Notes de tâches", "planner:notes"),
    ("À valider", "planner:review"),
    ("Mémoire IA", "page:memory"),
    ("Montage", "page:edit"),
    ("Exports", "page:export"),
    ("Corbeille", "trash"),
    ("Paramètres", "page:prefs"),
    ("Recherche", "search"),
    ("Urgentes", "page:urgent"),
    ("Nouvelle note", "blank"),
    ("Nouvelle réunion", "session:new"),
];

fn ids(s: &mut Studio, w: i32, h: i32) -> Vec<Hit> {
    let mut c = Canvas::new(w, h, 1.);
    s.draw(&mut c);
    std::mem::take(&mut c.hits)
}

/// Returns the report and the number of crashes.
pub(super) fn every_button(s: &mut Studio) -> (String, usize) {
    let mut report = String::new();
    let (mut sent, mut refused, mut crashes, mut overlaps) = (0, 0, 0, 0);
    let mut seen = HashSet::new();
    let theme = s.store.prefs.dark;
    for &(name, open) in PAGES {
        for (w, h, dark) in [(930, 610, false), (1315, 851, true)] {
            s.store.prefs.dark = dark;
            let _ = s.act("escape");
            if let Err(e) = s.act(open) {
                let _ = writeln!(report, "[{name}] ouverture impossible : {e:#}");
                refused += 1;
                continue;
            }
            let hits = ids(s, w, h);
            // Two different controls under the same point: one of them is unreachable.
            for a in &hits {
                let (x, y) = (a.r[0] + a.r[2] / 2, a.r[1] + a.r[3] / 2);
                if let Some(b) = hits.iter().find(|b| b.id != a.id && b.has(x, y)) {
                    if seen.insert(format!("overlap:{}:{}", a.id, b.id)) {
                        overlaps += 1;
                        let _ = writeln!(
                            report,
                            "[{name} {w}×{h}] chevauchement : « {} » sous « {} »",
                            a.id, b.id
                        );
                    }
                }
            }
            let side = s.side_width;
            let mut done = HashSet::new();
            for hit in hits {
                let id = hit.id.clone();
                // Sidebar and title bar are the same on every page: click them once.
                let chrome = hit.r[0] + hit.r[2] <= side || hit.r[1] + hit.r[3] <= 70;
                if skipped(&id)
                    || !done.insert(id.clone())
                    || (chrome && !seen.insert(format!("chrome:{id}")))
                {
                    continue;
                }
                let _ = s.act("escape");
                let _ = s.act(open);
                let (compact, expanded) = (s.compact, s.expanded);
                match catch_unwind(AssertUnwindSafe(|| s.act(&id))) {
                    Ok(Ok(())) => sent += 1,
                    Ok(Err(e)) => {
                        refused += 1;
                        let _ = writeln!(report, "[{name} {w}×{h}] « {id} » refusé : {e:#}");
                    }
                    Err(_) => {
                        crashes += 1;
                        let _ = writeln!(report, "[{name} {w}×{h}] « {id} » PLANTE");
                    }
                }
                let drawn = catch_unwind(AssertUnwindSafe(|| {
                    let mut c = Canvas::new(w, h, 1.);
                    s.draw(&mut c);
                    let mut mini = Canvas::new(390, 276, 1.);
                    s.draw_mini(&mut mini);
                }));
                if drawn.is_err() {
                    crashes += 1;
                    let _ = writeln!(report, "[{name} {w}×{h}] l’affichage PLANTE après « {id} »");
                }
                // Undo what would leak into the next click.
                if s.busy && s.rec.is_none() {
                    let _ = s.act("cancel");
                    s.busy = false;
                }
                s.store.prefs.dark = dark;
                (s.compact, s.expanded) = (compact, expanded);
            }
        }
    }
    s.store.prefs.dark = theme;
    let summary = format!(
        "{sent} clics traités, {refused} refusés, {crashes} plantages, {overlaps} chevauchements\n"
    );
    (summary + &report, crashes)
}
