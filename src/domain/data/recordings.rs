use super::*;
use chrono::NaiveDateTime;

impl Meeting {
    pub fn is_video(&self) -> bool {
        self.media
            .as_deref()
            .is_some_and(crate::media::player::video_path)
    }
    pub fn media_time(&self) -> Option<NaiveDateTime> {
        self.recorded_at.or_else(|| {
            let stem = self.media.as_ref()?.file_stem()?.to_str()?;
            NaiveDateTime::parse_from_str(stem, "%Y%m%d-%H%M%S-%f").ok()
        })
    }
    pub fn timestamp_label(&self) -> String {
        if let Some(t) = self.media_time() {
            return t.format("%d/%m/%Y · %H:%M").to_string();
        }
        NaiveDate::parse_from_str(&self.date, "%Y-%m-%d")
            .map(|d| d.format("%d/%m/%Y").to_string())
            .unwrap_or_else(|_| self.date.clone())
    }
    pub fn source_label(&self) -> &str {
        if !self.capture_source.is_empty() {
            return &self.capture_source;
        }
        let has = |name: &str| {
            self.items
                .iter()
                .any(|r| r.kind == "piste" && r.speaker == name)
        };
        match (has("Moi"), has("Interlocuteurs")) {
            (true, true) => "Micro + PC",
            (true, false) => "Micro",
            (false, true) => "Son du PC",
            _ if self.is_video() => "Vidéo",
            _ => "Audio",
        }
    }
    pub fn media_status(&self) -> &str {
        if self.state.starts_with("Échec") {
            "À relancer"
        } else if !self.state.is_empty() {
            &self.state
        } else if self.brief.is_some() {
            "Brief prêt"
        } else if !self.transcript.is_empty() {
            "Texte prêt"
        } else if self.media.is_some() {
            "À transcrire"
        } else {
            "Sans média"
        }
    }
}
impl Store {
    pub fn recording_matches(&self, filter: u8, query: &str) -> Vec<(usize, &Meeting)> {
        let mut rows: Vec<_> = if filter == 0 {
            self.meetings.iter().enumerate().collect()
        } else {
            self.recent_media()
        };
        let q = query.trim().to_lowercase();
        rows.retain(|(_, m)| {
            (filter == 0 || m.is_video() == (filter == 2))
                && (q.is_empty()
                    || m.title.to_lowercase().contains(&q)
                    || m.transcript.to_lowercase().contains(&q))
        });
        rows
    }
    pub fn recent_media(&self) -> Vec<(usize, &Meeting)> {
        let mut rows: Vec<_> = self
            .meetings
            .iter()
            .enumerate()
            .filter(|(_, m)| !m.demo && m.media.is_some())
            .collect();
        rows.sort_by_cached_key(|(_, m)| {
            std::cmp::Reverse(m.media_time().or_else(|| {
                NaiveDate::parse_from_str(&m.date, "%Y-%m-%d")
                    .ok()?
                    .and_hms_opt(0, 0, 0)
            }))
        });
        rows
    }
}
#[test]
fn recording_history_uses_media_time_and_preserves_ids() {
    let mut s = Store::default();
    for ext in [
        "20261215-230000-000000000.wav",
        "20261216-090100-123456789.mp4",
    ] {
        s.meetings.push(Meeting {
            media: Some(ext.into()),
            ..Default::default()
        });
    }
    s.meetings.push(Meeting::default());
    let r = s.recent_media();
    assert_eq!(r.len(), 2);
    assert_eq!(r[0].0, 1);
    assert_eq!(s.recording_matches(1, "")[0].0, 0);
    assert_eq!(s.recording_matches(2, "")[0].0, 1);
    assert!(s.recording_matches(2, "absent").is_empty());
    assert!(r[0].1.is_video());
    assert_eq!(r[0].1.timestamp_label(), "16/12/2026 · 09:01");
}
