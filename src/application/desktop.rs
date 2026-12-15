use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum View {
    Page(Page),
    Document(usize),
    Tasks(Planner),
}
impl View {
    pub fn info(self, s: &Studio) -> (&'static str, &str) {
        match self {
            Self::Document(i) if s.store.depth(i).is_some() => ("file", s.store.pages[i].name()),
            Self::Document(_) => ("trash", "Corbeille"),
            Self::Tasks(Planner::Calendar) => ("calendar", "Calendrier"),
            Self::Tasks(Planner::Agenda) => ("calendar", "Mon horaire"),
            Self::Tasks(_) => ("tasks", "Mes tâches"),
            Self::Page(page) => match page {
                Page::Home => ("audio", "Réunions"),
                Page::Search => ("search", "Rechercher"),
                Page::Settings => ("prefs", "Paramètres"),
                Page::Record => ("rec", "Enregistrer"),
                Page::Pages => ("book", "Bibliothèque"),
                Page::Memory => ("chat", "Mémoire IA"),
                Page::Trash => ("trash", "Corbeille"),
                Page::Edit => ("edit", "Montage"),
                Page::Export => ("export", "Exports"),
                _ => ("dashboard", "Accueil"),
            },
        }
    }
}
pub(crate) struct Tab {
    pub view: View,
    pub back: Vec<View>,
    pub forward: Vec<View>,
}
impl Tab {
    fn new(view: View) -> Self {
        Self {
            view,
            back: vec![],
            forward: vec![],
        }
    }
}
pub(crate) struct Workspace {
    pub tabs: Vec<Tab>,
    pub active: usize,
}
impl Default for Workspace {
    fn default() -> Self {
        Self {
            tabs: vec![
                Tab::new(View::Tasks(Planner::List)),
                Tab::new(View::Page(Page::Dashboard)),
            ],
            active: 1,
        }
    }
}
impl Studio {
    pub(crate) fn in_session(&self) -> bool {
        self.page == Page::Document
            && self
                .store
                .pages
                .get(self.doc)
                .is_some_and(|p| p.session.is_some())
    }
    pub(crate) fn view(&self) -> View {
        match self.page {
            Page::Document => View::Document(self.doc),
            Page::Tasks => View::Tasks(self.planner),
            other => View::Page(other),
        }
    }
    pub(crate) fn track_view(&mut self) {
        let view = self.view();
        let tab = &mut self.desktop.tabs[self.desktop.active];
        if tab.view != view {
            if tab.back.len() >= 64 {
                tab.back.remove(0);
            }
            tab.back.push(tab.view);
            tab.forward.clear();
            tab.view = view;
            self.transcript_view = false;
            self.expanded_note = false;
        }
    }
    pub(super) fn workspace_command(&mut self, param: &str) -> Result<()> {
        self.track_view();
        let (action, arg) = param.split_once(':').unwrap_or((param, ""));
        let d = &mut self.desktop;
        let current = d.active;
        match action {
            "open" | "close" => {
                let i: usize = arg.parse()?;
                ensure!(i < d.tabs.len(), "Onglet introuvable");
                if action == "close" {
                    if d.tabs.len() == 1 {
                        d.tabs[0] = Tab::new(View::Page(Page::Dashboard));
                    } else {
                        d.tabs.remove(i);
                        d.active = if current > i {
                            current - 1
                        } else {
                            current.min(d.tabs.len() - 1)
                        };
                    }
                } else {
                    d.active = i;
                }
            }
            "next" => d.active = (current + 1) % d.tabs.len(),
            "plus" => {
                d.tabs.push(Tab::new(View::Page(Page::Dashboard)));
                d.active = d.tabs.len() - 1;
            }
            "back" | "forward" => {
                let tab = &mut d.tabs[current];
                let (from, to) = if action == "back" {
                    (&mut tab.back, &mut tab.forward)
                } else {
                    (&mut tab.forward, &mut tab.back)
                };
                let Some(view) = from.pop() else {
                    return Ok(());
                };
                to.push(tab.view);
                tab.view = view;
            }
            _ => return Ok(()),
        }
        let dest = d.tabs[d.active].view;
        self.scroll = 0;
        self.list_scroll = 0;
        self.detail = None;
        self.transcript_view = false;
        self.expanded_note = false;
        self.pending_edit = None;
        self.page = match dest {
            View::Document(i) if self.store.depth(i).is_some() => {
                self.doc = i;
                Page::Document
            }
            View::Document(_) => Page::Trash,
            View::Tasks(mode) => {
                self.planner = mode;
                self.task_filter = 0;
                Page::Tasks
            }
            View::Page(page) => page,
        };
        if self.page == Page::Edit {
            self.timeline();
        }
        Ok(())
    }

    pub(crate) fn session_text(&self) -> &str {
        if self.record_doc == Some(self.doc)
            || (self.processing_doc == Some(self.doc) && !self.live.is_empty())
        {
            return &self.live;
        }
        self.store.pages[self.doc]
            .meetings
            .last()
            .and_then(|id| self.store.meetings.iter().find(|m| m.id == *id))
            .map_or("", |m| m.transcript.as_str())
    }

