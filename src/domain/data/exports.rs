use super::storage::replace;
use super::*;
#[derive(Copy, Clone)]
pub(crate) struct Lang<'a>(pub &'a str);
impl Lang<'_> {
    pub fn pick<'a>(self, fr: &'a str, ma: &'a str, en: &'a str) -> &'a str {
        match self.0 {
            "ary" => ma,
            "en" => en,
            _ => fr,
        }
    }
    fn rtl(self) -> bool {
        self.0 == "ary"
    }
    fn state(self, s: String) -> String {
        match s.as_str() {
            "Urgent" => self.pick("Urgent", "مستعجل", "Urgent"),
            "En attente" => self.pick("En attente", "كنتسناو", "Waiting"),
            "En cours" => self.pick("En cours", "خدامين عليه", "In progress"),
            "Terminé" => self.pick("Terminé", "سالا", "Done"),
            "En retard" => self.pick("En retard", "تعطّل", "Overdue"),
            "Relance" => self.pick("Relance", "خاص التذكير", "Follow up"),
            "À vérifier" => self.pick("À vérifier", "خاص التأكيد", "Check"),
            "À suivre" => self.pick("À suivre", "خاص المتابعة", "To do"),
            _ => s.as_str(),
        }
        .to_owned()
    }
}

fn action_rows(store: &Store) -> Vec<Vec<String>> {
    let l = Lang(&store.prefs.lang);
    let mut rows = vec![vec![
        l.pick("Statut", "الحالة", "Status").into(),
        l.pick("Action", "شنو خاص يتدار", "Action").into(),
        l.pick("Responsable", "شكون مكلّف", "Owner").into(),
        l.pick("Échéance", "آخر أجل", "Due").into(),
        l.pick("Réunion", "الاجتماع", "Meeting").into(),
        l.pick("Date de réunion", "نهار الاجتماع", "Meeting date")
            .into(),
        l.pick("Citation source", "شنو تقال", "Evidence").into(),
    ]];
    for m in store
        .meetings
        .iter()
        .chain([&store.personal])
        .filter(|m| !m.demo)
    {
        for a in m.actions() {
            rows.push(vec![
                l.state(status(m, a)),
                a.title.clone(),
                a.owner.clone(),
                a.due.clone().unwrap_or_default(),
                m.title.clone(),
                m.date.clone(),
                a.evidence.clone(),
            ]);
        }
    }
    rows
}

