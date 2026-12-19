//! The Assistant page: a free conversation with the local model, written or spoken.
use super::*;
use crate::services::chat::{self, Action, Turn};
use std::time::Duration;

/// The conversation of the session. It stays on this PC, in memory.
#[derive(Default)]
pub(crate) struct Talk {
    pub turns: Vec<Turn>,
    pub draft: String,
    /// The answer being written by the model.
    pub live: String,
    pub busy: bool,
    pub cancel: Arc<AtomicBool>,
    /// Answers are read aloud.
    pub speak: bool,
    /// The microphone of the chat, while the user speaks.
    pub mic: Option<Arc<capture::Control>>,
    pub heard_at: Option<Instant>,
    /// Whisper is reading what was said.
    pub hearing: bool,
    /// This answer was asked by voice (« Appel Studio, … »): it is spoken.
    pub spoken_once: bool,
    pub error: String,
}

pub(crate) enum TalkEvent {
    Delta(String),
    Done(Result<chat::Reply>),
    Heard(Result<String>),
}

impl Studio {
    fn talk_context(&self) -> chat::Context {
        let personal = &self.store.personal;
        let tasks = self
            .store
            .meetings
            .iter()
            .chain([personal])
            .filter(|m| !m.demo)
            .flat_map(|m| {
                m.actions()
                    .filter(|a| status(m, a) != "Terminé")
                    .map(move |a| {
                        let due = a
                            .due
                            .as_deref()
                            .map(|d| format!(" (échéance {d})"))
                            .unwrap_or_default();
                        let from = if std::ptr::eq(m, personal) {
                            String::new()
                        } else {
                            format!(" · réunion {}", m.title)
                        };
                        format!("{}{due}{from}", a.title)
                    })
            })
            .take(40)
            .collect();
        let mut recent: Vec<_> = self.store.meetings.iter().filter(|m| !m.demo).collect();
        recent.sort_by(|a, b| b.date.cmp(&a.date));
        let meetings = recent
            .into_iter()
            .take(15)
            .map(|m| {
                let summary = m
                    .brief
                    .as_ref()
                    .map(|b| b.summary.chars().take(240).collect::<String>())
                    .unwrap_or_default();
                format!("{} · {} · {}", m.date, m.title, summary)
            })
            .collect();
        chat::Context {
            today: Local::now().format("%A %Y-%m-%d").to_string(),
            owner: self.store.prefs.owner.clone(),
            tasks,
            meetings,
            recording: self.rec.is_some(),
        }
    }