    pub(crate) fn session_sources(&self, query: &str) -> Result<String> {
        let page = &self.store.pages[self.doc];
        let room = page
            .session
            .as_ref()
            .context("Ouvre une note de réunion.")?;
        let title = if room.name.trim().is_empty() {
            page.name()
        } else {
            &room.name
        };
        let scope = Store {
            meetings: [
                ("Notes", room.notes.as_str()),
                ("Transcription", self.session_text()),
            ]
            .into_iter()
            .map(|(section, text)| Meeting {
                date: room.when.date().to_string(),
                title: format!("{title} · {section}"),
                transcript: text.to_owned(),
                ..Default::default()
            })
            .collect(),
            ..Default::default()
        };
        let result = data::sources(&scope, query);
        Ok(if result.is_empty() {
            data::sources(&scope, "")
        } else {
            result
        })
    }

    pub(super) fn session_command(&mut self, cmd: &str) -> Result<()> {
        let h = self.main;
        match cmd {
            "new" => {
                self.doc = self.store.session_page();
                self.page = Page::Document;
                self.detail = None;
                self.scroll = 0;
                self.side_scroll = 0;
                self.save()?;
            }
            "ask" => {
                ensure!(!self.busy, "Attends la fin du traitement en cours.");
                self.act("ask-session")?;
            }
            "notes" | "transcript" => {
                self.transcript_view = cmd == "transcript";
                self.scroll = 0;
            }
            "expand" => {
                self.expanded_note = !self.expanded_note;
                self.scroll = 0;
            }
            "setup" => {
                let labels = [
                    "Microphone",
                    "Son du PC",
                    "Vidéo de l’écran",
                    "Tester les sources",
                    "Ouvrir les réglages de capture",
                ];
                let items: Vec<_> = labels
                    .iter()
                    .enumerate()
                    .map(|(i, name)| {
                        if let Some(on) = [self.mic, self.pc, self.video].get(i) {
                            format!("{name} · {}", if *on { "Activé" } else { "Désactivé" })
                        } else {
                            name.to_string()
                        }
                    })
                    .collect();
                if let Some(i) = host::choose(h, &items, None) {
                    self.act(["mic", "pc", "video", "diagnose", "page:rec"][i])?;
                }
            }
            "language" => {
                let codes = ["auto", "fr", "ary", "ar", "en"];
                if let Some(i) = host::choose(
                    h,
                    &["Auto · mixte", "Français", "Darija", "العربية", "English"],
                    codes.iter().position(|v| *v == self.store.prefs.speech),
                ) {
                    self.act(&format!("speech:{}", codes[i]))?;
                }
            }
            "copy" | "share" | "clip" => {
                let d = &self.store.pages[self.doc];
                let mut text = if let Some(room) = &d.session {
                    if self.transcript_view {
                        self.session_text().to_owned()
                    } else {
                        room.notes.clone()
                    }
                } else {
                    d.blocks
                        .iter()
                        .map(|b| b.text.as_str())
                        .collect::<Vec<_>>()
                        .join("\n")
                };
                if cmd == "share" {
                    let Some(choice) = host::choose(
                        h,
                        &["Copier le contenu", "Copier le titre et le contenu"],
                        None,
                    ) else {
                        return Ok(());
                    };
                    if choice == 1 {
                        text = format!("{}\n\n{text}", d.name());
                    }
                }
                ensure!(!text.trim().is_empty(), "Aucun texte à copier.");
                host::copy(h, &text)?;
                self.status = "Copié dans le presse-papiers".into();
            }
            "body" => self.pending_edit = Some("session:body".into()),
            "record" => {
                if self.rec.is_some() {
                    self.record(false)?;
                } else {
                    self.record(true)?;
                }
            }
            "archive-view" => {
                let d = &self.store.pages[self.doc];
                let links: Vec<_> = d
                    .meetings
                    .iter()
                    .rev()
                    .filter_map(|id| self.store.meetings.iter().position(|m| m.id == *id))
                    .collect();
                if let Some(i) = host::choose(
                    h,
                    &links
                        .iter()
                        .map(|&i| self.store.meetings[i].title.as_str())
                        .collect::<Vec<_>>(),
                    None,
                ) {
                    self.act(&format!("select:{}", links[i]))?;
                }
            }
            _ => {
                let page = &mut self.store.pages[self.doc];
                let room = page.session.as_mut().context("Ouvre une note de réunion")?;
                match cmd {
                    "outline" => {
                        if !room.notes.trim().is_empty() {
                            room.notes.push_str("\n\n");
                        }
                        room.notes.push_str(
                            "Ordre du jour\n\nPoints abordés\n\nDécisions\n\nProchaines étapes\n",
                        );
                        self.transcript_view = false;
                        self.pending_edit = Some("session:body".into());
                    }
                    "date" | "date:icon" | "hour" => {
                        if let Some(value) = host::input(
                            h,
                            "Date de réunion · AAAA-MM-JJ HH:MM",
                            &room.when.format("%Y-%m-%d %H:%M").to_string(),
                            false,
                        ) {
                            room.when = parse_time(&value)?;
                        }
                    }
                    "name" | "people" => {
                        let (title, target) = if cmd == "people" {
                            (
                                "Participants · noms séparés par des virgules",
                                &mut room.participants,
                            )
                        } else {
                            ("Nom de la réunion", &mut room.name)
                        };
                        if let Some(text) = host::input(h, title, target, false) {
                            *target = text.trim().into();
                        }
                    }
                    _ => return Ok(()),
                }
                page.touch();
                self.save()?;
            }
        }
        Ok(())
    }
}
