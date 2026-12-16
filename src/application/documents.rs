use super::*;

impl Studio {
    fn view_page(&mut self, id: usize) -> Result<()> {
        ensure!(
            self.store.depth(id).is_some(),
            "Cette page est dans la corbeille."
        );
        self.transcript_view = false;
        self.expanded_note = false;
        self.doc = id;
        self.page = Page::Document;
        self.detail = None;
        self.scroll = 0;
        Ok(())
    }
    pub(super) fn documents_command(&mut self, cmd: &str, param: &str) -> Result<()> {
        let h = self.main;
        let idx = || param.parse::<usize>().context("Page ou bloc introuvable");
        match cmd {
            "workspace" | "options" => {
                let mut items = vec![
                    ("Créer une page", "new-page"),
                    ("Créer à partir d’un modèle", "template:new"),
                    ("Rechercher dans l’espace", "search"),
                    ("Toutes les pages", "pages"),
                ];
                if self.page == Page::Document {
                    items.extend([
                        (
                            if self.store.pages[self.doc].full_width {
                                "Largeur normale"
                            } else {
                                "Pleine largeur"
                            },
                            "width",
                        ),
                        ("Ajouter une sous-page", "subpage"),
                        ("Dupliquer la page", "duplicate"),
                        ("Déplacer dans la corbeille", "archive"),
                    ]);
                }
                items.extend([
                    ("Nouvelle réunion", "session:new"),
                    ("Ajouter une réunion sans capture", "new"),
                    ("Importer un média", "import"),
                    ("Mini Studio", "mini"),
                    (
                        if self.store.prefs.dark {
                            "Thème clair"
                        } else {
                            "Thème sombre"
                        },
                        "theme",
                    ),
                    ("Paramètres", "page:prefs"),
                ]);
                if let Some(i) = host::choose(
                    h,
                    &items.iter().map(|item| item.0).collect::<Vec<_>>(),
                    None,
                ) {
                    self.act(items[i].1)?;
                }
            }
            "move-block" => {
                ensure!(self.page == Page::Document, "Aucune page ouverte");
                let (a, b) = param.split_once(':').context("Bloc introuvable")?;
                let (a, b) = (a.parse::<usize>()?, b.parse::<usize>()?);
                let page = &mut self.store.pages[self.doc];
                ensure!(
                    a < page.blocks.len() && b < page.blocks.len(),
                    "Bloc introuvable"
                );
                let block = page.blocks.remove(a);
                page.blocks.insert(b, block);
                page.touch();
                self.save()?;
            }
            "width" => {
                let page = &mut self.store.pages[self.doc];
                page.full_width = !page.full_width;
                self.save()?;
            }
            "template" => {
                let Some(choice) = host::choose(
                    h,
                    &[
                        "Notes de réunion",
                        "Plan de projet",
                        "Ma semaine",
                        "Réunion avec transcription",
                    ],
                    None,
                ) else {
                    return Ok(());
                };
                if choice == 3 {
                    return self.session_command("new");
                }
                if param == "new"
                    || self.in_session()
                    || self.page != Page::Document
                    || self.store.pages[self.doc]
                        .blocks
                        .iter()
                        .any(|b| !b.text.is_empty())
                {
                    let id = self.store.new_page(None);
                    self.view_page(id)?;
                }
                self.store.pages[self.doc].apply_template(choice);
                self.pending_edit = Some("block:1".into());
                self.scroll = 0;
                self.save()?;
            }
            "search" | "pages" | "trash" => {
                self.page = match cmd {
                    "search" => Page::Search,
                    "trash" => Page::Trash,
                    _ => Page::Pages,
                };
                self.detail = None;
                self.scroll = 0;
                if cmd == "search" {
                    self.search.clear();
                    self.pending_edit = Some("lookup".into());
                }
            }
            "calendar" => {
                self.act("page:tasks")?;
                self.planner = Planner::Calendar;
                self.calendar_day = Local::now().date_naive();
            }
            "doc" | "fav" => self.view_page(idx()?)?,
            "new-page" | "add-doc" | "blank" | "subpage" | "duplicate" => {
                let parent = if cmd == "subpage" {
                    Some(self.doc)
                } else {
                    None
                };
                let i = if cmd == "duplicate" {
                    let mut copy = self.store.pages[self.doc].clone();
                    copy.title = format!("{} (copie)", copy.name());
                    copy.touch();
                    copy.favorite = false;
                    self.store.pages.push(copy);
                    self.store.pages.len() - 1
                } else {
                    self.store.new_page(parent)
                };
                self.side_scroll = 0;
                self.view_page(i)?;
                if cmd != "duplicate" {
                    self.pending_edit = Some("title".into());
                }
                self.save()?;
            }
            "untrash" => {
                let i = idx()?;
                let doc = self.store.pages.get_mut(i).context("Page introuvable")?;
                doc.trashed = false;
                if self.store.depth(i).is_none() {
                    self.store.pages[i].parent = None;
                }
                self.view_page(i)?;
                self.save()?;
            }
            "archive" | "favorite" | "icon" => {
                if cmd == "archive" {
                    ensure!(
                        self.record_doc != Some(self.doc) && self.processing_doc != Some(self.doc),
                        "Cette note est utilisée par une capture ou un traitement en cours."
                    );
                }
                let d = &mut self.store.pages[self.doc];
                match cmd {
                    "favorite" => d.favorite = !d.favorite,
                    "icon" => {
                        if let Some(i) = host::choose(
                            h,
                            &[
                                "Page",
                                "Carnet",
                                "Tâches",
                                "Calendrier",
                                "Audio",
                                "Étoiles",
                                "Dossier",
                            ],
                            Some(d.icon),
                        ) {
                            d.icon = i;
                        }
                    }
                    _ => {
                        d.trashed = true;
                        self.page = Page::Pages;
                        self.scroll = 0;
                        self.side_scroll = 0;
                    }
                }
                self.save()?;
            }
            "block" | "lookup" | "title" => {
                self.pending_edit = Some(if cmd == "block" {
                    format!("block:{}", idx()?)
                } else {
                    cmd.into()
                })
            }
            "append" | "after" | "slash" | "block-menu" | "complete-block" => {
                let page = &mut self.store.pages[self.doc];
                let blocks = &mut page.blocks;
                let i = if cmd == "append" {
                    blocks.len()
                } else {
                    idx()?
                };
                ensure!(i < blocks.len() || cmd == "append", "Bloc introuvable");
                let mut edit = None;
                match cmd {
                    "append" => {
                        blocks.push(Block::default());
                        edit = Some(i);
                    }
                    "after" => {
                        if blocks[i].text.is_empty()
                            && matches!(blocks[i].kind, Kind::Todo | Kind::Bullet)
                        {
                            blocks[i].kind = Kind::Text;
                            edit = Some(i);
                        } else {
                            blocks.insert(i + 1, Block::new(blocks[i].kind.following(), ""));
                            edit = Some(i + 1);
                        }
                    }
                    "complete-block" => blocks[i].checked = !blocks[i].checked,
                    _ => {
                        let mut items = Kind::ALL.map(Kind::label).to_vec();
                        items.extend([
                            "Ajouter un bloc en dessous",
                            "Monter",
                            "Descendre",
                            "Dupliquer",
                            "Supprimer le bloc",
                            "Enregistrer une réunion…",
                            "Créer une sous-page",
                        ]);
                        let Some(choice) = host::choose(
                            h,
                            &items,
                            Kind::ALL.iter().position(|&k| k == blocks[i].kind),
                        ) else {
                            if cmd == "slash" {
                                self.pending_edit = Some(format!("block:{i}"));
                            }
                            return Ok(());
                        };
                        match choice {
                            12 => return self.act("doc-record"),
                            13 => return self.act("subpage"),
                            0..=6 => {
                                let kind = Kind::ALL[choice];
                                if kind == Kind::Rule && !blocks[i].text.is_empty() {
                                    blocks.insert(i + 1, Block::new(kind, ""));
                                } else {
                                    blocks[i].kind = kind;
                                    if kind != Kind::Rule {
                                        edit = Some(i);
                                    } else {
                                        blocks.insert(i + 1, Block::default());
                                        edit = Some(i + 1);
                                    }
                                }
                            }
                            7 => {
                                blocks.insert(i + 1, Block::default());
                                edit = Some(i + 1);
                            }
                            8 if i > 0 => blocks.swap(i - 1, i),
                            9 if i + 1 < blocks.len() => blocks.swap(i, i + 1),
                            10 => blocks.insert(i + 1, blocks[i].clone()),
                            11 => {
                                if !blocks[i].text.is_empty()
                                    && !host::confirm(h, "Supprimer ce bloc et son contenu ?")
                                {
                                    return Ok(());
                                }
                                blocks.remove(i);
                                if blocks.is_empty() {
                                    blocks.push(Block::default());
                                }
                            }
                            _ => (),
                        }
                    }
                }
                if let Some(j) = edit {
                    self.pending_edit = Some(format!("block:{j}"));
                }
                page.touch();
                self.save()?;
            }
            _ => anyhow::bail!("Commande inconnue"),
        }
        Ok(())
    }
}