enum Block {
    Title(String),
    Intro(String),
    Section(String),
    Line(String),
    Quote(String),
}
fn brief_lang<'a>(store: &'a Store, selected: usize, kind: &str) -> &'a str {
    if !matches!(kind, "week" | "xlsx" | "csv") {
        if let Some(b) = store.meetings.get(selected).and_then(|m| m.brief.as_ref()) {
            if !b.language.is_empty() {
                return &b.language;
            }
        }
    }
    &store.prefs.lang
}
fn report(store: &Store, selected: usize, kind: &str) -> Result<Vec<Block>> {
    use Block::*;
    let l = Lang(brief_lang(store, selected, kind));
    let mut list = Vec::new();
    let date = Local::now().date_naive();
    let actions = l.pick("Actions à suivre", "شنو خاص يتدار", "Next actions");
    let decisions = l.pick("Décisions", "آش تقرر", "Decisions");
    let questions = l.pick(
        "Points à clarifier",
        "شنو باقي خاصنا نوضحو",
        "Open questions",
    );
    let task = |m: &Meeting, a: &Action| {
        format!(
            "{} · {} · {} · {}",
            a.title,
            a.owner,
            a.due
                .as_deref()
                .unwrap_or(l.pick("Sans date", "الأجل مازال ما تحددش", "No due date")),
            l.state(status(m, a))
        )
    };
    if kind == "week" {
        list.push(Title(
            l.pick("Rapport hebdomadaire", "خلاصة السيمانة", "Weekly report")
                .into(),
        ));
        let start = date - Days::new(6);
        list.push(Intro(format!("{start}  —  {date}")));
        for m in store.meetings.iter().filter(|m| {
            !m.demo
                && m.date
                    .parse::<NaiveDate>()
                    .is_ok_and(|d| d >= start && d <= date)
        }) {
            list.push(Section(format!("{} · {}", m.date, m.title)));
            if let Some(b) = &m.brief {
                list.push(Line(b.summary.clone()));
                for a in m.actions() {
                    list.push(Line(task(m, a)))
                }
            } else {
                list.push(Line(
                    l.pick(
                        "Brief en attente",
                        "الخلاصة مازال ما وجداتش",
                        "Awaiting summary",
                    )
                    .into(),
                ));
            }
        }
        if list.len() == 2 {
            list.push(Line(
                l.pick(
                    "Aucune réunion sur cette période.",
                    "ما كاين حتى اجتماع فهاد المدة.",
                    "No meetings in this period.",
                )
                .into(),
            ));
        }
        return Ok(list);
    }
    if kind == "agenda" {
        list.push(Title(
            l.pick("Ordre du jour", "شنو غادي نناقشو", "Agenda").into(),
        ));
        for m in store
            .meetings
            .iter()
            .chain([&store.personal])
            .filter(|m| !m.demo)
        {
            if let Some(b) = &m.brief {
                let open: Vec<_> = m.actions().filter(|a| status(m, a) != "Terminé").collect();
                if open.is_empty() && b.questions.is_empty() {
                    continue;
                }
                list.push(Section(format!("{} · {}", m.title, m.date)));
                for a in open {
                    list.push(Line(task(m, a)))
                }
                for q in &b.questions {
                    list.push(Line(q.clone()))
                }
            }
        }
        if list.len() == 1 {
            list.push(Line(
                l.pick(
                    "Aucune action ou question ouverte.",
                    "ما بقا حتى إجراء ولا سؤال.",
                    "No pending actions or questions.",
                )
                .into(),
            ));
        }
        return Ok(list);
    }
    let m = store
        .meetings
        .get(selected)
        .context("Choisis une réunion à exporter.")?;
    let b = m
        .brief
        .as_ref()
        .context("Génère d’abord le brief de cette réunion.")?;
    if kind == "mail" {
        list.push(Title(format!(
            "{} — {}",
            l.pick("Suivi de la réunion", "متابعة الاجتماع", "Meeting follow-up"),
            m.title
        )));
        list.push(Line(l.pick("Bonjour,", "السلام عليكم،", "Hello,").into()));
    } else {
        list.push(Title(m.title.clone()));
        list.push(Intro(format!(
            "{} · {}",
            if kind == "direction" {
                l.pick("Synthèse de direction", "خلاصة للإدارة", "Executive summary")
            } else {
                l.pick("Compte rendu", "خلاصة الاجتماع", "Meeting notes")
            },
            m.date
        )));
    }
    list.push(Line(b.summary.clone()));
    for (heading, items) in [
        (
            l.pick("À retenir", "أهم النقط", "Highlights"),
            &b.highlights,
        ),
        (decisions, &b.decisions),
    ] {
        if !items.is_empty() {
            list.push(Section(heading.into()));
            list.extend(items.iter().cloned().map(Line));
        }
    }
    if m.actions().next().is_some() && kind != "direction" {
        list.push(Section(actions.into()));
        for a in m.actions() {
            list.push(Line(task(m, a)));
            if kind != "mail" && !a.evidence.is_empty() {
                list.push(Quote(a.evidence.clone()))
            }
        }
    }
    if !b.questions.is_empty() {
        list.push(Section(questions.into()));
        list.extend(b.questions.iter().cloned().map(Line));
    }
    if kind == "mail" {
        list.push(Line(
            l.pick(
                "Merci de confirmer les actions et les échéances.",
                "عافاكم أكّدو لينا شنو خاص يتدار وفاش.",
                "Please confirm the actions and deadlines.",
            )
            .into(),
        ));
    }
    Ok(list)
}

fn plain(blocks: &[Block], markdown: bool) -> String {
    use Block::*;
    blocks
        .iter()
        .map(|b| {
            let (mark, value) = match b {
                Title(value) => ("# ", value),
                Section(value) => ("## ", value),
                Quote(value) => ("> ", value),
                Line(value) | Intro(value) => ("", value),
            };
            if markdown {
                format!(
                    "{mark}{}",
                    value
                        .replace('&', "&amp;")
                        .replace('<', "&lt;")
                        .replace('>', "&gt;")
                        .replace('[', "\\[")
                )
            } else if matches!(b, Quote(_)) {
                format!("« {value} »")
            } else {
                value.clone()
            }
        })
        .collect::<Vec<_>>()
        .join("\r\n\r\n")
}

fn csv_cell(s: &str) -> String {
    let prefix = if s
        .trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
        .starts_with(['=', '+', '-', '@'])
    {
        "'"
    } else {
        ""
    };
    format!("\"{prefix}{}\"", s.replace('"', "\"\""))
}

