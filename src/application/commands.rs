use super::*;
impl Studio {
    pub(crate) fn act(&mut self, id: &str) -> Result<()> {
        // The empty planner's button has its own id, so only it lights up on hover.
        let id = if id == "add-task:empty" {
            "add-task"
        } else {
            id
        };
        if let Some(action) = id.strip_prefix("bulk:") {
            return self.bulk_command(action);
        }
        if id == "escape" && !self.picked.is_empty() {
            self.picked.clear();
            return Ok(());
        }
        self.picked.clear();
        let result = self.route(id);
        if result.is_ok() && (id.starts_with("page:") || id.starts_with("tab:")) {
            self.ui_sound("01-bouton");
        }
        self.track_view();
        if !self.main.is_null() {
            self.update_deck();
        }
        result
    }
    fn select_first_result(&mut self) {
        let target = self
            .store
            .recording_matches(self.media_filter, &self.query)
            .first()
            .map(|(i, _)| *i);
        if let Some(k) = target {
            self.select(k);
            self.tab = usize::from(self.m().media.is_some());
        } else {
            self.tab = 0;
        }
        self.scroll = 0;
    }
    fn route(&mut self, id: &str) -> Result<()> {
        let h = self.main;
        let i = self.index;
        let mini = self.mini;
        let (cmd, param) = id.split_once(':').unwrap_or((id, ""));
        let n = param.parse::<usize>().unwrap_or(0);
        if self.store.meetings.is_empty()
            && matches!(
                cmd,
                "analyze"
                    | "transcribe"
                    | "paste"
                    | "rename"
                    | "restore"
                    | "cut"
                    | "editline"
                    | "meeting-options"
                    | "manage"
                    | "undo"
                    | "redo"
            )
        {
            anyhow::bail!("Crée ou importe d’abord une réunion.");
        }
        let dirty = matches!(
            cmd,
            "editline"
                | "cut"
                | "undo"
                | "redo"
                | "transcribe"
                | "analyze"
                | "paste"
                | "manage"
                | "add-task"
                | "status"
                | "done"
                | "rename"
                | "lang"
                | "speech"
                | "script"
                | "mode"
                | "theme"
                | "restore"
                | "mini-auto"
                | "field"
        );
        match cmd {
            "mobile" => return self.mobile_toggle(),
            "caption" => host::caption_action(h, param),
            "guide" => return self.act(&format!("page:{param}")),
            "memory-shortcut" => return self.act("page:memory"),
            "chat" => self.pending_edit = Some("chat".into()),
            "chat-send" => {
                let text = self.talk.draft.clone();
                self.talk_send(text, false)?;
                self.pending_edit = Some("chat".into());
            }
            "chat-stop" => self.talk_stop(),
            "chat-mic" => self.talk_mic()?,
            "chat-new" => self.talk_clear(),
            "chat-speak" => self.talk.speak = !self.talk.speak,
            "chat-suggest" => {
                let idea = crate::presentation::ui::chat::SUGGESTIONS
                    .get(param.parse::<usize>()?)
                    .context("Suggestion inconnue")?;
                self.talk_send((*idea).into(), false)?;
            }
            "chat-copy" | "chat-say" => {
                let turn = self
                    .talk
                    .turns
                    .get(param.parse::<usize>()?)
                    .context("Message introuvable")?;
                if cmd == "chat-copy" {
                    host::copy(h, &turn.text)?;
                    self.notify("Réponse copiée", 1);
                } else {
                    crate::platform::voice::speak(&turn.text);
                }
            }
            "desk" => return self.workspace_command(param),
            "session" => return self.session_command(param),
            "all-open" => self.act("page:open")?,
            "template" | "width" | "move-block" => self.documents_command(cmd, param)?,
            "note-action" => {
                let (action, idx) = param.split_once(':').context("Note inconnue")?;
                let id = idx.parse::<usize>()?;
                if action == "edit" {
                    self.documents_command("doc", idx)?;
                    self.pending_edit = Some(
                        if self.in_session() {
                            "session:body"
                        } else {
                            "title"
                        }
                        .into(),
                    );
                    return Ok(());
                }
                ensure!(
                    self.store.depth(id).is_some()
                        && matches!(action, "favorite" | "duplicate" | "archive"),
                    "Note indisponible"
                );
                let previous = self.doc;
                self.doc = id;
                let result = self.documents_command(action, "");
                if action != "duplicate" || result.is_err() {
                    self.doc = previous;
                }
                result?;
            }
            "new-page-directory" => self.documents_command("blank", "")?,
            "doc" | "fav" | "search" | "pages" | "trash" | "calendar" | "new-page" | "add-doc"
            | "blank" | "subpage" | "duplicate" | "untrash" | "purge-note" | "archive"
            | "favorite" | "icon" | "block" | "title" | "lookup" | "append" | "after" | "slash"
            | "block-menu" | "complete-block" => self.documents_command(cmd, param)?,
            "return-studio" => unsafe { host::switch_view(self, false) },
            "exit" => {
                if self.busy {
                    host::message(
                        if unsafe { IsWindowVisible(h) } != 0 {
                            h
                        } else {
                            mini
                        },
                        "Arrête la capture ou annule le traitement avant de quitter.",
                    );
                } else {
                    unsafe { PostQuitMessage(0) }
                }
            }
            "escape" if self.deck.large => self.deck.large = false,
            "escape" if self.detail.take().is_some() => {
                self.scroll = 0;
            }
            "escape" => {
                self.page = if matches!(
                    self.page,
                    Page::Document | Page::Pages | Page::Search | Page::Trash
                ) {
                    Page::Dashboard
                } else {
                    Page::Home
                };
                self.scroll = 0;
            }
            "mini-settings" => {
                unsafe { host::switch_view(self, false) }
                self.act("page:prefs")?;
            }
            "mic-source" if self.rec.is_none() => {
                self.mic = !self.mic;
                self.control_sound(if self.mic { "20-micro-actif" } else { "19-micro-coupe" });
            }
            "mini" => unsafe { host::switch_view(self, true) },
            // Pins the island open, or folds it back. Folding ignores the hover until
            // the cursor leaves, otherwise the panel would reopen under the pointer.
            "more" => unsafe {
                self.expanded = !self.expanded;
                self.control_sound(if self.expanded { "02-interrupteur-actif" } else { "03-interrupteur-inactif" });
                if !self.expanded {
                    self.island_hold = None;
                    self.island_dismissed = true;
                }
                self.key_focus.clear();
                host::morph(self)
            },
            "open" | "hide-mini" => unsafe { host::switch_view(self, false) },
            "record" => self.record(false)?,
            "doc-record" if self.page == Page::Document && self.rec.is_none() => {
                self.record(true)?
            }
            "discard" if self.rec.is_some() || self.countdown.is_some() => self.discard()?,
            "pause" => {
                if let Some(c) = &self.rec {
                    let was_paused = c.paused.fetch_xor(true, Relaxed);
                    self.control_sound(if was_paused { "07-reunion-reprendre" } else { "06-reunion-pause" });
                }
            }
            "mic" => {
                if let Some(c) = &self.rec {
                    if self.mic {
                        let was_muted = c.muted.fetch_xor(true, Relaxed);
                        self.control_sound(if was_muted { "20-micro-actif" } else { "19-micro-coupe" });
                    }
                } else {
                    self.mic = !self.mic;
                    self.control_sound(if self.mic { "20-micro-actif" } else { "19-micro-coupe" });
                }
            }
            // The button asks for a name; the keyboard shortcut ("marker:quick") does not,
            // so it never interrupts. The time is taken before the question opens.
            "marker" if self.rec.is_some() => {
                let start = self.rec.as_ref().unwrap().position.load(Relaxed);
                let text = if param == "quick" {
                    "Important".to_string()
                } else {
                    let owner = if unsafe { IsWindowVisible(h) } != 0 {
                        h
                    } else {
                        mini
                    };
                    match host::input(owner, "Nom du repère", "Important", false) {
                        Some(t) if !t.trim().is_empty() => t.trim().to_owned(),
                        _ => return Ok(()),
                    }
                };
                self.pending_items.push(Evidence {
                    id: uid(),
                    start,
                    kind: "repère".into(),
                    text: text.clone(),
                    ..Default::default()
                });
                self.control_sound("08-reunion-repere");
                self.notify(
                    format!("Repère « {text} » · {}", clock(start as f64 / 1000.)),
                    0,
                );
            }
            "snap" => {
                if host::confirm(
                    if unsafe { IsWindowVisible(h) } != 0 {
                        h
                    } else {
                        mini
                    },
                    "Enregistrer une image de tout l’écran principal dans le dossier médias ?",
                ) {
                    let path = self.root.join("medias").join(format!("{}.png", stamp()));
                    if let Some(ctrl) = &self.rec {
                        ensure!(!ctrl.paused.load(Relaxed), "Reprends la capture d’abord.");
                        ctrl.photo.store(true, Relaxed);
                        self.control_sound("21-capture-ecran");
                        return Ok(());
                    }
                    ensure!(
                        !capture::blocked(&self.store.prefs.exclusions),
                        "Une fenêtre exclue est ouverte."
                    );
                    capture::screenshot(&path)?;
                    self.ui_sound("21-capture-ecran");
                    self.status = format!("Image enregistrée · {}", path.display());
                }
            }
            "cancel" => {
                self.cancel.store(true, Relaxed);
                edit::stop();
                self.status = "Annulation demandée…".into()
            }
            "details" => host::message(h, &self.status),
            "folder" => host::folder(h, &self.root.join("medias")),
            "page" => {
                self.media_filter = 0;
                if matches!(param, "all" | "home") && !self.busy {
                    if let Some(i) = self.store.recent_media().first().map(|(i, _)| *i) {
                        self.select(i);
                        self.tab = 1;
                    }
                }
                self.detail = None;
                if matches!(param, "open" | "urgent" | "tasks") {
                    self.planner = Planner::List;
                }
                self.task_filter = match param {
                    "open" => 1,
                    "urgent" => 2,
                    _ => 0,
                };
                self.page = match param {
                    "dashboard" => Page::Dashboard,
                    "rec" | "capture" | "record" => Page::Record,
                    "edit" => Page::Edit,
                    "tasks" | "open" | "urgent" => Page::Tasks,
                    // Mémoire IA is now the assistant, which also reads the meetings.
                    "memory" | "chat" => Page::Chat,
                    "prefs" => Page::Settings,
                    "export" | "edit-export" => Page::Export,
                    _ => Page::Home,
                };
                self.scroll = 0;
                self.list_scroll = 0;
                self.query.clear();
                self.answer.clear();
                self.passages.clear();
                if self.page == Page::Edit {
                    self.timeline()
                }
                if self.page == Page::Chat {
                    self.scroll = i32::MAX / 2;
                    self.pending_edit = Some("chat".into());
                }
            }
            _ if self.busy => {
                self.status = "Une opération est en cours. Attends ou annule le traitement.".into();
            }
            "backup" | "recover" => {
                let make = cmd == "backup";
                if let Some(path) = host::file(
                    h,
                    if make { "zip" } else { "" },
                    if make { "Bibliotheque.zip" } else { "" },
                ) {
                    let root = self.root.clone();
                    let question = "Restaurer une copie séparée et l’ouvrir au prochain démarrage ? La bibliothèque actuelle sera conservée.";
                    if make {
                        ensure!(!path.starts_with(&root), "Choisis un dossier extérieur.");
                        let snapshot = self.store.clone();
                        self.job(move |_, _| {
                            archive::backup(snapshot, &path)?;
                            Ok(Done::Ok("Sauvegarde créée".into()))
                        });
                    } else if host::confirm(h, question) {
                        let base = root.parent().context("Dossier")?.to_owned();
                        self.job(move |_, _| {
                            let dir = archive::restore(&path, &base)?;
                            let name = dir.file_name().context("Dossier de restauration")?;
                            fs::write(base.join("bibliotheque.txt"), name.to_string_lossy().as_bytes())?;
                            Ok(Done::Ok("Copie vérifiée. Redémarre pour ouvrir la restauration.".into()))
                        });
                    }
                }
            }
            "original" => {
                if host::confirm(
                    h,
                    "Rouvrir la bibliothèque initiale au prochain lancement ?",
                ) {
                    fs::write(
                        self.root
                            .parent()
                            .context("Dossier")?
                            .join("bibliotheque.txt"),
                        "Rust",
                    )?;
                    self.status = "Redémarre pour changer de bibliothèque.".into();
                }
            }
            "snap-settings" => {
                let p = &mut self.store.prefs;
                if let Some(choice) = host::choose(
                    h,
                    &[
                        "Manuel uniquement",
                        "Périodique",
                        "Changement de scène",
                        "Fenêtre active",
                        "Exclusions par titre",
                        "Seuil de scène",
                    ],
                    Some(p.snapshots),
                ) {
                    match choice {
                        4 => {
                            if let Some(t) = host::input(
                                h,
                                "Titres à exclure des PNG, séparés par des virgules",
                                &p.exclusions,
                                false,
                            ) {
                                p.exclusions = t;
                            }
                        }
                        5 => {
                            if let Some(t) = host::input(
                                h,
                                "Distance visuelle · 0 à 63",
                                &p.distance.to_string(),
                                false,
                            ) {
                                p.distance = t.parse::<u32>()?.min(63);
                            }
                        }
                        1 => {
                            if let Some(t) = host::input(
                                h,
                                "Intervalle en secondes · 5 à 3600",
                                &p.interval.to_string(),
                                false,
                            ) {
                                p.interval = t.parse::<u64>()?.clamp(5, 3600);
                                p.snapshots = 1;
                            }
                        }
                        _ => p.snapshots = choice,
                    }
                    self.save()?;
                }
            }
            "enqueue" => {
                ensure!(
                    self.installed.0,
                    "Prépare Whisper et FFmpeg dans Paramètres."
                );
                let mut count = 0;
                for (i, _) in self.selectable() {
                    let m = &mut self.store.meetings[i];
                    if m.media.is_some() && m.transcript.is_empty() && m.state != "En file" {
                        m.state = "En file".into();
                        count += 1;
                    }
                }
                self.save()?;
                self.status = format!("{count} réunion(s) en file");
            }
            "tray" => {
                ensure!(host::tray(h, true), "Zone de notification indisponible.");
                unsafe {
                    host::show(h, false);
                    host::show(mini, false);
                }
            }
            "orphans" => {
                let root = self.root.clone();
                let paths: Vec<_> = self
                    .store
                    .meetings
                    .iter()
                    .filter_map(|m| m.media.clone())
                    .collect();
                self.job(move |_, _| {
                    let mut list = vec![];
                    for entry in fs::read_dir(root.join("medias"))? {
                        let f = entry?.path();
                        if f.extension().is_some_and(|e| e == "wav")
                            && f.file_stem().is_some_and(|s| {
                                s.to_string_lossy()
                                    .chars()
                                    .all(|c| c.is_ascii_digit() || c == '-')
                            })
                            && !paths.contains(&f)
                            && !paths.contains(&f.with_extension("mp4"))
                            && f.metadata()?.len() > 44
                        {
                            list.push(f);
                        }
                    }
                    Ok(Done::Recovered(list))
                });
            }
            "diagnose" => {
                let [mic, pc] = capture::diagnose(true, true)?;
                let storage = capture::check_storage(&self.root.join("medias"))
                    .err()
                    .map(|e| format!("{e:#}"));
                let line = |v: Option<String>| v.unwrap_or_else(|| "OK".into());
                self.ff = engines::local_ffmpeg();
                let video = if self.ff.is_some() {
                    "FFmpeg détecté"
                } else {
                    "FFmpeg à installer"
                };
                let report = format!(
                    "Microphone · {}\nSon du PC · {}\nÉcriture WAV · {}\nVidéo · {video}\n\nTest sans enregistrer de son réel.",
                    line(mic), line(pc), line(storage)
                );
                host::message(h, &report);
            }
            "pc" => self.pc = !self.pc,
            "video" => self.video = !self.video,
            "clean" => self.clean = !self.clean,
            "dayhome" => return self.act(&format!("day:{}", Local::now().date_naive())),
            "decision" => return self.act(&format!("select:{n}")),
            "media-filter" => {
                self.media_filter = n.min(2) as u8;
                self.list_scroll = 0;
                self.query.clear();
                self.select_first_result();
            }
            "select" => {
                if self.page != Page::Home {
                    self.query.clear();
                    self.media_filter = 0;
                    self.list_scroll = 0;
                }
                self.detail = None;
                self.select(n);
                if self.m().media.is_some() {
                    self.tab = 1;
                }
                self.page = Page::Home
            }
            "tab" => {
                self.tab = n;
                self.scroll = 0
            }
            "theme" => self.store.prefs.dark = !self.store.prefs.dark,
            "compact" | "expand-side" => {
                self.compact = !self.compact;
                self.scroll = 0;
            }
            "order" => {
                self.task_sort = n;
                self.scroll = 0;
            }
            "priority" => {
                let (m, j) = param.split_once(':').context("Tâche introuvable")?;
                let old = self.detail;
                self.detail = Some((m.parse()?, j.parse()?));
                let result = self.planning_command("plan", "priority");
                self.detail = old;
                result?;
            }
            "filter" => {
                self.task_filter = n;
                self.scroll = 0;
            }
            "planner" | "day" | "month" | "task" | "plan" | "notebook" | "kanban" => {
                self.planning_command(cmd, param)?
            }
            "restore" => {
                let m = &mut self.store.meetings[i];
                let choices: Vec<_> = m
                    .history
                    .iter()
                    .map(|b| {
                        format!(
                            "{} · {} · {}",
                            b.saved,
                            b.brief.language,
                            b.brief.summary.chars().take(45).collect::<String>()
                        )
                    })
                    .collect();
                if let Some(idx) = host::choose(h, &choices, None) {
                    let question = "Restaurer cette version du brief ? La transcription actuelle restera inchangée. Vérifie les citations et les tâches après restauration.";
                    if host::confirm(h, question) {
                        m.restore(idx)?;
                        self.tab = 0;
                        self.scroll = 0;
                    }
                }
            }
            "mini-auto" => self.store.prefs.mini = !self.store.prefs.mini,
            "voice-heard" => self.notify("« NoteAI » · je t’écoute", 3),
            "voice-help" => host::message(h, crate::platform::voice::HELP),
            // An order of the voice listener: « said:start », « said:wait »…
            "said" => self.voice_order(param)?,
            "voice-later" => {
                self.store.prefs.voice_hint_hidden = true;
                self.save()?;
            }
            "voice" => {
                let on = !crate::platform::voice::enabled();
                if on
                    && !host::confirm(
                        self.main,
                        "Dis « NoteAI » pour ouvrir NoteAI, même fermé. Une petite écoute démarre avec Windows et garde le micro ouvert : Windows affiche l’icône du micro en permanence. La reconnaissance reste sur ce PC, rien n’est enregistré ni envoyé.",
                    )
                {
                    return Ok(());
                }
                crate::platform::voice::set(on)?;
                self.notify(
                    if on {
                        "Dis « NoteAI » pour ouvrir NoteAI"
                    } else {
                        "Lancement à la voix désactivé"
                    },
                    if on { 1 } else { 2 },
                );
            }
            "voice-spoken" => {
                self.store.prefs.spoken = !self.store.prefs.spoken;
                self.save()?;
            }
            "ui-sounds" => {
                self.store.prefs.ui_sounds = !self.store.prefs.ui_sounds;
                self.save()?;
                self.ui_sound("02-interrupteur-actif");
            }
            "capture-sounds" => {
                if self.store.prefs.capture_sounds || host::confirm(h,
                    "Activer les sons de commande pendant l’enregistrement ? Ils peuvent être captés par le micro ou la piste Son du PC.") {
                    self.store.prefs.capture_sounds = !self.store.prefs.capture_sounds;
                    self.save()?;
                }
            }
            "countdown" => {
                self.store.prefs.countdown = !self.store.prefs.countdown;
                self.save()?;
            }
            "silence-stop" | "max-duration" => {
                let silence = cmd == "silence-stop";
                let values: &[u64] = if silence {
                    &[0, 5, 10, 15, 30, 60]
                } else {
                    &[0, 30, 60, 90, 120, 180]
                };
                let labels = values
                    .iter()
                    .map(|&v| match v {
                        0 if silence => "Jamais".to_string(),
                        0 => "Sans limite".to_string(),
                        v if !silence && v >= 60 && v % 60 == 0 => format!("{} h", v / 60),
                        v if !silence && v > 60 => format!("{} h {}", v / 60, v % 60),
                        v => format!("{v} min"),
                    })
                    .collect::<Vec<_>>();
                let p = &mut self.store.prefs;
                let current = if silence {
                    p.silence_stop
                } else {
                    p.max_minutes
                };
                let at = values.iter().position(|&v| v == current);
                if let Some(k) = host::choose(h, &labels, at) {
                    if silence {
                        p.silence_stop = values[k];
                    } else {
                        p.max_minutes = values[k];
                    }
                    self.save()?;
                }
            }
            "microphone" => {
                let list = capture::microphones()?;
                let mut labels = vec!["Micro par défaut de Windows".to_string()];
                labels.extend(list.iter().map(|(_, name)| name.clone()));
                let p = &mut self.store.prefs;
                let at = if p.microphone.is_empty() {
                    Some(0)
                } else {
                    list.iter()
                        .position(|(id, _)| *id == p.microphone)
                        .map(|i| i + 1)
                };
                if let Some(k) = host::choose(h, &labels, at) {
                    if k == 0 {
                        p.microphone.clear();
                        p.microphone_name.clear();
                    } else {
                        let (id, name) = list[k - 1].clone();
                        p.microphone = id;
                        p.microphone_name = name;
                    }
                    capture::use_microphone(&p.microphone);
                    self.save()?;
                }
            }
            "lang" if matches!(param, "ary" | "fr" | "en" | "mix") => {
                self.store.prefs.lang = param.into();
                for m in &mut self.store.meetings {
                    if m.demo && m.id == "demo-atlas" {
                        m.brief = Some(data::example(param));
                        m.title = "Studio Atlas".into();
                    }
                }
                if self.page == Page::Home {
                    self.scroll = 0;
                }
                self.status = if param == "mix" {
                    "Mixte · le brief suit les langues de la conversation."
                } else {
                    "Langue enregistrée · les citations restent dans la langue originale."
                }
                .into();
            }
            "speech" => self.store.prefs.speech = param.into(),
            "script" if matches!(param, "latin" | "arabic") => {
                self.store.prefs.darija_script = param.into();
                self.status = if param == "latin" {
                    "Darija en lettres latines · les mots français restent en français."
                } else {
                    "Darija en lettres arabes."
                }
                .into();
            }
            "speech-language" => {
                let common = &speech::LANGUAGES[..21];
                let mut choices: Vec<_> = common.iter().map(|(_, label)| *label).collect();
                choices.push("Rechercher une autre langue…");
                let current = common
                    .iter()
                    .position(|(key, _)| *key == self.store.prefs.speech);
                if let Some(index) = host::choose(h, &choices, current) {
                    if let Some((code, _)) = common.get(index) {
                        self.act(&format!("speech:{code}"))?;
                    } else if let Some(query) = host::input(
                        h,
                        "Nom de la langue ou code (ex. sw pour Swahili)",
                        "",
                        false,
                    ) {
                        let query = query.trim().to_lowercase();
                        let matches: Vec<_> = speech::LANGUAGES
                            .iter()
                            .filter(|(code, label)| {
                                *code == query || label.to_lowercase().contains(&query)
                            })
                            .collect();
                        ensure!(!matches.is_empty(), "Langue introuvable. Le mode Automatique peut la détecter si Whisper la prend en charge.");
                        let labels: Vec<_> = matches
                            .iter()
                            .map(|(code, label)| format!("{label} · {code}"))
                            .collect();
                        if let Some(index) = host::choose(h, &labels, None) {
                            self.act(&format!("speech:{}", matches[index].0))?;
                        }
                    }
                }
            }
            "mode" => self.store.prefs.mode = param.into(),
            "field" => {
                let p = &mut self.store.prefs;
                let glossary = "Lexique · un terme ou une correction par ligne (forme entendue => correction)";
                let (title, value) = match param {
                    "owner" => ("Ton nom et tes alias séparés par des virgules", &mut p.owner),
                    "context" => ("Contexte professionnel de tes réunions", &mut p.context),
                    _ => (glossary, &mut p.glossary),
                };
                if let Some(t) = host::input(h, title, value, param != "owner") {
                    *value = t;
                }
            }
            "forget" => {
                if host::confirm(
                    h,
                    "Effacer les échanges IA enregistrés dans cette bibliothèque ?",
                ) {
                    self.exchanges.clear();
                    self.store.messages.clear();
                    self.query.clear();
                    self.answer.clear();
                    self.passages.clear();
                    self.save()?;
                }
            }
            "related" => {
                let (mi, j) = param.split_once(':').context("Capture")?;
                self.select(mi.parse()?);
                return self.act(&format!("view-image:{j}"));
            }
            "minimum" => {
                if let Some(t) = host::input(
                    h,
                    "Nombre minimum de mots pour le brief · 3 à 200",
                    &self.store.prefs.minimum.to_string(),
                    false,
                ) {
                    self.store.prefs.minimum = t.parse::<usize>()?.clamp(3, 200);
                    self.save()?;
                }
            }
            "correct" => {
                let m = &mut self.store.meetings[i];
                let v = m.items.get_mut(n).context("Segment absent")?;
                ensure!(v.kind == "segment", "Aucun segment");
                if let Some(text) = host::input(
                    h,
                    "Corriger le passage et réinitialiser le montage et le brief",
                    v.corrected.as_ref().unwrap_or(&v.text),
                    true,
                ) {
                    let question = "Recréer le montage depuis les segments corrigés ? Les coupes seront réinitialisées.";
                    if host::confirm(h, question) {
                        v.corrected = Some(text);
                        m.transcript = m.segment_text();
                        m.clips = edit::clips(&m.transcript);
                        m.preserve_accepted();
                        m.replace_brief(None);
                        self.save()?;
                    }
                }
            }
            "image-task" | "remove-image" | "view-image" => {
                let m = &mut self.store.meetings[i];
                let image = m.items.get(n).context("Image absente")?.clone();
                let path = image.file.context("PNG absent")?;
                ensure!(
                    image.kind == "capture"
                        && path.extension().is_some_and(|e| e == "png")
                        && path.canonicalize()?.parent()
                            == Some(self.root.join("medias").canonicalize()?.as_path()),
                    "Image hors de la bibliothèque."
                );
                let question = "Supprimer ce PNG et son index OCR ? Les extraits déjà copiés dans les tâches et archives seront conservés.";
                match cmd {
                    "view-image" => host::folder(h, &path),
                    "image-task" => {
                        if let Some(title) = host::input(h, "Nouvelle tâche depuis la capture", "", false) {
                            m.add_task(&title, "", "")?;
                            let task = m.manual.last_mut().context("Tâche absente")?;
                            task.evidence = format!("Capture {} · {}", clock(image.start as f64 / 1000.), image.text);
                            m.items[n].links.push(task.id.clone());
                            self.save()?;
                        }
                    }
                    _ => {
                        if host::confirm(h, question) {
                            fs::remove_file(path)?;
                            m.items.remove(n);
                            self.save()?;
                        }
                    }
                }
            }
            "metadata" => {
                let m = &mut self.store.meetings[i];
                if let Some(k) = host::choose(h, &["Projet", "Série", "Participants"], None) {
                    let initial = [
                        m.project.clone(),
                        m.series.clone(),
                        m.participants.join(", "),
                    ];
                    if let Some(t) = host::input(
                        h,
                        ["Projet", "Série", "Participants séparés par des virgules"][k],
                        &initial[k],
                        false,
                    ) {
                        match k {
                            0 => m.project = t.trim().into(),
                            1 => m.series = t.trim().into(),
                            _ => {
                                m.participants = t
                                    .split(',')
                                    .map(str::trim)
                                    .filter(|s| !s.is_empty())
                                    .map(str::to_string)
                                    .collect()
                            }
                        }
                        self.save()?;
                    }
                }
            }
            "questions" => {
                let labels: Vec<_> = self
                    .exchanges
                    .iter()
                    .map(|e| e.question.chars().take(80).collect::<String>())
                    .collect();
                if let Some(k) = host::choose(h, &labels, None) {
                    self.show_exchange(self.exchanges[k].clone());
                }
            }
            "assistant-save" => {
                ensure!(!self.answer.is_empty(), "Pose d’abord une question.");
                if host::confirm(h, "Créer une note avec la réponse et ses sources ?") {
                    self.apply_dictation(
                        crate::platform::voice::Dictation::Note(self.answer.clone()),
                        None,
                    )?;
                }
            }
            "ask" | "ask-followup" if self.page == Page::Memory => {
                if let Some(input) = host::input(
                    h,
                    if cmd == "ask-followup" {
                        "Continuer sur les mêmes réunions"
                    } else {
                        "Écris une question ou une commande"
                    },
                    "",
                    true,
                ) {
                    let input = input.trim();
                    if !input.is_empty() {
                        self.assistant_input(input, cmd == "ask-followup")?;
                    }
                }
            }
            "find" | "ask" | "ask-session" => {
                let memory = self.page == Page::Memory;
                if let Some(q) = host::input(
                    h,
                    if cmd == "ask-session" {
                        "Question sur les notes et la transcription de cette page"
                    } else if memory {
                        "Question ou mots-clés"
                    } else {
                        "Rechercher dans les titres et transcriptions"
                    },
                    &self.query,
                    false,
                ) {
                    self.query = q;
                    if cmd == "find" {
                        self.select_first_result();
                    }
                    self.list_scroll = 0;
                    self.scroll = 0;
                    self.answer.clear();
                    self.passages.clear();
                    if cmd != "find" && !self.query.trim().is_empty() {
                        let t = self.query.clone();
                        let sources = if cmd == "ask-session" {
                            let text = self.session_sources(&t)?;
                            ensure!(
                                !text.is_empty(),
                                "Ajoute d’abord des notes ou une transcription sur cette page."
                            );
                            self.page = Page::Memory;
                            text
                        } else {
                            data::sources(&self.store, &t)
                        };
                        ensure!(!sources.trim().is_empty(), "Aucun extrait trouvé.");
                        self.voice_asked = false;
                        self.ask_job(t, sources, None);
                    }
                }
            }
            "new" => {
                if let Some(title) = host::input(h, "Nouvelle réunion · titre", "", false) {
                    if !title.trim().is_empty() {
                        self.add(&title, "", None)?;
                        self.tab = 1;
                    }
                }
            }
            "meeting-options" => {
                let choices = [
                    "Renommer la réunion",
                    "Créer une note indépendante avec les tâches validées",
                    "Ouvrir l’enregistrement complet",
                    "Supprimer la réunion de la bibliothèque",
                ];
                match host::choose(h, &choices, None) {
                    Some(0) => self.act("rename")?,
                    Some(1) => self.act("meeting-note")?,
                    Some(2) => self.act("media-open")?,
                    Some(3) => self.act("remove-meeting")?,
                    _ => {}
                }
            }
            "remove-meeting" => {
                ensure!(
                    i < self.store.meetings.len() && !self.m().demo,
                    "Réunion indisponible."
                );
                let question = format!(
                    "Retirer « {} », sa transcription et ses tâches de la bibliothèque ? Les fichiers audio et vidéo et les notes indépendantes seront conservés.",
                    self.m().title
                );
                if host::confirm(h, &question) {
                    let before = self.store.clone();
                    self.store.remove_meeting(i)?;
                    if let Err(e) = self.save() {
                        self.store = before;
                        return Err(e);
                    }
                    self.select(0);
                    self.detail = None;
                    self.media_filter = 0;
                    self.list_scroll = 0;
                    self.query.clear();
                    self.page = Page::Home;
                    self.status = "Réunion retirée · fichiers conservés sur ce PC".into();
                }
            }
            "meeting-note" => {
                let doc = self.store.meeting_note(i)?;
                self.save()?;
                self.documents_command("doc", &doc.to_string())?;
                self.status = "Note indépendante · les cases ne modifient pas Mes tâches".into();
            }
            "media-open" => {
                self.deck = Default::default();
                let path = self.m().media.as_ref().context("Aucun média associé")?;
                ensure!(
                    path.is_file()
                        && path.extension().is_some_and(|e| matches!(
                            e.to_string_lossy().to_ascii_lowercase().as_str(),
                            "mp4" | "wav" | "mp3" | "m4a" | "webm" | "mkv" | "ogg" | "flac" | "mov"
                        )),
                    "Fichier introuvable ou format non pris en charge"
                );
                host::folder(h, path);
            }
            "deck" | "jump-slot" => self.deck_command(param)?,
            "rename" => {
                if let Some(title) = host::input(h, "Titre de la réunion", &self.m().title, false)
                {
                    if !title.trim().is_empty() {
                        self.store.meetings[i].title = title
                    }
                }
            }
            "import" => {
                if let Some(path) = host::file(h, "", "") {
                    let title = path
                        .file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                    let ext = path
                        .extension()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_lowercase();
                    if ext == "ics" {
                        ensure!(path.metadata()?.len() < 10_000_000, "Calendrier volumineux");
                        let mut count = 0;
                        for m in calendar::parse(&fs::read_to_string(path)?)? {
                            if !self.store.meetings.iter().any(|v| v.id == m.id) {
                                self.store.meetings.insert(0, m);
                                count += 1;
                            }
                        }
                        self.save()?;
                        self.select(0);
                        self.page = Page::Home;
                        self.status = format!("{count} réunion(s) importée(s)");
                    } else if ["txt", "vtt", "srt", "md"].contains(&ext.as_str()) {
                        ensure!(
                            path.metadata()?.len() < 10_000_000,
                            "Fichier texte trop volumineux."
                        );
                        let text = fs::read_to_string(&path)?;
                        self.add(&title, text.trim_start_matches('\u{feff}'), None)?;
                        self.tab = 1
                    } else {
                        ensure!(
                            [
                                "mp4", "webm", "mov", "mkv", "avi", "m4a", "wav", "mp3", "flac",
                                "ogg", "opus", "aac"
                            ]
                            .contains(&ext.as_str()),
                            "Format non pris en charge."
                        );
                        let dest = self
                            .root
                            .join("medias")
                            .join(format!("{}.{}", stamp(), ext));
                        fs::copy(&path, &dest)?;
                        self.add(&title, "", Some(dest))?;
                        self.store.meetings[0].capture_source = "Import".into();
                        self.save()?;
                        self.tab = 1;
                    }
                }
            }
            "paste" => {
                if let Some(t) = host::input(
                    h,
                    "Transcription · enregistrer réinitialise le montage et le brief",
                    &self.m().transcript,
                    true,
                ) {
                    if t != self.m().transcript && !t.trim().is_empty() {
                        if self.m().demo {
                            self.add("Ma réunion", &t, None)?;
                        } else {
                            let m = &mut self.store.meetings[i];
                            m.items.retain(|v| v.kind != "segment");
                            m.transcript = t;
                            m.clips = edit::clips(&m.transcript);
                            m.preserve_accepted();
                            m.replace_brief(None);
                            self.select(i)
                        }
                        self.tab = 1;
                    }
                }
            }
            "prepare" => self.job(|tx, c| {
                engines::ensure_audio(&mut |s| note(&tx, s), &c)?;
                engines::ensure_ollama(&mut |s| note(&tx, s), &c)?;
                Ok(Done::Ok("Moteurs prêts".into()))
            }),
            "ff" => self.job(|tx, c| {
                engines::ensure_ffmpeg(&mut |s| note(&tx, s), &c)?;
                Ok(Done::Ok("FFmpeg prêt".into()))
            }),
            "transcribe" | "analyze" => {
                ensure!(!self.m().demo, "Crée ou importe une réunion personnelle.");
                if cmd == "transcribe" || self.m().transcript.is_empty() {
                    let path = self
                        .m()
                        .media
                        .clone()
                        .context("Importe un média ou ajoute du texte.")?;
                    let engine = if cmd == "transcribe" {
                        use speech::optional::Engine;
                        let options: Vec<_> = Engine::ALL
                            .iter()
                            .map(|engine| {
                                if engine.ready() {
                                    engine.label().to_owned()
                                } else {
                                    format!("{} · à installer", engine.label())
                                }
                            })
                            .collect();
                        // fihrIA keeps French words in Latin script inside darija (see docs/STT.md):
                        // it is proposed first for darija and Mix Maroc when installed.
                        let language = &self.store.prefs.speech;
                        let preferred = Some(Engine::Fihria)
                            .filter(|e| e.ready() && e.accepts(language) && language != "auto")
                            .and_then(|e| Engine::ALL.iter().position(|x| *x == e))
                            .unwrap_or(0);
                        let Some(index) = host::choose(h, &options, Some(preferred)) else {
                            return Ok(());
                        };
                        let engine = Engine::ALL[index];
                        if !engine.ready() {
                            host::message(
                                h,
                                &format!(
                                    "{} n’est pas encore installé.\n\nDepuis le dossier de NoteAI, ouvre PowerShell et lance :\n.\\scripts\\install-stt.ps1 -Engine {}\n\nWhisper reste disponible pendant le téléchargement.",
                                    engine.label(),
                                    engine.id()
                                ),
                            );
                            return Ok(());
                        }
                        ensure!(engine.accepts(&self.store.prefs.speech),
                            "Ce moteur est spécialisé en darija. Choisis Mix Maroc dans Réglages ou sélectionne Whisper.");
                        engine
                    } else {
                        speech::optional::Engine::Whisper
                    };
                    if self.m().transcript.is_empty()||host::confirm(h,"Remplacer le texte, les coupes et le brief après une transcription réussie ?"){
                        self.transcribe_with(path,cmd=="analyze",engine);
                    }
                } else {
                    self.analyze()
                }
            }
            "clip" => self.clip = n,
            "seek" => {
                if let Some(hit) = self.hits.iter().find(|it| it.id == "seek") {
                    let t = self.total * (self.seek_x - hit.r[0]) as f64 / hit.r[2] as f64;
                    self.clip = self
                        .m()
                        .clips
                        .iter()
                        .rposition(|x| x.start <= t)
                        .unwrap_or(0);
                    self.scroll = (self.clip as i32 * 78).min(self.max_scroll)
                }
            }
            "evidence" => {
                let (mi, j) = param.split_once(':').context("Source")?;
                let m = self
                    .store
                    .meetings
                    .get(mi.parse::<usize>()?)
                    .context("Réunion introuvable")?;
                let v = m
                    .items
                    .get(j.parse::<usize>()?)
                    .context("Source indisponible")?;
                let start = v.start as f64 / 1000.;
                let end = v.end.map_or(start + 10., |ms| ms as f64 / 1000.);
                let media = m.media.clone().context("Média absent")?;
                let ff = self.ff.clone();
                self.job(move |_, _| {
                    edit::play(&media, start, end, ff.as_deref())?;
                    Ok(Done::Ok("Extrait lu".into()))
                });
            }
            "play" | "listen" | "full" => {
                let m = self.m();
                let path = m
                    .media
                    .clone()
                    .context("Aucun média associé à cette réunion.")?;
                let mut ix = self.clip;
                if cmd == "listen" {
                    let a = m
                        .brief
                        .as_ref()
                        .and_then(|b| b.actions.get(n))
                        .context("Cette tâche n’existe plus dans le compte rendu.")?;
                    ix = m
                        .clips
                        .iter()
                        .position(|c| c.text.contains(&a.evidence))
                        .context("Aucun repère exact pour cette citation.")?;
                }
                let clips = m.clips.clone();
                let total = self.total;
                let full = cmd == "full";
                let ff = self.ff.clone();
                let start = clips.get(ix).map(|c| c.start).unwrap_or(0.);
                let end = clips.get(ix + 1).map(|c| c.start).unwrap_or(0.);
                self.playing = true;
                self.job(move |_, _| {
                    if full && !clips.is_empty() {
                        edit::play_montage(&path, &clips, total, ff.as_deref())?
                    } else {
                        edit::play(&path, start.max(0.), end, ff.as_deref())?
                    }
                    Ok(Done::Ok("Lecture terminée".into()))
                });
                self.status = "Lecture…".into();
            }
            "editline" | "cut" | "undo" | "redo" if self.page == Page::Edit => {
                let m = &mut self.store.meetings[i];
                ensure!(!m.demo, "Exemple en lecture seule.");
                if cmd == "undo" || cmd == "redo" {
                    let (a, b) = if cmd == "undo" {
                        (&mut self.history, &mut self.redo)
                    } else {
                        (&mut self.redo, &mut self.history)
                    };
                    if let Some(v) = a.pop() {
                        b.push(std::mem::replace(&mut m.clips, v));
                        m.replace_brief(None)
                    }
                } else {
                    let mut lines = m.clips.clone();
                    let line = lines
                        .get_mut(self.clip)
                        .context("Sélectionne un passage.")?;
                    if cmd == "cut" {
                        ensure!(line.start >= 0., "Un repère temporel est nécessaire.");
                        line.drop = !line.drop;
                        ensure!(
                            lines.iter().any(|c| !c.drop && !c.text.is_empty()),
                            "Conserve au moins un passage."
                        )
                    } else if let Some(t) = host::input(
                        h,
                        "Corriger le passage sans modifier l’audio",
                        &line.text,
                        true,
                    ) {
                        line.text = t;
                    } else {
                        return Ok(());
                    }
                    self.history.push(std::mem::replace(&mut m.clips, lines));
                    if self.history.len() > 30 {
                        self.history.remove(0);
                    }
                    self.redo.clear();
                    m.preserve_accepted();
                    m.replace_brief(None);
                }
                self.status = "Montage enregistré · génère à nouveau le brief.".into();
            }
            "review" | "add-task" | "manage" | "status" | "done" => {
                self.task_command(cmd, param)?
            }
            "export" => {
                let ext = match param {
                    "week" | "agenda" | "direction" => "docx",
                    "mail" => "txt",
                    v => v,
                };
                if let Some(path) = host::file(h, ext, &format!("NoteAI-{param}.{ext}")) {
                    ensure!(
                        !path.starts_with(&self.root)
                            && !self
                                .store
                                .meetings
                                .iter()
                                .any(|m| m.media.as_ref() == Some(&path)),
                        "Choisis une copie hors du dossier de travail."
                    );
                    if ["wav", "mp4", "mp3", "srt", "txt"].contains(&param) {
                        let media = self.m().media.clone().unwrap_or_default();
                        let clips = self.m().clips.clone();
                        let ff = self.ff.clone();
                        let clean = self.clean;
                        self.job(move |_, _| {
                            edit::export(&media, &path, &clips, ff.as_deref(), clean)?;
                            Ok(Done::Ok(format!("Exporté · {}", path.display())))
                        })
                    } else {
                        let snapshot = self.store.clone();
                        let kind = param.to_string();
                        self.job(move |_, _| {
                            data::export(&snapshot, i, &path, &kind)?;
                            Ok(Done::Ok(format!("Exporté · {}", path.display())))
                        });
                    }
                }
            }
            "copy" => {
                host::copy(
                    h,
                    &if self.page == Page::Memory {
                        self.answer.clone()
                    } else {
                        edit::text(&self.m().clips)
                    },
                )?;
                self.status = "Texte copié".into();
            }
            _ => (),
        }
        if dirty {
            self.save()?;
        }
        Ok(())
    }
}
