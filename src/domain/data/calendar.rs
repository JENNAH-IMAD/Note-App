use super::*;
use chrono::{NaiveDateTime, TimeZone, Utc};
fn line(s: &str) -> String {
    let mut text = String::new();
    let mut n = 0;
    for ch in s.chars() {
        if n + ch.len_utf8() > 75 {
            text.push_str("\r\n ");
            n = 1;
        }
        text.push(ch);
        n += ch.len_utf8();
    }
    text.push_str("\r\n");
    text
}
fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\r', "")
        .replace('\n', "\\n")
        .replace(',', "\\,")
        .replace(';', "\\;")
}
pub fn export(s: &Store) -> String {
    let mut out =
        String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Appel Studio//Tasks//FR\r\n");
    for m in s.meetings.iter().chain([&s.personal]).filter(|m| !m.demo) {
        for a in m.actions() {
            let done = status(m, a) == "Terminé";
            out.push_str("BEGIN:VTODO\r\n");
            for l in [
                format!("UID:{}@appelstudio", escape(&a.id)),
                format!("DTSTAMP:{}", Utc::now().format("%Y%m%dT%H%M%SZ")),
                format!("SUMMARY:{}", escape(&a.title)),
                format!("STATUS:{}", if done { "COMPLETED" } else { "NEEDS-ACTION" }),
            ] {
                out.push_str(&line(&l));
            }
            if let Some(d) = a.due.as_deref().and_then(|v| v.parse::<NaiveDate>().ok()) {
                out.push_str(&line(&format!("DUE;VALUE=DATE:{}", d.format("%Y%m%d"))));
            }
            out.push_str("END:VTODO\r\n");
        }
    }
    out.push_str("END:VCALENDAR\r\n");
    out
}
pub fn parse(raw: &str) -> Result<Vec<Meeting>> {
    let mut events = vec![];
    let mut event = None;
    for row in raw
        .replace("\r\n", "\n")
        .replace("\n ", "")
        .replace("\n\t", "")
        .lines()
    {
        if row == "BEGIN:VEVENT" {
            event = Some(Meeting {
                uuid: uid(),
                ..Default::default()
            });
            continue;
        }
        if row == "END:VEVENT" {
            let m = event.take().context("Événement incomplet")?;
            ensure!(
                !m.id.is_empty() && !m.date.is_empty() && !m.title.is_empty(),
                "Événement incomplet"
            );
            events.push(m);
            continue;
        }
        let Some(m) = event.as_mut() else { continue };
        let Some((key, val)) = row.split_once(':') else {
            continue;
        };
        match key.split(';').next().unwrap_or("") {
            "SUMMARY" => m.title = val.replace("\\,", ",").replace("\\;", ";"),
            "UID" => m.id = format!("ics-{val}"),
            "ATTENDEE" => m
                .participants
                .push(val.trim_start_matches("mailto:").to_string()),
            "DTSTART" => {
                let d = if let Some(utc) = val.strip_suffix('Z') {
                    Utc.from_utc_datetime(&NaiveDateTime::parse_from_str(utc, "%Y%m%dT%H%M%S")?)
                        .with_timezone(&Local)
                        .date_naive()
                } else {
                    NaiveDate::parse_from_str(val.get(..8).context("Date ICS")?, "%Y%m%d")?
                };
                m.date = d.to_string();
            }
            _ => {}
        }
    }
    ensure!(!events.is_empty(), "Aucun événement ICS");
    Ok(events)
}
#[test]
fn calendar_formats() -> Result<()> {
    let m=parse("BEGIN:VEVENT\r\nSUMMARY:Point\\, équipe\r\nUID:abc\r\nDTSTART:20261218\r\nATTENDEE:mailto:test@example.org\r\nEND:VEVENT")?;
    assert_eq!(m[0].title, "Point, équipe");
    assert_eq!(m[0].date, "2026-12-18");
    let mut s = Store::default();
    s.personal.add_task("مرحبا, équipe", "", "")?;
    let out = export(&s);
    assert!(out.contains("BEGIN:VTODO") && !out.contains("DUE;"));
    Ok(())
}