fn escape(s: &str) -> String {
    s.chars()
        .filter(|c| {
            matches!(*c, '\t' | '\n' | '\r') || (*c >= ' ' && *c != '\u{fffe}' && *c != '\u{ffff}')
        })
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

const OFFICE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PKG: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const SHEET: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const MIME: &str = "application/vnd.openxmlformats-officedocument.";
fn part(out: &mut ZipWriter<&mut File>, name: &str, body: &str) -> Result<()> {
    out.start_file(
        name,
        SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated),
    )?;
    out.write_all(b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>")?;
    out.write_all(body.as_bytes())?;
    Ok(())
}
fn common(out: &mut ZipWriter<&mut File>, excel: bool) -> Result<()> {
    let (main, kind, extra) = if excel {
        (
            "xl/workbook.xml",
            "spreadsheetml.sheet",
            format!(
                r#"<Override PartName="/xl/worksheets/sheet1.xml" ContentType="{MIME}spreadsheetml.worksheet+xml"/><Override PartName="/xl/styles.xml" ContentType="{MIME}spreadsheetml.styles+xml"/>"#
            ),
        )
    } else {
        (
            "word/document.xml",
            "wordprocessingml.document",
            String::new(),
        )
    };
    part(
        out,
        "[Content_Types].xml",
        &format!(
            r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/{main}" ContentType="{MIME}{kind}.main+xml"/>{extra}</Types>"#
        ),
    )?;
    part(
        out,
        "_rels/.rels",
        &format!(
            r#"<Relationships xmlns="{PKG}"><Relationship Id="rId1" Type="{OFFICE}/officeDocument" Target="{main}"/></Relationships>"#
        ),
    )
}
fn word(file: &mut File, blocks: &[Block], l: Lang<'_>) -> Result<()> {
    let mut zip = ZipWriter::new(file);
    common(&mut zip, false)?;
    let mut doc=r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:pPr><w:pBdr><w:bottom w:val="single" w:sz="12" w:space="6" w:color="119885"/></w:pBdr><w:spacing w:after="350"/></w:pPr><w:r><w:rPr><w:rFonts w:ascii="Calibri"/><w:b/><w:color w:val="0A756A"/><w:spacing w:val="36"/><w:sz w:val="20"/></w:rPr><w:t>APPEL STUDIO</w:t></w:r></w:p>"#.to_owned();
    for b in blocks {
        use Block::*;
        let (value, size, color, bold, spacing) = match b {
            Title(t) => (t, 42, "122E38", true, 100),
            Intro(t) => (t, 21, "436572", false, 80),
            Section(t) => (t, 28, "00685D", true, 230),
            Quote(t) => (t, 20, "4D6672", false, 0),
            Line(t) => (t, 23, "182F39", false, 60),
        };
        let rtl = value
            .chars()
            .find(|c| c.is_alphabetic())
            .map(|c| ('\u{0600}'..='\u{08ff}').contains(&c))
            .unwrap_or(l.rtl());
        let keep = if bold { "<w:keepNext/>" } else { "" };
        let emb = if bold { "<w:b/><w:bCs/>" } else { "" };
        let direction = if rtl { "<w:bidi/>" } else { "" };
        let align = if rtl { "right" } else { "left" };
        let italics = if matches!(b, Quote(_)) {
            "<w:i/><w:iCs/>"
        } else {
            ""
        };
        let cs = if rtl { size + 3 } else { size };
        let nbsp = if matches!(b, Quote(_)) {
            format!("« {} »", escape(value))
        } else {
            escape(value)
        };
        let text = nbsp
            .replace('\r', "")
            .replace('\n', r#"</w:t><w:br/><w:t xml:space="preserve">"#);
        doc.push_str(&format!(r#"<w:p><w:pPr>{keep}<w:widowControl/>{direction}<w:spacing w:before="{spacing}" w:after="90" w:line="305" w:lineRule="auto"/><w:jc w:val="{align}"/></w:pPr><w:r><w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri" w:cs="Arial"/>{emb}{italics}<w:color w:val="{color}"/><w:sz w:val="{size}"/><w:szCs w:val="{cs}"/><w:lang w:val="fr-FR" w:bidi="ar-MA"/></w:rPr><w:t xml:space="preserve">{text}</w:t></w:r></w:p>"#));
    }
    doc.push_str(r#"<w:sectPr><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1150" w:bottom="1150" w:left="1210" w:right="1210" w:header="540" w:footer="540" w:gutter="0"/></w:sectPr></w:body></w:document>"#);
    part(&mut zip, "word/document.xml", &doc)?;
    zip.finish()?;
    Ok(())
}

fn excel(file: &mut File, rows: &[Vec<String>], l: Lang<'_>) -> Result<()> {
    let mut zip = ZipWriter::new(file);
    common(&mut zip, true)?;
    part(
        &mut zip,
        "xl/workbook.xml",
        &format!(
            r#"<workbook xmlns="{SHEET}" xmlns:r="{OFFICE}"><bookViews><workbookView/></bookViews><sheets><sheet name="Actions" sheetId="1" r:id="rId1"/></sheets></workbook>"#
        ),
    )?;
    part(
        &mut zip,
        "xl/_rels/workbook.xml.rels",
        &format!(
            r#"<Relationships xmlns="{PKG}"><Relationship Id="rId1" Type="{OFFICE}/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="{OFFICE}/styles" Target="styles.xml"/></Relationships>"#
        ),
    )?;
    let styles = format!(
        r#"<styleSheet xmlns="{SHEET}">
<numFmts count="1"><numFmt numFmtId="164" formatCode="yyyy-mm-dd"/></numFmts>
<fonts count="2"><font><sz val="11"/><color rgb="FF15303D"/><name val="Calibri"/></font><font><b/><sz val="11"/><color rgb="FFFFFFFF"/><name val="Calibri"/></font></fonts>
<fills count="4"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill><fill><patternFill patternType="solid"><fgColor rgb="FF006B60"/></patternFill></fill><fill><patternFill patternType="solid"><fgColor rgb="FFE9F6F2"/></patternFill></fill></fills>
<borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders>
<cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs>
<cellXfs count="6">
<xf xfId="0" numFmtId="0" fontId="0" fillId="0" borderId="0"/>
<xf xfId="0" fontId="1" fillId="2" borderId="0" applyAlignment="1" applyFont="1" applyFill="1"><alignment vertical="center" wrapText="1"/></xf>
<xf xfId="0" fontId="0" fillId="0" borderId="0" applyAlignment="1"><alignment vertical="center" wrapText="1"/></xf>
<xf xfId="0" fontId="0" fillId="3" borderId="0" applyAlignment="1" applyFill="1"><alignment vertical="center" wrapText="1"/></xf>
<xf xfId="0" fontId="0" fillId="0" borderId="0" numFmtId="164" applyAlignment="1" applyNumberFormat="1"><alignment vertical="center"/></xf>
<xf xfId="0" fontId="0" fillId="3" borderId="0" numFmtId="164" applyAlignment="1" applyFill="1" applyNumberFormat="1"><alignment vertical="center"/></xf>
</cellXfs><cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles></styleSheet>"#
    );
    part(&mut zip, "xl/styles.xml", &styles)?;
    let mut xml = format!(
        r#"<worksheet xmlns="{SHEET}"><sheetViews><sheetView workbookViewId="0" showGridLines="0" rightToLeft="{}"><pane ySplit="1" topLeftCell="A2" activePane="bottomLeft" state="frozen"/></sheetView></sheetViews><cols>"#,
        l.rtl() as u8
    );
    let widths = [19, 45, 23, 18, 35, 20, 62];
    for (i, width) in widths.iter().enumerate() {
        let j = i + 1;
        xml.push_str(&format!(
            r#"<col min="{j}" max="{j}" width="{width}" customWidth="1"/>"#
        ));
    }
    xml.push_str("</cols><sheetData>");
    for (i, row) in rows.iter().enumerate() {
        let n = i + 1;
        let height = if i == 0 {
            34
        } else {
            row.iter()
                .zip(widths)
                .map(|(s, w)| s.chars().count().div_ceil(w - 5) * 18 + 9)
                .max()
                .unwrap_or(40)
                .clamp(40, 402)
        };
        xml.push_str(&format!(r#"<row r="{n}" ht="{height}" customHeight="1">"#));
        for (j, v) in row.iter().enumerate() {
            let col = (b'A' + j as u8) as char;
            let style = if i == 0 { 1 } else { 2 + i % 2 };
            if i > 0 && matches!(j, 3 | 5) {
                if let Ok(date) = v.parse::<NaiveDate>() {
                    let number = (date - NaiveDate::from_ymd_opt(1899, 12, 30).unwrap()).num_days();
                    if number > 60 {
                        xml.push_str(&format!(
                            r#"<c r="{col}{n}" s="{}"><v>{number}</v></c>"#,
                            style + 2
                        ));
                        continue;
                    }
                }
            }
            ensure!(
                v.encode_utf16().count() <= 32767,
                "Texte trop long pour Excel. Utilise l’export CSV."
            );
            xml.push_str(&format!(r#"<c r="{col}{n}" s="{style}" t="inlineStr"><is><t xml:space="preserve">{}</t></is></c>"#,escape(v)));
        }
        xml.push_str("</row>");
    }
    xml.push_str(&format!(r#"</sheetData><autoFilter ref="A1:G{}"/><pageMargins left="0.4" right="0.4" top="0.6" bottom="0.6" header="0.2" footer="0.2"/><pageSetup orientation="landscape" paperSize="9"/></worksheet>"#,rows.len()));
    part(&mut zip, "xl/worksheets/sheet1.xml", &xml)?;
    zip.finish()?;
    Ok(())
}

pub fn export(store: &Store, selected: usize, dest: &Path, kind: &str) -> Result<()> {
    if matches!(kind, "json" | "zip") {
        ensure!(
            selected < store.meetings.len(),
            "Choisis une réunion avant cet export."
        );
    }
    let folder = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut f = NamedTempFile::new_in(folder).context("Dossier d’export indisponible")?;
    let l = Lang(brief_lang(store, selected, kind));
    let ext = dest
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    match kind {
        "ics" => f.write_all(super::calendar::export(store).as_bytes())?,
        "pdf" => crate::presentation::pdf::render(
            f.as_file_mut(),
            &plain(&report(store, selected, "docx")?, false),
        )?,
        "json" => serde_json::to_writer_pretty(f.as_file_mut(), &store.meetings[selected])?,
        "zip" => {
            let m = &store.meetings[selected];
            let mut zip = ZipWriter::new(f.as_file_mut());
            let options = SimpleFileOptions::default().large_file(true);
            zip.start_file("reunion.json", options)?;
            serde_json::to_writer_pretty(&mut zip, m)?;
            zip.start_file("transcription.txt", options)?;
            zip.write_all(m.transcript.as_bytes())?;
            if m.brief.is_some() {
                zip.start_file("brief.md", options)?;
                zip.write_all(plain(&report(store, selected, "md")?, true).as_bytes())?;
            }
            for (i, path) in m
                .media
                .iter()
                .chain(m.items.iter().filter_map(|v| v.file.as_ref()))
                .enumerate()
            {
                let ext = path.extension().and_then(|v| v.to_str()).unwrap_or("bin");
                ensure!(
                    ext.bytes().all(|v| v.is_ascii_alphanumeric()),
                    "Extension invalide"
                );
                zip.start_file(
                    format!("medias/{i}.{ext}"),
                    options.compression_method(zip::CompressionMethod::Stored),
                )?;
                std::io::copy(&mut File::open(path)?, &mut zip)?;
            }
            zip.finish()?;
        }
        "xlsx" => excel(f.as_file_mut(), &action_rows(store), l)?,
        "csv" => {
            f.write_all(b"\xef\xbb\xbf")?;
            for row in action_rows(store) {
                let line = row
                    .iter()
                    .map(|s| csv_cell(s))
                    .collect::<Vec<_>>()
                    .join(";");
                write!(f, "{line}\r\n")?;
            }
        }
        "md" | "docx" | "mail" | "week" | "agenda" | "direction" => {
            let blocks = report(store, selected, kind)?;
            if kind == "docx"
                || ext == "docx"
                || (!matches!(kind, "md" | "mail") && !matches!(ext.as_str(), "md" | "txt"))
            {
                word(f.as_file_mut(), &blocks, l)?;
            } else {
                f.write_all(plain(&blocks, kind == "md" || ext == "md").as_bytes())?;
            }
        }
        _ => bail!("Format d’export inconnu."),
    }
    replace(f, dest)
}

#[test]
fn saved_language_controls_report() {
    let mut store = Store::default();
    let mut m = demo();
    m.demo = false;
    store.meetings.push(m);
    for lang in ["mix", "ary", "en", "fr"] {
        store.meetings[0].brief = Some(example(lang));
        store.prefs.lang = if lang == "fr" { "en" } else { "fr" }.into();
        assert_eq!(brief_lang(&store, 0, "docx"), lang);
    }
    let old: Brief = serde_json::from_str(r#"{"summary":"original"}"#).unwrap();
    assert!(old.language.is_empty());
}