    /// Sends a message to the assistant. Spoken messages get a spoken answer.
    pub(crate) fn talk_send(&mut self, text: String, spoken: bool) -> Result<()> {
        let text = text.trim().to_owned();
        if text.is_empty() {
            return Ok(());
        }
        ensure!(!self.talk.busy, "Attends la fin de la réponse en cours.");
        self.talk.turns.push(Turn {
            role: "user".into(),
            text,
        });
        self.talk.draft.clear();
        self.talk.live.clear();
        self.talk.error.clear();
        self.talk.busy = true;
        self.talk.spoken_once = spoken;
        self.talk.cancel = Arc::default();
        self.scroll = i32::MAX / 2;
        let history = self.talk.turns.clone();
        let ctx = self.talk_context();
        let store = self.store.clone();
        let cancel = self.talk.cancel.clone();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let send = |e: TalkEvent| {
                let _ = tx.send(Event::Talk(e));
            };
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                // The model is started once, like for the meeting reports.
                engines::ensure_ollama(&mut |_| {}, &cancel)?;
                let mut search = |q: &str| data::sources(&store, q);
                let mut delta = |piece: &str| send(TalkEvent::Delta(piece.to_owned()));
                chat::converse(&history, &ctx, &mut search, &mut delta, &cancel)
            }))
            .unwrap_or_else(|_| Err(anyhow::anyhow!("Réponse interrompue")));
            send(TalkEvent::Done(result));
        });
        Ok(())
    }

    pub(crate) fn talk_event(&mut self, e: TalkEvent) {
        match e {
            TalkEvent::Delta(piece) if piece == "\u{0}" => self.talk.live.clear(),
            TalkEvent::Delta(piece) => {
                self.talk.live.push_str(&piece);
                if self.page == Page::Chat {
                    self.scroll = i32::MAX / 2;
                }
            }
            TalkEvent::Done(result) => {
                self.talk.busy = false;
                self.talk.live.clear();
                match result {
                    Ok(reply) => {
                        if self.talk.speak || std::mem::take(&mut self.talk.spoken_once) {
                            crate::platform::voice::speak(&reply.text);
                        }
                        if self.page != Page::Chat || self.main.is_null() {
                            self.notify(reply.text.chars().take(90).collect::<String>(), 1);
                        }
                        self.talk.turns.push(Turn {
                            role: "assistant".into(),
                            text: reply.text,
                        });
                        for action in reply.actions {
                            if let Err(err) = self.talk_action(action) {
                                self.talk.error = format!("{err:#}");
                            }
                        }
                    }
                    Err(err) => {
                        let text = format!("{err:#}");
                        if !text.contains("interrompue") {
                            self.talk.error = text.clone();
                            if self.page != Page::Chat {
                                self.notify(text, 2);
                            }
                        }
                    }
                }
                if self.page == Page::Chat {
                    self.scroll = i32::MAX / 2;
                }
            }
            TalkEvent::Heard(result) => {
                self.talk.hearing = false;
                match result {
                    Ok(text) => {
                        if let Err(err) = self.talk_send(text, true) {
                            self.talk.error = format!("{err:#}");
                        }
                    }
                    Err(err) => self.talk.error = format!("{err:#}"),
                }
            }
        }
    }

    /// What the model asked for. Removing a recording still asks the user.
    fn talk_action(&mut self, action: Action) -> Result<()> {
        match action {
            Action::Order(code) => self.voice_order(&code),
            Action::Task { title, due } => {
                self.store
                    .personal
                    .add_task(&title, "", due.as_deref().unwrap_or(""))?;
                self.save()
            }
            Action::Note(text) => {
                let i = self.store.new_page(None);
                let page = &mut self.store.pages[i];
                page.title = Local::now()
                    .format("Note de l’assistant du %d/%m à %Hh%M")
                    .to_string();
                page.blocks = vec![Block {
                    text,
                    ..Default::default()
                }];
                page.touch();
                self.save()
            }
        }
    }

    pub(crate) fn talk_stop(&mut self) {
        self.talk.cancel.store(true, Relaxed);
    }

    pub(crate) fn talk_clear(&mut self) {
        self.talk_stop();
        self.talk.turns.clear();
        self.talk.live.clear();
        self.talk.error.clear();
        self.talk.busy = false;
        self.scroll = 0;
    }

    /// The microphone button: speak, then silence sends the message.
    pub(crate) fn talk_mic(&mut self) -> Result<()> {
        if let Some(ctrl) = self.talk.mic.take() {
            ctrl.stop.store(true, Relaxed);
            self.talk.hearing = true;
            return Ok(());
        }
        ensure!(
            !self.talk.busy && !self.talk.hearing,
            "Attends la fin de la réponse en cours."
        );
        ensure!(
            self.rec.is_none(),
            "Le micro est déjà pris par la réunion en cours."
        );
        ensure!(
            engines::local_audio().is_some(),
            "Installe d’abord Whisper dans Réglages → Moteurs."
        );
        let ctrl: Arc<capture::Control> = Arc::default();
        self.talk.mic = Some(ctrl.clone());
        self.talk.heard_at = Some(Instant::now());
        self.talk.error.clear();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let dir = std::env::temp_dir().join(format!("appel-chat-{}", stamp()));
            let clip = dir.join("message.wav");
            let result = (|| {
                fs::create_dir_all(&dir)?;
                let watch = ctrl.clone();
                // Stops after a pause once something was said, or after a minute.
                let guard = thread::spawn(move || {
                    let start = Instant::now();
                    let (mut spoke, mut quiet) = (false, Instant::now());
                    while !watch.stop.load(Relaxed) {
                        thread::sleep(Duration::from_millis(100));
                        let loud = watch.level.load(Relaxed) > 30;
                        if loud {
                            spoke = true;
                            quiet = Instant::now();
                        }
                        let silent_for = quiet.elapsed();
                        if (spoke && silent_for > Duration::from_millis(1400))
                            || (!spoke && start.elapsed() > Duration::from_secs(8))
                            || start.elapsed() > Duration::from_secs(60)
                        {
                            watch.stop.store(true, Relaxed);
                        }
                    }
                });
                capture::record(&clip, true, false, &ctrl)?;
                let _ = guard.join();
                crate::platform::voice::hear_message(&clip)
            })();
            let _ = fs::remove_dir_all(&dir);
            let _ = tx.send(Event::Talk(TalkEvent::Heard(result)));
        });
        Ok(())
    }

    /// The listener stopped the recording: Whisper now reads it.
    pub(crate) fn talk_tick(&mut self) {
        if self.talk.mic.as_ref().is_some_and(|c| c.stop.load(Relaxed)) {
            self.talk.mic = None;
            self.talk.hearing = true;
        }
    }
}
