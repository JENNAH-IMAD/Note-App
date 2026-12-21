use super::*;
impl Studio {
    pub(super) fn show_exchange(&mut self, e: Exchange) {
        self.query = e.question;
        self.answer = e.answer;
        self.passages = e.passages;
        self.page = Page::Memory;
        self.scroll = 0;
    }
    pub(crate) fn job(
        &mut self,
        f: impl FnOnce(Sender<Event>, Arc<AtomicBool>) -> Result<Done> + Send + 'static,
    ) {
        self.status = "Traitement en cours…".into();
        self.busy = true;
        self.job_index = self.index;
        self.cancel = Arc::default();
        let flag = self.cancel.clone();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let res =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(tx.clone(), flag)))
                    .unwrap_or_else(|_| Err(anyhow::anyhow!("Traitement interrompu")));
            let _ = tx.send(Event::Done(res));
        });
    }
    pub(crate) fn analyze(&mut self) {
        let m = self.m().clone();
        let p = self.store.prefs.clone();
        self.job(move |tx, c| {
            let t = if m.clips.is_empty() {
                m.transcript
            } else {
                edit::text(&m.clips)
            };
            ensure!(!t.trim().is_empty(), "Transcris d’abord le média.");
            ensure!(
                t.split_whitespace()
                    .filter(|w| !w.starts_with('[')
                        && w.chars().any(char::is_alphabetic)
                        && !["Moi", "Interlocuteurs"].contains(w))
                    .count()
                    >= p.minimum,
                "Enregistrement trop court pour un compte rendu. Texte conservé."
            );
            if let Some(b) = ai::isolated_promo(&t, &p.lang) {
                return Ok(Done::Brief(b));
            }
            engines::ensure_ollama(&mut |s| note(&tx, s), &c)?;
            Ok(Done::Brief(ai::analyze(
                &t,
                &m.title,
                &m.date,
                &p.lang,
                &p.owner,
                &p.context,
                &mut |s| note(&tx, s),
                &c,
            )?))
        })
    }
    pub(crate) fn transcribe(&mut self, path: PathBuf, chain: bool) {
        self.transcribe_with(path, chain, speech::optional::Engine::Whisper);
    }

    pub(super) fn transcribe_with(
        &mut self,
        path: PathBuf,
        chain: bool,
        engine: speech::optional::Engine,
    ) {
        let p = self.store.prefs.clone();
        let mut tracks: Vec<_> = self
            .m()
            .items
            .iter()
            .filter(|v| v.kind == "piste")
            .filter_map(|v| v.file.clone().map(|f| (f, v.speaker.clone())))
            .collect();
        if tracks.is_empty() {
            tracks.push((path, String::new()));
        }
        self.store.meetings[self.index].state = "Transcription".into();
        self.live.clear();
        self.page = Page::Home;
        self.tab = 1;
        self.job(move |tx, c| {
            let mut report = |s: &str| note(&tx, s);
            let (whisper, ff) = if engine == speech::optional::Engine::Whisper {
                let (exe, model, ff) = engines::ensure_audio(&mut report, &c)?;
                (Some((exe, model)), ff)
            } else {
                (None, engines::ensure_ffmpeg(&mut report, &c)?)
            };
            let mut rows = Vec::new();
            for (path, speaker) in tracks {
                note(&tx, engine.label());
                let result = if let Some((exe, model)) = &whisper {
                    speech::transcribe(
                        &path,
                        exe,
                        model,
                        &ff,
                        &p.speech,
                        &p.glossary,
                        p.mode == "quality",
                        &mut |i, n, s| {
                            let label = if speaker.is_empty() {
                                "Transcription"
                            } else {
                                &speaker
                            };
                            note(&tx, &format!("{label} · {i} / {n}"));
                            if !s.is_empty() {
                                let _ = tx.send(Event::Partial(if speaker.is_empty() {
                                    s.into()
                                } else {
                                    format!("{speaker} · {s}")
                                }));
                            }
                        },
                        &c,
                    )
                } else {
                    speech::optional::transcribe(engine, &path, &ff, &p.speech, &p.glossary, &c)
                };
                match result {
                    Ok(mut parts) => {
                        // Darija in Latin letters: rules at once, then the local model.
                        if crate::services::arabizi::applies(&p.speech, &p.darija_script) {
                            let lines: Vec<String> = parts.iter().map(|v| v.text.clone()).collect();
                            if engines::available().1 {
                                let _ = engines::ensure_ollama(&mut |_| {}, &c);
                            }
                            let latin =
                                crate::services::arabizi::rewrite(&lines, &c, &mut |i, n| {
                                    note(&tx, &format!("Darija en lettres latines · {i} / {n}"))
                                });
                            for (part, text) in parts.iter_mut().zip(latin) {
                                part.text = text;
                            }
                        }
                        for part in &mut parts {
                            part.speaker.clone_from(&speaker);
                        }
                        rows.extend(parts);
                    }
                    Err(e) if e.to_string().starts_with("Aucune parole") => {}
                    Err(e) => return Err(e),
                }
            }
            ensure!(!rows.is_empty(), "Aucune parole détectée.");
            rows.sort_by_key(|v| v.start);
            Ok(Done::Text(rows, chain))
        });
    }
    pub(crate) fn finish(&mut self, res: Result<Done>) -> Result<()> {
        self.picked.clear();
        self.busy = false;
        self.rec = None;
        let recorded_for = self.record_doc.take();
        self.playing = false;
        self.ff = engines::local_ffmpeg();
        self.installed = engines::available();
        let i = self.job_index;
        let session = recorded_for.or(self.processing_doc).filter(|&id| {
            self.store
                .pages
                .get(id)
                .is_some_and(|p| p.session.is_some())
        });
        let stay = session == Some(self.doc) && self.page == Page::Document;
        self.processing_doc = None;
        // A discarded capture leaves nothing behind: no meeting, no file to recover.
        // The video recorder writes its own .wav and .mp4 next to the base name.
        if std::mem::take(&mut self.record_discard) {
            let mut files = ["wav", "micro.wav", "pc.wav", "mp4"]
                .map(|ext| self.file.with_extension(ext))
                .to_vec();
            if let Ok(Done::Recorded(path)) = &res {
                files.push(path.clone());
            }
            files.extend(self.pending_items.drain(..).filter_map(|e| e.file));
            self.ui_sound("22-capture-supprimee");
            for file in files {
                let _ = fs::remove_file(file);
            }
            self.record_title = None;
            self.live.clear();
            self.live_transcript.clear();
            self.notify("Enregistrement supprimé · rien n’a été sauvegardé", 2);
            self.track_view();
            return Ok(());
        }
        if let Err(e) = &res {
            if self
                .store
                .meetings
                .get(i)
                .is_some_and(|m| m.state == "Transcription")
            {
                self.store.meetings[i].state = format!("Échec · {e}");
                self.save()?;
            }
        }
        match res? {
            Done::Recovered(list) => {
                let count = list.len();
                for path in list {
                    let title = format!(
                        "Audio récupéré · {}",
                        path.file_stem().unwrap_or_default().to_string_lossy()
                    );
                    self.add(&title, "", Some(path))?;
                }
                self.status =
                    format!("{count} capture(s) retrouvée(s). Vérifie le son avant transcription.");
            }
            Done::Recorded(path) => {
                self.ui_sound("05-reunion-arreter");
                let title = self
                    .record_title
                    .take()
                    .or_else(|| {
                        session
                            .and_then(|id| self.store.pages[id].session.as_ref())
                            .map(|note| note.name.trim())
                            .filter(|n| !n.is_empty())
                            .map(str::to_owned)
                    })
                    .unwrap_or_else(|| Local::now().format("Réunion du %d/%m à %Hh%M").to_string());
                let mut name = title.clone();
                let mut suffix = 2;
                while self.store.meetings.iter().any(|m| m.title == name) {
                    name = format!("{title} ({suffix})");
                    suffix += 1;
                }
                self.add_to_page(&name, "", Some(path), recorded_for)?;
                let elapsed = fs::metadata(&self.file)
                    .map(|m| m.len().saturating_sub(44) / 32)
                    .unwrap_or(0);
                self.last_capture = Some((self.store.meetings[0].id.clone(), Instant::now()));
                let m = &mut self.store.meetings[0];
                m.duration_ms = elapsed;
                m.recorded_at = m.media_time().or_else(|| Some(Local::now().naive_local()));
                if let Some(at) = m.recorded_at {
                    m.date = at.date().to_string();
                }
                m.capture_source = match (self.mic, self.pc) {
                    (true, true) => "Micro + PC",
                    (true, false) => "Micro",
                    _ => "Son du PC",
                }
                .into();
                m.language = self.store.prefs.speech.clone();
                if let Some(id) = session {
                    if let Some(room) = &self.store.pages[id].session {
                        m.participants = room
                            .participants
                            .split(',')
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .map(str::to_string)
                            .collect();
                    }
                }
                m.items = std::mem::take(&mut self.pending_items);
                for (ext, speaker) in [("micro.wav", "Moi"), ("pc.wav", "Interlocuteurs")] {
                    let f = self.file.with_extension(ext);
                    if f.is_file() {
                        m.items.push(Evidence {
                            id: uid(),
                            kind: "piste".into(),
                            speaker: speaker.into(),
                            file: Some(f),
                            ..Default::default()
                        });
                    }
                }
                if !m.items.iter().any(|e| e.kind == "piste") && self.mic != self.pc {
                    m.items.push(Evidence {
                        id: uid(),
                        kind: "piste".into(),
                        speaker: if self.mic { "Moi" } else { "Interlocuteurs" }.into(),
                        file: m.media.clone(),
                        ..Default::default()
                    });
                }
                self.save()?;
                if unsafe { IsWindowVisible(self.mini) } != 0 {
                    unsafe { host::switch_view(self, false) }
                }
                if engines::local_audio().is_some() {
                    self.notify(format!("Enregistrement sauvegardé · {name}"), 1);
                    self.processing_doc = session;
                    self.transcribe(self.file.clone(), true)
                } else {
                    self.tab = 1;
                    self.notify(
                        "Enregistrement sauvegardé · Prépare les modèles pour transcrire.",
                        1,
                    );
                }
            }
            Done::Text(rows, chain) => {
                self.ui_sound("14-transcription-prete");
                let m = &mut self.store.meetings[i];
                m.state.clear();
                m.replace_segments(rows);
                m.clips = edit::clips(&m.transcript);
                m.preserve_accepted();
                m.replace_brief(None);
                self.select(i);
                self.page = Page::Home;
                self.tab = 1;
                self.live.clear();
                self.notify("Transcription prête", 1);
                self.save()?;
                if chain {
                    self.processing_doc = session;
                    self.analyze()
                }
            }
            Done::Brief(mut b) => {
                self.store.meetings[i].preserve_accepted();
                self.store.meetings[i].propose(&mut b);
                self.store.meetings[i].replace_brief(Some(b));
                self.index = i;
                self.page = Page::Home;
                self.tab = 0;
                self.scroll = 0;
                self.save()?;
                self.ui_sound("15-notification");
                self.notify("Compte rendu prêt", 1)
            }
            Done::Answer(a) => {
                let spoken = std::mem::take(&mut self.voice_asked);
                self.remember_answer(a, spoken)?;
            }
            Done::Ok(t) => {
                self.ui_sound("15-notification");
                self.notify(t, 1);
            }
        }
        if stay {
            self.page = Page::Document;
        }
        self.track_view();
        Ok(())
    }
    pub(crate) fn elapsed(&self) -> u64 {
        fs::metadata(&self.file)
            .map(|m| m.len().saturating_sub(44) / 32000)
            .unwrap_or(0)
    }
    pub(crate) fn tick(&mut self) {
        self.alarms();
        self.talk_tick();
        let mut changed = false;
        while let Ok(event) = self.rx.try_recv() {
            changed = true;
            match event {
                Event::Image(item) => {
                    self.pending_items.push(item);
                    self.status = "Capture ajoutée".into();
                }
                Event::Note(t) => self.status = t,
                Event::Talk(e) => self.talk_event(e),
                Event::Partial(t) => {
                    self.live.push_str(&t);
                    self.live.push('\n')
                }
                Event::Live(t, summary) => {
                    if self.rec.is_some() {
                        if !summary {
                            if !self.live_transcript.is_empty() {
                                self.live_transcript.push('\n');
                            }
                            self.live_transcript.push_str(&t);
                        }
                        self.live_summary = summary;
                        self.live = t
                    }
                }
                Event::Done(r) => {
                    let recording = self.rec.is_some();
                    if let Err(e) = self.finish(r) {
                        self.status = format!("{e:#}");
                        if !self.main.is_null() {
                            unsafe { host::switch_view(self, false) }
                            if recording {
                                host::message(self.main, &self.status);
                            }
                        }
                    }
                }
            }
        }
        if let Some(ctrl) = &self.rec {
            changed = true;
            if ctrl.started.load(Relaxed) && self.status == "Démarrage des sources audio…" {
                self.status = "Capture en cours".into();
            }
            self.pulse_frame = (self.pulse_frame + 1) % 12;
            self.meter.rotate_left(1);
            self.meter[36] = ctrl.level.load(Relaxed) as i32;
            let t = self.elapsed();
            let interval = match self.store.prefs.mode.as_str() {
                "fast" => 30,
                "balanced" => 40,
                "quality" => 60,
                _ => match thread::available_parallelism().map_or(1, usize::from) {
                    1..=4 => 60,
                    5..=8 => 45,
                    _ => 30,
                },
            };
            if t >= self.last_live + interval && !self.live_busy.swap(true, Relaxed) {
                let start = self.last_live;
                let t = t.min(start + 100);
                self.last_live = t;
                let split = self.mic && self.pc;
                if let Some((w, m, _)) = engines::local_audio() {
                    let p = self.store.prefs.clone();
                    let file = self.file.clone();
                    let tx = self.tx.clone();
                    let flag = self.live_busy.clone();
                    let ctrl = ctrl.clone();
                    thread::spawn(move || {
                        let preview = speech::live_capture(
                            &file,
                            split,
                            start * 1000,
                            t * 1000,
                            &w,
                            &m,
                            &p.speech,
                            &p.glossary,
                            &ctrl.stop,
                        );
                        let preview = preview.map(|s| {
                            if crate::services::arabizi::applies(&p.speech, &p.darija_script) {
                                crate::services::arabizi::latin(&s)
                            } else {
                                s
                            }
                        });
                        if preview.is_err() && !ctrl.stop.load(Relaxed) {
                            note(&tx,"Aperçu indisponible · l’audio sera repris à la transcription finale");
                        }
                        if let Ok(s) = preview {
                            if !s.is_empty() {
                                let _ = tx.send(Event::Live(s.clone(), false));
                                if p.mode != "fast" && !ctrl.stop.load(Relaxed) {
                                    if let Ok(b) = ai::analyze(
                                        &s,
                                        "Direct",
                                        &Local::now().format("%Y-%m-%d").to_string(),
                                        &p.lang,
                                        &p.owner,
                                        &p.context,
                                        &mut |_| {},
                                        &ctrl.stop,
                                    ) {
                                        let _ = tx.send(Event::Live(b.summary, true));
                                    }
                                }
                            }
                        }
                        flag.store(false, Relaxed);
                    });
                } else {
                    self.live_busy.store(false, Relaxed);
                }
            }
        }
        if self.countdown.is_some() {
            self.countdown_tick();
            changed = true;
        }
        if self.rec.is_some() {
            self.capture_limits();
        }
        if self.busy && self.rec.is_none() {
            // Drives the dots of the status bar capsule while a job runs.
            self.pulse_frame = (self.pulse_frame + 1) % 12;
            changed = true;
        }
        if !self.busy && self.installed.0 {
            if let Some(k) = self
                .store
                .meetings
                .iter()
                .position(|m| m.state == "En file" && m.media.is_some())
            {
                self.select(k);
                self.transcribe(self.m().media.clone().unwrap(), false);
                changed = true;
            }
        }
        if changed {
            host::redraw(self.main);
            host::redraw(self.mini)
        }
    }
    /// Stops the running capture and deletes it, after confirmation. The capture is
    /// paused while the question is open, and resumes if the user changes their mind.
    pub(crate) fn discard(&mut self) -> Result<()> {
        if self.countdown.take().is_some() {
            self.ui_sound("22-capture-supprimee");
            self.status = "Démarrage annulé".into();
            return Ok(());
        }
        let Some(ctrl) = self.rec.clone() else {
            return Ok(());
        };
        if ctrl.stop.load(Relaxed) {
            return Ok(());
        }
        let owner = if unsafe { IsWindowVisible(self.main) } != 0 {
            self.main
        } else {
            self.mini
        };
        let paused = ctrl.paused.swap(true, Relaxed);
        if !host::confirm(
            owner,
            "Supprimer cet enregistrement sans le sauvegarder ?\n\nL’audio, la vidéo, les repères et les captures de cette session seront effacés définitivement.",
        ) {
            ctrl.paused.store(paused, Relaxed);
            self.status = "Suppression annulée · la capture continue".into();
            return Ok(());
        }
        self.record_discard = true;
        ctrl.stop.store(true, Relaxed);
        self.status = "Suppression de l’enregistrement…".into();
        Ok(())
    }
    /// Title proposed when a capture ends: the meeting note's name, else the time.
    fn suggested_title(&self) -> String {
        self.record_doc
            .and_then(|i| self.store.pages.get(i))
            .and_then(|d| d.session.as_ref())
            .map(|r| r.name.trim().to_owned())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| Local::now().format("Réunion · %d/%m à %Hh%M").to_string())
    }
    /// Shows a notification in the island style, and keeps it as the status line.
    pub(crate) fn notify(&mut self, text: impl Into<String>, tone: u8) {
        let text = text.into();
        self.status.clone_from(&text);
        self.toast = Some((text, Instant::now(), tone));
        if !self.main.is_null() {
            host::animate_toast(self.main);
            // The pill widens to show the whole notification.
            if !self.mini.is_null() && unsafe { IsWindowVisible(self.mini) } != 0 {
                unsafe { host::position(self, false) };
            }
            host::redraw(self.mini);
        }
    }
    pub(crate) fn ui_sound(&self, id: &str) {
        if self.store.prefs.ui_sounds && self.rec.is_none() && !self.playing {
            crate::platform::sounds::play(id, false);
        }
    }
    pub(crate) fn control_sound(&self, id: &str) {
        if self.rec.is_some() {
            if self.store.prefs.ui_sounds && self.store.prefs.capture_sounds {
                crate::platform::sounds::play(id, false);
            }
        } else {
            self.ui_sound(id);
        }
    }
    /// Stops and saves the capture on its own, without asking for a title.
    fn auto_stop(&mut self, why: String) {
        let Some(ctrl) = &self.rec else { return };
        if ctrl.stop.swap(true, Relaxed) {
            return;
        }
        self.record_title = Some(self.suggested_title());
        self.quiet_since = None;
        self.notify(why, 0);
    }
    /// Silence and duration limits, checked on every status tick.
    pub(crate) fn capture_limits(&mut self) {
        let Some(ctrl) = &self.rec else {
            self.quiet_since = None;
            return;
        };
        if !ctrl.started.load(Relaxed) || ctrl.stop.load(Relaxed) {
            return;
        }
        let p = &self.store.prefs;
        if p.max_minutes > 0 && self.elapsed() >= p.max_minutes * 60 {
            let why = format!(
                "Durée maximale atteinte · {} min · sauvegarde",
                p.max_minutes
            );
            return self.auto_stop(why);
        }
        // Paused captures are quiet on purpose; only a running capture counts.
        if ctrl.paused.load(Relaxed) || ctrl.level.load(Relaxed) > 12 {
            self.quiet_since = None;
            return;
        }
        let since = *self.quiet_since.get_or_insert_with(Instant::now);
        let limit = p.silence_stop;
        if limit > 0 && since.elapsed().as_secs() >= limit * 60 {
            self.auto_stop(format!(
                "{limit} min de silence · capture arrêtée et sauvegardée"
            ));
        }
    }
    pub(crate) fn record(&mut self, from_page: bool) -> Result<()> {
        if self.countdown.take().is_some() {
            self.status = "Démarrage annulé".into();
            return Ok(());
        }
        if let Some(ctrl) = &self.rec {
            if ctrl.stop.load(Relaxed) {
                return Ok(());
            }
            let owner = if unsafe { IsWindowVisible(self.main) } != 0 {
                self.main
            } else {
                self.mini
            };
            let paused = ctrl.paused.swap(true, Relaxed);
            let suggested = self.suggested_title();
            let title = host::input(
                owner,
                "Terminer la réunion · Titre de l’enregistrement",
                &suggested,
                false,
            );
            let Some(name) = title.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()) else {
                ctrl.paused.store(paused, Relaxed);
                self.status = "Arrêt annulé · la capture reste ouverte".into();
                return Ok(());
            };
            self.record_title = Some(name);
            ctrl.stop.store(true, Relaxed);
            self.status = "Finalisation du fichier…".into();
            return Ok(());
        }
        self.record_discard = false;
        let owner = if unsafe { IsWindowVisible(self.main) } != 0 {
            self.main
        } else {
            self.mini
        };
        let Prepared {
            mic,
            pc,
            encoder,
            sources,
            warnings,
        } = self.prepare_capture()?;
        let link = if from_page {
            "Un lien vers la réunion sera ajouté à cette page.\n\n"
        } else {
            ""
        };
        let opts = self.store.prefs.clone();
        let detail = if opts.snapshots > 0 {
            "IMAGES AUTOMATIQUES de tout l’écran principal et OCR local activés. Les exclusions par titre sont partielles. Ferme les fenêtres confidentielles.\n\n"
        } else {
            ""
        };
        let prompt = format!("{detail}{warnings}{link}");
        if !host::confirm_recording(owner, &sources, prompt.trim()) {
            return Ok(());
        }
        self.mic = mic;
        self.pc = pc;
        self.video = encoder.is_some();
        if !opts.countdown {
            return self.begin_capture(from_page, encoder);
        }
        // The island counts 3-2-1 first; clicking the record button again cancels.
        self.countdown = Some((Instant::now(), from_page, encoder));
        self.status = "Démarrage dans 3 secondes…".into();
        if !self.mini.is_null() {
            unsafe {
                host::switch_view(self, true);
            }
        }
        Ok(())
    }
    /// Checks the sources of a new capture: those that answer, and the screen.
    fn prepare_capture(&mut self) -> Result<Prepared> {
        ensure!(!self.busy, "Termine l’opération en cours.");
        ensure!(self.pc || self.mic, "Sélectionne au moins une source.");
        ensure!(
            host::free_space(&self.root) != Some(0),
            "Moins de 1 Go disponible. Libère de l’espace avant la capture."
        );
        fs::create_dir_all(self.root.join("medias")).context("Dossier médias inaccessible")?;
        capture::use_microphone(&self.store.prefs.microphone);
        let [mic_err, pc_err] = capture::diagnose(self.mic, self.pc)?;
        let mic = self.mic && mic_err.is_none();
        let pc = self.pc && pc_err.is_none();
        let mut warnings = String::new();
        if let Some(error) = mic_err {
            warnings.push_str(&format!("Micro indisponible • {error}\nVérifie les autorisations du micro dans Windows.\n\n"));
        }
        if let Some(error) = pc_err {
            warnings.push_str(&format!("Son du PC indisponible • {error}\nVérifie la sortie audio par défaut dans Windows.\n\n"));
        }
        ensure!(mic || pc, "{warnings}");
        let encoder = if self.video {
            engines::local_ffmpeg()
        } else {
            None
        };
        if self.video && encoder.is_none() {
            warnings.push_str("FFmpeg est introuvable. Seul l’audio sera enregistré.\n\n");
        }
        let sources = [
            (mic, "Microphone"),
            (pc, "Son du PC"),
            (encoder.is_some(), "Écran principal"),
        ]
        .into_iter()
        .filter_map(|(on, name)| on.then_some(name))
        .collect::<Vec<_>>()
        .join("  ·  ");
        Ok(Prepared {
            mic,
            pc,
            encoder,
            sources,
            warnings,
        })
    }
    /// « NoteAI, lance une réunion » : the capture of the button, without
    /// its question since the voice asked. The island always counts 3-2-1, so
    /// « annule » or a click stops a sentence heard wrong before any recording.
    fn record_by_voice(&mut self, screen: bool) -> Result<()> {
        if !self.mic && !self.pc {
            self.mic = true;
        }
        self.video = screen;
        self.record_discard = false;
        let ready = self.prepare_capture()?;
        self.mic = ready.mic;
        self.pc = ready.pc;
        self.video = ready.encoder.is_some();
        let mut text = match (screen, self.video) {
            (true, false) => "FFmpeg absent · réunion audio dans 3 s".to_owned(),
            (true, true) => "Réunion avec l’écran dans 3 s".to_owned(),
            _ => "Réunion dans 3 s".to_owned(),
        };
        text.push_str(" · « NoteAI, annule » pour arrêter");
        self.countdown = Some((Instant::now(), false, ready.encoder));
        if !self.mini.is_null() {
            unsafe {
                host::switch_view(self, true);
            }
        }
        self.notify(text, 3);
        Ok(())
    }
    /// An order said after « NoteAI ». It does what the buttons do, and
    /// answers on the island: the Studio may be behind the meeting. A wrong
    /// order never deletes anything: « annule » asks before removing a capture.
    pub(crate) fn voice_order(&mut self, code: &str) -> Result<()> {
        let ctrl = self.rec.clone().filter(|c| !c.stop.load(Relaxed));
        let counting = self.countdown.is_some();
        let done = match (code, ctrl) {
            ("wait", _) => {
                self.voice_notify("Commande entendue · je réfléchis…", 3);
                Ok(())
            }
            ("unknown", _) => {
                self.voice_notify("Commande non comprise · « NoteAI », puis la commande", 2);
                Ok(())
            }
            ("noengine", _) => {
                self.voice_notify("Arabe et darija : installe les moteurs dans Paramètres", 2);
                Ok(())
            }
            ("start" | "screen" | "save", None) if counting => {
                self.voice_notify("La réunion démarre déjà", 3);
                Ok(())
            }
            ("start" | "screen" | "save", None) => self.record_by_voice(code == "screen"),
            // « lance » during a pause: the meeting goes on, it is not a new one.
            ("start" | "screen", Some(ctrl)) if ctrl.paused.load(Relaxed) => {
                self.voice_order("resume")?;
                return Ok(());
            }
            ("start" | "screen", Some(_)) => {
                self.voice_notify("Une réunion est déjà en cours", 3);
                Ok(())
            }
            ("pause", Some(ctrl)) if ctrl.paused.load(Relaxed) => {
                self.voice_notify("Déjà en pause · « NoteAI, reprends » pour continuer", 3);
                Ok(())
            }
            ("resume", Some(ctrl)) if !ctrl.paused.load(Relaxed) => {
                self.voice_notify("La capture continue déjà", 3);
                Ok(())
            }
            ("pause" | "resume", Some(ctrl)) => {
                let pause = code == "pause";
                if ctrl.paused.swap(pause, Relaxed) != pause {
                    self.control_sound(if pause {
                        "06-reunion-pause"
                    } else {
                        "07-reunion-reprendre"
                    });
                }
                self.voice_notify(
                    if pause {
                        "Pause · « NoteAI, reprends » pour continuer"
                    } else {
                        "La capture reprend"
                    },
                    3,
                );
                Ok(())
            }
            ("marker", Some(_)) => self.act("marker:quick"),
            ("stop" | "save", Some(ctrl)) => {
                self.record_title = Some(self.suggested_title());
                self.quiet_since = None;
                ctrl.stop.store(true, Relaxed);
                self.voice_notify("Réunion arrêtée · sauvegarde en cours", 1);
                Ok(())
            }
            ("stop" | "cancel", None) if counting => {
                self.countdown = None;
                self.voice_notify("Démarrage annulé · rien n’a été enregistré", 2);
                Ok(())
            }
            ("cancel", Some(_)) => {
                self.reveal();
                self.discard()
            }
            // « supprime-la » just after « arrête » : the meeting it became.
            ("cancel", None) if self.recent_capture().is_some() => {
                self.reveal();
                self.remove_recent_capture()
            }
            ("note", _) => self.act("blank"),
            ("dictation", ctrl) => self.dictated(ctrl),
            ("pause" | "resume" | "marker" | "stop" | "cancel", None) => {
                self.voice_notify("Aucune réunion en cours", 3);
                Ok(())
            }
            _ => Ok(()),
        };
        if let Err(e) = done {
            // The first line says what is missing; the island has no room for more.
            let text = format!("{e:#}");
            let line = text
                .lines()
                .find(|l| !l.trim().is_empty())
                .unwrap_or("Commande impossible");
            self.voice_notify(line.trim().to_owned(), 2);
        }
        Ok(())
    }
    /// The meeting the last capture became, if it was saved a moment ago.
    fn recent_capture(&self) -> Option<usize> {
        let (id, at) = self.last_capture.as_ref()?;
        if at.elapsed() > std::time::Duration::from_secs(180) {
            return None;
        }
        self.store
            .meetings
            .iter()
            .position(|m| &m.id == id && !m.demo)
    }
    /// Removes the meeting a capture just became, after the usual question.
    /// Its files stay on the PC, as for the button of the meeting.
    fn remove_recent_capture(&mut self) -> Result<()> {
        let Some(i) = self.recent_capture() else {
            return Ok(());
        };
        self.last_capture = None;
        self.select(i);
        let before = self.store.meetings.len();
        self.act("remove-meeting")?;
        if self.store.meetings.len() < before {
            self.voice_notify("Réunion retirée · fichiers conservés sur ce PC", 1);
        } else {
            self.voice_notify("Rien n’a été supprimé", 3);
        }
        Ok(())
    }
    /// Words the listener kept after an order. Only these four safe actions
    /// exist: a note and a task are added (never removed), a title names the
    /// meeting being stopped, and a question only reads the meetings.
    fn dictated(&mut self, ctrl: Option<Arc<capture::Control>>) -> Result<()> {
        let Some(said) = crate::platform::voice::take_dictation() else {
            self.voice_notify("Dictée perdue · redis-la après « NoteAI »", 2);
            return Ok(());
        };
        self.apply_dictation(said, ctrl)
    }
    pub(super) fn apply_dictation(
        &mut self,
        said: crate::platform::voice::Dictation,
        ctrl: Option<Arc<capture::Control>>,
    ) -> Result<()> {
        use crate::platform::voice::Dictation;
        match said {
            Dictation::Note(text) => {
                let i = self.store.new_page(None);
                let page = &mut self.store.pages[i];
                page.title = Local::now()
                    .format("Note vocale du %d/%m à %Hh%M")
                    .to_string();
                page.blocks = vec![Block {
                    text: text.clone(),
                    ..Default::default()
                }];
                page.touch();
                self.save()?;
                self.voice_notify(format!("Note ajoutée · {}", short(&text)), 1);
            }
            Dictation::Task { title, due } => {
                self.store
                    .personal
                    .add_task(&title, "", due.as_deref().unwrap_or(""))?;
                self.save()?;
                let when = due
                    .map(|day| format!(" · échéance {day}"))
                    .unwrap_or_default();
                self.voice_notify(format!("Tâche ajoutée · {}{when}", short(&title)), 1);
            }
            Dictation::Title(name) => match ctrl {
                Some(ctrl) => {
                    self.record_title = Some(name.clone());
                    self.quiet_since = None;
                    ctrl.stop.store(true, Relaxed);
                    self.voice_notify(format!("Réunion arrêtée · « {} »", short(&name)), 1);
                }
                // Windows heard « arrête » first: the save is running, the name still fits.
                None if self.record_title.is_some() => {
                    self.record_title = Some(name.clone());
                    self.voice_notify(format!("Réunion nommée « {} »", short(&name)), 1);
                }
                None => self.voice_notify("Aucune réunion en cours", 3),
            },
            // Free speech: the assistant answers aloud and may act or read the meetings.
            Dictation::Ask(question) => {
                if let Err(error) = self.talk_send(question, true) {
                    self.voice_notify(error.to_string(), 2);
                    return Ok(());
                }
                self.notify("Je t’écoute · je réfléchis…", 3);
            }
        }
        Ok(())
    }
    /// Runs a voice order without the listener, for the tests of the Studio.
    #[cfg(test)]
    pub(crate) fn dictate(&mut self, said: crate::platform::voice::Dictation) -> Result<()> {
        let ctrl = self.rec.clone().filter(|c| !c.stop.load(Relaxed));
        self.apply_dictation(said, ctrl)
    }
    /// Asks the local model, with the passages as its only sources. The
    /// answer is text for the reader: nothing in it is ever carried out.
    pub(super) fn ask_workspace(
        &mut self,
        question: String,
        followup: bool,
        spoken: bool,
    ) -> Result<()> {
        ensure!(!self.busy, "Termine l’opération en cours.");
        if !followup {
            if let Some(heading) = crate::platform::voice::overdue_heading(&question) {
                let personal = &self.store.personal;
                let rows = self
                    .store
                    .meetings
                    .iter()
                    .chain([personal])
                    .filter(|m| !m.demo)
                    .flat_map(|m| {
                        m.actions()
                            .filter(|a| status(m, a) == "En retard")
                            .map(move |a| {
                                (
                                    a.due.clone().unwrap_or_default(),
                                    a.title.clone(),
                                    if std::ptr::eq(m, personal) {
                                        "Mes tâches".into()
                                    } else {
                                        m.title.clone()
                                    },
                                )
                            })
                    });
                let mut rows: Vec<_> = rows.collect();
                rows.sort();
                let answer = std::iter::once(format!("{heading} {}", rows.len()))
                    .chain(
                        rows.into_iter()
                            .take(20)
                            .map(|(date, title, source)| format!("• {date} · {title} ({source})")),
                    )
                    .collect::<Vec<_>>()
                    .join("\n");
                return self.remember_answer(
                    Exchange {
                        question,
                        answer,
                        passages: String::new(),
                        previous_question: None,
                    },
                    spoken,
                );
            }
        }
        let (sources, previous) = if followup {
            (
                data::followup_sources(&self.store, &question, &self.passages),
                Some(self.query.clone()),
            )
        } else {
            (data::sources(&self.store, &question), None)
        };
        ensure!(
            !sources.trim().is_empty(),
            "Aucun extrait trouvé pour cette question."
        );
        self.voice_asked = spoken;
        self.ask_job(question, sources, previous);
        Ok(())
    }

    fn remember_answer(&mut self, answer: Exchange, spoken: bool) -> Result<()> {
        self.exchanges.insert(0, answer.clone());
        self.exchanges.truncate(10);
        self.store.messages.clone_from(&self.exchanges);
        self.save()?;
        if spoken {
            crate::platform::voice::say(&answer.answer);
            self.reveal();
        }
        self.show_exchange(answer);
        self.status = "Réponse prête".into();
        Ok(())
    }

    pub(super) fn assistant_input(&mut self, input: &str, followup: bool) -> Result<()> {
        use crate::platform::voice::{self, Dictation, Order};
        if followup {
            return self.ask_workspace(input.into(), true, false);
        }
        if let Some(action) = voice::dictation(input) {
            let description = match &action {
                Dictation::Note(text) => format!("Créer cette note ?\n\n{text}"),
                Dictation::Task { title, due } => match due {
                    Some(date) => format!("Créer la tâche « {title} » pour le {date} ?"),
                    None => format!("Créer la tâche « {title} » ?"),
                },
                Dictation::Title(title) => {
                    format!("Arrêter la capture et l’enregistrer sous « {title} » ?")
                }
                Dictation::Ask(_) => return self.ask_workspace(input.into(), false, false),
            };
            if host::confirm(self.main, &description) {
                let ctrl = self.rec.clone().filter(|c| !c.stop.load(Relaxed));
                self.apply_dictation(action, ctrl)?;
            }
            return Ok(());
        }
        if !input.ends_with(['?', '؟']) {
            if let Some(order) = voice::understand(input) {
                // A capture cancellation already goes through the recorder's confirmation.
                if order == Order::Cancel
                    || host::confirm(
                        self.main,
                        &format!("Exécuter cette commande ?\n\n{}", order.label()),
                    )
                {
                    self.voice_order(order.code())?;
                }
                return Ok(());
            }
        }
        self.ask_workspace(input.into(), false, false)
    }

    pub(crate) fn ask_job(&mut self, question: String, sources: String, previous: Option<String>) {
        let lang = self.store.prefs.lang.clone();
        self.job(move |tx, c| {
            engines::ensure_ollama(&mut |v| note(&tx, v), &c)?;
            let answer = ai::ask(&question, previous.as_deref(), &sources, &lang, &c)?;
            Ok(Done::Answer(Exchange {
                question,
                answer,
                passages: sources,
                previous_question: previous,
            }))
        });
    }
    /// The island appears when no window of the Studio is on screen.
    fn reveal(&mut self) {
        unsafe {
            if !self.mini.is_null()
                && IsWindowVisible(self.main) == 0
                && IsWindowVisible(self.mini) == 0
            {
                host::switch_view(self, true);
            }
        }
    }
    /// A voice answer stays visible, even with the Studio in the tray.
    fn voice_notify(&mut self, text: impl Into<String>, tone: u8) {
        let text: String = text.into();
        self.reveal();
        // « je réfléchis » would talk over the next answer.
        if tone != 3 || !text.ends_with('…') {
            crate::platform::voice::say(&text);
        }
        self.notify(text, tone);
    }
    /// Whole seconds left before a confirmed capture starts.
    pub(crate) fn countdown_left(&self) -> Option<u64> {
        self.countdown
            .as_ref()
            .map(|(at, _, _)| 3u64.saturating_sub(at.elapsed().as_secs()).max(1))
    }
    /// Starts the countdown's capture once its three seconds are over.
    fn countdown_tick(&mut self) {
        if self
            .countdown
            .as_ref()
            .is_some_and(|(at, _, _)| at.elapsed().as_millis() >= 3000)
        {
            let (_, from_page, encoder) = self.countdown.take().unwrap();
            if let Err(e) = self.begin_capture(from_page, encoder) {
                self.status = format!("{e:#}");
                host::message(self.main, &self.status);
            }
        }
    }
    fn begin_capture(&mut self, from_page: bool, encoder: Option<PathBuf>) -> Result<()> {
        ensure!(!self.busy, "Termine l’opération en cours.");
        if self.store.prefs.ui_sounds && !self.playing {
            crate::platform::sounds::play("04-reunion-demarrer", true);
        }
        let (mic, pc) = (self.mic, self.pc);
        let opts = self.store.prefs.clone();
        self.record_title = None;
        self.quiet_since = None;
        let ctrl = Arc::new(capture::Control::default());
        self.rec = Some(ctrl.clone());
        self.last_live = 0;
        self.live_summary = false;
        self.live_transcript.clear();
        self.live.clear();
        self.pulse_frame = 0;
        self.meter.fill(0);
        self.file = self.root.join("medias").join(format!("{}.wav", stamp()));
        let path = self.file.clone();
        self.pending_items.clear();
        self.record_doc = from_page.then_some(self.doc);
        if !from_page {
            self.page = Page::Record;
            self.scroll = 0;
        }
        self.job(move |tx, _| {
            let stop = AtomicBool::new(false);
            thread::scope(|scope| {
                struct Finish<'a>(&'a AtomicBool);
                impl Drop for Finish<'_> {
                    fn drop(&mut self) {
                        self.0.store(true, Relaxed);
                    }
                }
                let _guard = Finish(&stop);
                scope.spawn(|| super::observer::observe(&ctrl, &opts, &path, &tx, &stop));
                if let Some(ffmpeg) = encoder {
                    capture::record_video(&path, mic, pc, &ctrl, &ffmpeg)?;
                    Ok(Done::Recorded(path.with_extension("mp4")))
                } else {
                    capture::record(&path, mic, pc, &ctrl)?;
                    Ok(Done::Recorded(path.clone()))
                }
            })
        });
        self.status = "Démarrage des sources audio…".into();
        if !self.mini.is_null() {
            unsafe {
                host::switch_view(self, true);
            }
        }
        Ok(())
    }
}

/// The sources of a capture about to start, checked by prepare_capture.
struct Prepared {
    mic: bool,
    pc: bool,
    encoder: Option<PathBuf>,
    sources: String,
    warnings: String,
}

/// The beginning of a dictated text, short enough for the island.
fn short(text: &str) -> String {
    let mut out: String = text.chars().take(40).collect();
    if text.chars().count() > 40 {
        out.push('…');
    }
    out
}
