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
            let (exe, model, ff) = engines::ensure_audio(&mut |s| note(&tx, s), &c)?;
            let mut rows = Vec::new();
            for (path, speaker) in tracks {
                let result = speech::transcribe(
                    &path,
                    &exe,
                    &model,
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
                );
                match result {
                    Ok(mut parts) => {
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
                    self.processing_doc = session;
                    self.transcribe(self.file.clone(), true)
                } else {
                    self.tab = 1;
                    self.status =
                        "Enregistrement sauvegardé · Prépare les modèles pour transcrire.".into();
                }
            }
            Done::Text(rows, chain) => {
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
                self.status = "Transcription enregistrée".into();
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
                self.status = "Compte rendu enregistré".into()
            }
            Done::Answer(a) => {
                self.exchanges.insert(0, a.clone());
                self.exchanges.truncate(10);
                self.store.messages.clone_from(&self.exchanges);
                self.save()?;
                self.show_exchange(a);
                self.page = Page::Memory;
                self.scroll = 0;
                self.status = "Réponse prête".into()
            }
            Done::Ok(t) => self.status = t,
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
        let mut changed = false;
        while let Ok(event) = self.rx.try_recv() {
            changed = true;
            match event {
                Event::Image(item) => {
                    self.pending_items.push(item);
                    self.status = "Capture ajoutée".into();
                }
                Event::Note(t) => self.status = t,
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
    pub(crate) fn record(&mut self, from_page: bool) -> Result<()> {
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
            let suggested = self
                .record_doc
                .and_then(|i| self.store.pages.get(i))
                .and_then(|d| d.session.as_ref())
                .map(|r| r.name.trim().to_owned())
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| Local::now().format("Réunion · %d/%m à %Hh%M").to_string());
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
        ensure!(!self.busy, "Termine l’opération en cours.");
        ensure!(self.pc || self.mic, "Sélectionne au moins une source.");
        let owner = if unsafe { IsWindowVisible(self.main) } != 0 {
            self.main
        } else {
            self.mini
        };
        ensure!(
            host::free_space(&self.root) != Some(0),
            "Moins de 1 Go disponible. Libère de l’espace avant la capture."
        );
        fs::create_dir_all(self.root.join("medias")).context("Dossier médias inaccessible")?;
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
        self.record_title = None;
        self.mic = mic;
        self.pc = pc;
        self.video = encoder.is_some();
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
