use super::*;
// Only relevance scoring uses these equivalences. Never alter source text sent to the local assistant.
fn terms(s: &str) -> BTreeSet<String> {
    let mut normalized = String::new();
    for c in s.chars().flat_map(char::to_lowercase) {
        normalized.push(match c {
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'à' | 'â' | 'ä' => 'a',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ç' => 'c',
            'ù' | 'û' | 'ü' => 'u',
            'أ' | 'إ' | 'آ' => 'ا',
            'ى' => 'ي',
            'ـ' | '\u{64b}'..='\u{65f}' | '\u{300}'..='\u{36f}' => continue,
            _ if c.is_alphanumeric() => c,
            _ => ' ',
        });
    }
    normalized
        .split_whitespace()
        .filter(|s| s.chars().count() > 1)
        .filter_map(|s| {
            let term = match s {
                "que" | "qu" | "qui" | "quoi" | "mes" | "mon" | "les" | "est" | "ce" | "de"
                | "du" | "des" | "cette" | "dans" | "au" | "une" | "un" | "et" | "en" | "elle"
                | "il" | "je" | "dois" | "faire" | "me" | "la" | "le" | "moi" | "dit" | "pour"
                | "par" | "quels" | "quelles" | "nous" | "sur" | "reunion" | "the" | "in"
                | "my" | "what" | "do" | "for" | "did" | "to" | "was" | "this" | "meeting"
                | "شنو" | "اش" | "واش" | "في" | "من" | "اللي" | "dyal" | "ديال" | "sujet"
                | "about" | "cree" | "fais" | "note" | "avec" | "draft" | "from" => return None,
                "facture" | "factures" | "invoice" | "invoices" | "factora" | "الفاتورة"
                | "الفواتير" | "فاتورة" => "facture",
                "rapport" | "rapports" | "report" | "reports" | "الرابور" | "التقرير" | "تقرير" => {
                    "rapport"
                }
                "choix" | "decision" | "decisions" | "decided" | "تقرر" | "قرار" | "القرارات" => {
                    "decision"
                }
                "taches" | "tache" | "task" | "tasks" | "المهام" | "خاصني" | "khassni"
                | "actions" | "action" => "action",
                "delai" | "delais" | "deadline" | "deadlines" | "echeances" | "echeance" => {
                    "echeance"
                }
                "aujourd" | "hui" | "اليوم" | "today" | "lyoum" => "today",
                "hier" | "yesterday" | "امس" | "البارح" | "lbareh" => "yesterday",
                "semaine" | "week" | "السيمانة" | "الاسبوع" => "week",
                other => other,
            };
            Some(term.to_string())
        })
        .collect()
}
pub fn sources(store: &Store, query: &str) -> String {
    search_sources(store, query, None)
}

/// A follow-up searches the meetings already shown in the conversation.
pub fn followup_sources(store: &Store, query: &str, previous: &str) -> String {
    if previous.is_empty() {
        return String::new();
    }
    search_sources(store, query, Some(previous))
}

fn search_sources(store: &Store, query: &str, previous: Option<&str>) -> String {
    let mut words = terms(query);
    let now = Local::now().date_naive();
    let today = words.remove("today");
    let yesterday = words.remove("yesterday");
    let week = words.remove("week");
    let recent = |s: &str| {
        s.parse::<NaiveDate>().is_ok_and(|date| {
            if yesterday {
                date == now - Days::new(1)
            } else {
                date <= now && date >= now - Days::new(if today { 0 } else { 6 })
            }
        })
    };
    let mut scored = Vec::new();
    for m in store.meetings.iter().filter(|m| !m.demo) {
        if let Some(previous) = previous {
            let prefix = format!("{} · {} · ", m.date, m.title).replace(['\n', '\r'], " ");
            if !previous.lines().any(|line| {
                line.split_once("] ")
                    .is_some_and(|(_, source)| source.starts_with(&prefix))
            }) {
                continue;
            }
        }
        let title_count = words.intersection(&terms(&m.title)).count();
        let mut add = |content: String, priority: usize, within: bool| {
            if content.trim().is_empty()
                || ((today || yesterday || week) && !recent(&m.date) && !within)
            {
                return;
            }
            let hit = words.intersection(&terms(&content)).count();
            if hit == 0 && title_count == 0 && !words.is_empty() {
                return;
            }
            let rank = 8 * hit
                + 5 * title_count
                + priority
                + if (week || today) && within { 3 } else { 0 };
            let source =
                format!("{} · {} · {}", m.date, m.title, content.trim()).replace(['\n', '\r'], " ");
            scored.push((
                rank,
                m.date.as_str(),
                source.chars().take(600).collect::<String>(),
            ));
            if scored.len() >= 160 {
                scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(a.1)));
                scored.truncate(64);
            }
        };
        for image in m
            .items
            .iter()
            .filter(|v| v.kind == "capture" && !v.text.is_empty())
        {
            add(
                format!(
                    "Capture {} · {}",
                    crate::clock(image.start as f64 / 1000.),
                    image.text
                ),
                2,
                false,
            );
        }
        for action in m.actions() {
            add(
                format!(
                    "Action · {} · {} · {} · Échéance {} · « {} »",
                    status(m, action),
                    action.owner,
                    action.title,
                    action.due.as_deref().unwrap_or("—"),
                    action.evidence
                ),
                3,
                action.due.as_deref().is_some_and(recent),
            )
        }
        if let Some(brief) = &m.brief {
            for d in &brief.decisions {
                add(format!("Décision · {d}"), 2, false);
            }
            for q in &brief.questions {
                add(format!("Question · {q}"), 1, false);
            }
            add(brief.summary.clone(), 2, false);
        }
        for part in m
            .transcript
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            // A pasted text can be a single paragraph of several thousand words.
            let mut fragment = String::new();
            for word in part.split_whitespace() {
                if fragment.len() + word.len() > 470 {
                    add(std::mem::take(&mut fragment), 2, false)
                }
                if !fragment.is_empty() {
                    fragment.push(' ')
                }
                fragment.push_str(word);
            }
            add(fragment, 2, false);
        }
    }
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(a.1)));
    let mut seen = BTreeSet::new();
    scored
        .into_iter()
        .filter_map(|(_, _, line)| {
            if seen.insert(line.clone()) {
                Some(line)
            } else {
                None
            }
        })
        .take(24)
        .enumerate()
        .map(|(i, line)| format!("[{}] {}", i + 1, line))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn followup_stays_with_the_meetings_already_in_the_conversation() {
    let mut store = Store::empty_library();
    for (title, transcript) in [
        ("Atlas", "Karim préparera le plan de déploiement."),
        ("Autre projet", "Karim achètera un nouvel écran."),
    ] {
        store.meetings.push(Meeting {
            title: title.into(),
            date: "2026-12-17".into(),
            transcript: transcript.into(),
            ..Default::default()
        });
    }
    let previous = sources(&store, "Résume Atlas");
    let followup = followup_sources(&store, "Et pour Karim ?", &previous);
    assert!(followup.contains("plan de déploiement"));
    assert!(!followup.contains("nouvel écran"));
    store.meetings.remove(0);
    assert!(followup_sources(&store, "Et pour Karim ?", &previous).is_empty());
}
