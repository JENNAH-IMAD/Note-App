//! Adapter for optional local runtimes. No installation or network access here.
use super::*;
use serde::Deserialize;
use serde_json::json;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    Whisper,
    MoulSot,
    Fihria,
    WhisperX,
}

impl Engine {
    pub const ALL: [Self; 4] = [Self::Whisper, Self::MoulSot, Self::Fihria, Self::WhisperX];

    pub fn label(self) -> &'static str {
        match self {
            Self::Whisper => "Whisper Large V3 · multilingue",
            Self::MoulSot => "MoulSot v0.3 · darija et Mix Maroc",
            Self::Fihria => "fihrIA 1.7B · darija et Mix Maroc",
            Self::WhisperX => "WhisperX · alignement des passages",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Whisper => "whisper",
            Self::MoulSot => "moulsot",
            Self::Fihria => "fihria",
            Self::WhisperX => "whisperx",
        }
    }

    fn root(self) -> Option<PathBuf> {
        Some(
            PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
                .join("AppelStudio")
                .join("Moteurs")
                .join("STT")
                .join(self.id()),
        )
    }

    fn python(self, root: &Path) -> PathBuf {
        if self == Self::WhisperX {
            root.join("venv/Scripts/python.exe")
        } else {
            root.with_file_name("qwen").join("venv/Scripts/python.exe")
        }
    }

    pub fn ready(self) -> bool {
        self == Self::Whisper
            || self.root().is_some_and(|root| {
                root.is_absolute()
                    && self.python(&root).is_file()
                    && root.join("model/config.json").is_file()
                    && fs::read_to_string(root.join("ready"))
                        .is_ok_and(|value| value.trim() == self.id())
            })
    }

    pub fn accepts(self, language: &str) -> bool {
        !matches!(self, Self::MoulSot | Self::Fihria)
            || matches!(language, "auto" | "ma" | "ary" | "ar")
    }
}

#[derive(Deserialize)]
struct Segment {
    start: u64,
    end: u64,
    text: String,
}

fn decode(raw: &[u8], length: u64, language: &str, glossary: &str) -> Result<Vec<crate::Evidence>> {
    let lexicon = Lexicon::parse(glossary, language)?;
    let mut rows = Vec::new();
    for part in serde_json::from_slice::<Vec<Segment>>(raw)? {
        let end = part.end.min(length);
        ensure!(
            part.start < end,
            "Le moteur a retourné un horodatage invalide."
        );
        let text = lexicon.correct(&part.text.split_whitespace().collect::<Vec<_>>().join(" "));
        if !text.is_empty() {
            rows.push(crate::Evidence {
                id: crate::uid(),
                start: part.start,
                end: Some(end),
                text,
                kind: "segment".into(),
                language: language.into(),
                ..Default::default()
            });
        }
    }
    ensure!(!rows.is_empty(), "Aucune parole détectée.");
    rows.sort_by_key(|row| row.start);
    Ok(rows)
}

pub fn transcribe(
    engine: Engine,
    media: &Path,
    ffmpeg: &Path,
    language: &str,
    glossary: &str,
    cancel: &AtomicBool,
) -> Result<Vec<crate::Evidence>> {
    ensure!(
        engine != Engine::Whisper && engine.ready(),
        "{} est indisponible. Lance scripts/install-stt.ps1 -Engine {} depuis le dossier NoteAI.",
        engine.label(),
        engine.id()
    );
    ensure!(
        engine.accepts(language),
        "Choisis Mix Maroc ou utilise Whisper pour cette langue."
    );
    let root = engine.root().context("Dossier des moteurs indisponible.")?;
    let scratch = tempfile::tempdir()?;
    let dir = scratch.path();
    let media = std::path::absolute(media)?;
    let (mut file, offset, length) = pcm(&media, ffmpeg, dir, cancel)?;
    ensure!(length > 0, "Aucune piste audio exploitable.");
    let mut parts = Vec::new();
    if engine != Engine::WhisperX {
        let mut start = 0;
        while start < length {
            check(cancel)?;
            let end = boundary(&mut file, offset, start, length, "ma")?;
            if audible(&read_block(&mut file, offset, start, end)?) {
                parts.push((start, end));
            }
            start = end;
        }
        ensure!(!parts.is_empty(), "Aucune parole détectée.");
    }
    let script = dir.join("stt_worker.py");
    let job = dir.join("input.json");
    let output = dir.join("output.json");
    fs::write(&script, include_bytes!("../../../scripts/stt_worker.py"))?;
    fs::write(
        &job,
        serde_json::to_vec(&json!({
            "pcm": if offset == 0 { dir.join("mono.pcm") } else { media },
            "offset":offset, "length":length, "language":lang(language)?, "parts":parts
        }))?,
    )?;
    let mut command = Command::new(engine.python(&root));
    command
        .current_dir(dir)
        .env("HF_HOME", root.join("hf"))
        .env("TORCH_HOME", root.join("torch"))
        .env("HF_HUB_OFFLINE", "1")
        .env("TRANSFORMERS_OFFLINE", "1")
        .env("PYTHONUTF8", "1")
        .env_remove("HF_TOKEN")
        .args(["-I", "-B"])
        .arg(script)
        .arg(engine.id())
        .arg(&root)
        .arg("--job")
        .arg(job)
        .arg("--output")
        .arg(&output);
    if engine == Engine::WhisperX {
        // Some audio libraries discover FFmpeg through PATH on Windows.
        let mut search = vec![ffmpeg
            .parent()
            .context("Dossier FFmpeg absent")?
            .to_path_buf()];
        search.extend(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        ));
        command.env("PATH", std::env::join_paths(search)?);
    }
    run(&mut command, engine.label(), dir, cancel, || Ok(()))?;
    ensure!(
        output.metadata()?.len() <= 32 * 1024 * 1024,
        "Transcription trop volumineuse."
    );
    decode(&fs::read(output)?, length, language, glossary)
}

#[test]
fn validates_external_timestamps_and_preserves_unicode() {
    let good =
        r#"[{"start":5,"end":27,"text":"  دابا  réunion "},{"start":0,"end":5,"text":"hello"}]"#;
    let rows = decode(good.as_bytes(), 25, "ma", "").unwrap();
    assert_eq!(rows[1].text, "دابا réunion");
    assert_eq!(rows[1].end, Some(25));
    assert!(decode(br#"[{"start":5,"end":2,"text":"bad"}]"#, 25, "ma", "").is_err());
}
