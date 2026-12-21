use super::*;
use std::collections::BTreeSet;

type Selection = BTreeSet<(usize, usize)>;

impl Studio {
    pub(crate) fn task_visible(&self, m: &Meeting, a: &ai::Action, state: &str) -> bool {
        if self.planner == Planner::Agenda {
            return state != "Terminé";
        }
        match self.task_filter {
            1 => state != "Terminé",
            2 => {
                state != "Terminé"
                    && (matches!(state, "En retard" | "Urgent")
                        || m.plan(a).priority == Priority::Urgent)
            }
            3 => state == "Terminé",
            _ => true,
        }
    }

    pub(crate) fn selectable(&self) -> Selection {
        let mut ids = Selection::new();
        match self.page {
            Page::Pages => ids.extend(self.store.tree().into_iter().map(|(i, _)| (i, 0))),
            Page::Trash => ids.extend(
                self.store
                    .pages
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.trashed)
                    .map(|(i, _)| (i, 0)),
            ),
            Page::Home => ids.extend(
                self.store
                    .recording_matches(self.media_filter, &self.query)
                    .into_iter()
                    .filter(|(_, m)| !m.demo)
                    .map(|(i, _)| (i, 0)),
            ),
            Page::Tasks
                if self.detail.is_none()
                    && matches!(
                        self.planner,
                        Planner::List | Planner::Board | Planner::Agenda
                    ) =>
            {
                for (i, m) in self
                    .store
                    .meetings
                    .iter()
                    .chain([&self.store.personal])
                    .enumerate()
                    .filter(|(_, m)| !m.demo)
                {
                    for (j, a) in m.actions().enumerate() {
                        if self.task_visible(m, a, &status(m, a)) {
                            ids.insert((i, j));
                        }
                    }
                }
            }
            _ => (),
        }
        ids
    }

    pub(super) fn confirm_purge(&mut self, ids: &[usize]) -> Result<()> {
        ensure!(!self.busy, "Attends la fin du traitement.");
        ensure!(
            !ids.is_empty()
                && ids
                    .iter()
                    .all(|&i| self.store.pages.get(i).is_some_and(|p| p.trashed)),
            "Sélection expirée."
        );
        let what = if ids.len() == 1 {
            format!("« {} »", self.store.pages[ids[0]].display_name())
        } else {
            format!("{} notes sélectionnées", ids.len())
        };
        self.ui_sound("16-alerte");
        if host::confirm_purge(self.main,&format!("{what}\n\nSuppression irréversible de la base locale. Les sous-pages non sélectionnées restent dans la corbeille. Les réunions et fichiers sont conservés.")){
 self.store.purge_notes(&self.root,ids)?;
 for &id in ids.iter().rev(){
 self.desktop.forget_page(id);
 self.doc=match self.doc.cmp(&id){std::cmp::Ordering::Equal=>0,std::cmp::Ordering::Greater=>self.doc-1,_=>self.doc};
 }
 self.finish_bulk(format!("Suppression définitive · {} élément(s)",ids.len()));
 self.ui_sound("11-note-supprimer");
 }
        Ok(())
    }

    fn finish_bulk(&mut self, message: String) {
        self.picked.clear();
        self.pending_edit = None;
        self.key_focus.clear();
        self.hover.clear();
        self.hits.clear();
        self.scroll = 0;
        self.list_scroll = 0;
        self.status = message;
    }

    pub(super) fn bulk_command(&mut self, action: &str) -> Result<()> {
        ensure!(!self.busy, "Attends la fin du traitement.");
        let visible = self.selectable();
        self.picked.retain(|k| visible.contains(k));
        match action {
            "all" => {
                self.picked = visible;
                return Ok(());
            }
            "none" => {
                self.picked.clear();
                return Ok(());
            }
            _ => (),
        }
        if let Some(raw) = action.strip_prefix("pick:") {
            let (i, j) = raw.split_once(':').context("Sélection inconnue")?;
            let k = (i.parse()?, j.parse()?);
            ensure!(visible.contains(&k), "Cet élément n’est plus visible.");
            if !self.picked.remove(&k) {
                self.picked.insert(k);
            }
            return Ok(());
        }
        if action == "empty" && self.page == Page::Trash {
            return self.confirm_purge(&visible.iter().map(|k| k.0).collect::<Vec<_>>());
        }
        let n = self.picked.len();
        if n == 0 {
            return Ok(());
        }
        let removing = matches!(action, "delete" | "archive");
        if self.page == Page::Trash && action == "delete" {
            return self.confirm_purge(&self.picked.iter().map(|k| k.0).collect::<Vec<_>>());
        }
        if removing {
            let question=match self.page{
 Page::Pages=>format!("Déplacer {n} note(s) dans la corbeille ? Les sous-pages seront masquées avec leur parent. Tu pourras les restaurer."),
 Page::Home=>format!("Retirer {n} réunion(s), leurs transcriptions et leurs tâches ? Les fichiers audio et vidéo et les notes indépendantes seront conservés."),
 Page::Tasks=>format!("Supprimer {n} tâche(s) et leurs rappels ? Les réunions et les notes sont conservées."),
 _=>return Ok(())
 };
            if !host::confirm_delete(self.main, &question) {
                return Ok(());
            }
        }
        if action == "queue" {
            ensure!(
                self.installed.0,
                "Prépare Whisper et FFmpeg dans Paramètres."
            );
        }
        let before = self.store.clone();
        let result = self.apply_bulk(action).and_then(|count| {
            self.save()?;
            Ok(count)
        });
        let count = match result {
            Ok(count) => count,
            Err(e) => {
                self.store = before;
                return Err(e);
            }
        };
        if self.page == Page::Home && removing {
            self.deck = Default::default();
            self.select(0);
            if let Some((i, _)) = self
                .store
                .recording_matches(self.media_filter, &self.query)
                .first()
            {
                self.select(*i);
            }
            self.detail = None;
        }
        self.finish_bulk(if action == "queue" {
            format!("{count} en file · seuls les médias sans transcription sont ajoutés")
        } else {
            format!("{count} élément(s) mis à jour")
        });
        Ok(())
    }

    fn apply_bulk(&mut self, action: &str) -> Result<usize> {
        let mut count = 0;
        for &(i, j) in self.picked.iter().rev() {
            match (self.page, action) {
                (Page::Pages, "delete" | "archive") => self.store.pages[i].trashed = true,
                (Page::Pages, "favorite") => self.store.pages[i].favorite = true,
                (Page::Trash, "restore") => self.store.pages[i].trashed = false,
                (Page::Home, "delete") => self.store.remove_meeting(i)?,
                (Page::Home, "queue") => {
                    let m = &mut self.store.meetings[i];
                    if m.media.is_none() || !m.transcript.is_empty() || m.state == "En file" {
                        continue;
                    }
                    m.state = "En file".into();
                }
                (Page::Tasks, "done" | "reopen" | "delete") => {
                    let m = if i == self.store.meetings.len() {
                        &mut self.store.personal
                    } else {
                        &mut self.store.meetings[i]
                    };
                    let k = key(m.actions().nth(j).context("Tâche introuvable")?);
                    if action == "delete" {
                        let offset = m.brief.as_ref().map_or(0, |b| b.actions.len());
                        if j < offset {
                            if let Some(b) = &mut m.brief {
                                b.actions.remove(j);
                            }
                        } else {
                            m.manual.remove(j - offset);
                        }
                        m.plans.remove(&k);
                        m.statuses.remove(&k);
                    } else {
                        let done = action == "done";
                        if let Some(p) = m.plans.get_mut(&k) {
                            p.notified = done;
                        }
                        m.statuses
                            .insert(k, if done { "Terminé" } else { "À suivre" }.into());
                    }
                }
                _ => anyhow::bail!("Action indisponible dans cette vue."),
            }
            count += 1;
        }
        if action == "restore" {
            for &(i, _) in &self.picked {
                if self.store.depth(i).is_none() {
                    self.store.pages[i].parent = None;
                }
            }
        }
        Ok(count)
    }
}
#[cfg(test)]
impl Studio {
    pub(crate) fn check_bulk(&mut self) -> Result<()> {
        self.store = Store::empty_library();
        self.busy = false;
        self.detail = None;
        for _ in 0..3 {
            self.store.new_page(None);
        }
        self.act("pages")?;
        self.act("bulk:all")?;
        self.act("bulk:pick:1:0")?;
        self.act("bulk:favorite")?;
        assert!(!self.store.pages[1].favorite && self.store.pages[2].favorite);
        self.act("bulk:all")?;
        self.act("bulk:delete")?;
        assert!(self.store.pages.iter().all(|p| !p.trashed));
        self.apply_bulk("delete")?;
        self.act("trash")?;
        self.act("bulk:empty")?;
        assert_eq!(self.store.pages.len(), 3);
        self.act("bulk:all")?;
        self.act("bulk:restore")?;
        assert_eq!(Store::load(&self.root)?.tree().len(), 3);
        for title in ["Alpha", "Bêta"] {
            self.store.personal.add_task(title, "", "")?;
        }
        self.act("page:tasks")?;
        self.act("bulk:pick:0:0")?;
        self.act("bulk:done")?;
        self.task_filter = 1;
        self.act("bulk:all")?;
        assert_eq!(self.picked, Selection::from([(0, 1)]));
        self.apply_bulk("delete")?;
        assert_eq!(self.store.personal.manual.len(), 1);
        for ext in ["mp4", "wav", "mp4"] {
            self.store.meetings.push(Meeting {
                id: uid(),
                media: Some(format!("test.{ext}").into()),
                ..Default::default()
            });
        }
        self.act("page:all")?;
        self.media_filter = 2;
        self.act("bulk:all")?;
        assert_eq!(self.picked.len(), 2);
        self.apply_bulk("delete")?;
        assert_eq!(self.store.meetings.len(), 1);
        assert!(!self.store.meetings[0].is_video());
        self.act("bulk:none")?;
        assert!(self.picked.is_empty());
        Ok(())
    }
}
