//! Local speech recognition. All times stay on the original 16 kHz clock.
//! FFmpeg only converts unsupported media. Capture WAVs go straight to Whisper.
use anyhow::{bail, ensure, Context, Result};
pub mod optional;
use regex::{Regex, RegexBuilder};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        LazyLock,
    },
    time::{Duration, Instant},
};

const RATE: u64 = 16_000;
const BYTES_MS: u64 = RATE * 2 / 1_000;
const FRAME_MS: u64 = 20;
const PAD: u64 = 1_500;
const BATCH: usize = 18;

fn check(cancel: &AtomicBool) -> Result<()> {
    ensure!(!cancel.load(Ordering::Relaxed), "Transcription annulée.");
    Ok(())
}

/// Runs only the requested executable, without a shell or an inherited stdin.
/// Redirect logs to a private temporary file to avoid deadlocking on stderr.
fn run(
    cmd: &mut Command,
    label: &str,
    dir: &Path,
    cancel: &AtomicBool,
    mut poll: impl FnMut() -> Result<()>,
) -> Result<()> {
    check(cancel)?;
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let log = dir.join("diagnostic.log");
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(File::create(&log)?);
    let mut child = cmd.spawn().with_context(|| {
        format!("Impossible de lancer {label}. Vérifie son installation locale.")
    })?;
    loop {
        if let Err(err) = check(cancel).and_then(|_| poll()) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(err);
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    let mut f = File::open(&log)?;
                    let size = f.metadata()?.len();
                    f.seek(SeekFrom::Start(size.saturating_sub(1200)))?;
                    let mut bytes = Vec::new();
                    f.read_to_end(&mut bytes)?;
                    let tail = String::from_utf8_lossy(&bytes);
                    let reason = tail
                        .lines()
                        .rev()
                        .find(|l| !l.trim().is_empty())
                        .unwrap_or("");
                    bail!("{label} a échoué ({status}). {reason}");
                }
                return check(cancel);
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(90)),
            Err(err) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(err.into());
            }
        }
    }
}

/// Single-pass literal replacements. Capture terms with punctuation (C++, .NET)
/// are supported, and replacements cannot trigger further replacements.
struct Lexicon {
    map: HashMap<String, String>,
    pattern: Option<Regex>,
    prompt: String,
}

fn glossary_key(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '\u{0640}' | '\u{064b}'..='\u{065f}' | '\u{0670}'))
        .flat_map(char::to_lowercase)
        .collect()
}
fn glossary_pattern(key: &str) -> String {
    let mut term = String::new();
    for c in key.chars() {
        term.push_str(&regex::escape(&c.to_string()));
        if matches!(c,'\u{0621}'..='\u{063a}'|'\u{0641}'..='\u{064a}'|'\u{0671}'..='\u{06d3}') {
            term.push_str(r"[\u0640\u064b-\u065f\u0670]*");
        }
    }
    term
}

impl Lexicon {
    fn parse(input: &str, language: &str) -> Result<Self> {
        let mut map = HashMap::new();
        let mut keys = Vec::new();
        let mut vocab = Vec::<String>::new();
        ensure!(input.len() <= 65536, "Dictionnaire trop volumineux.");
        for (index, row) in input.lines().enumerate() {
            let row = row.trim();
            if row.is_empty() {
                continue;
            }
            let pair = row.split_once("=>").or_else(|| row.split_once('⇒'));
            let (old, new) = pair
                .map(|(a, b)| (a.trim(), b.trim()))
                .unwrap_or((row, row));
            ensure!([old,new].iter().all(|v|!v.is_empty()&&v.chars().count()<=100&&!v.contains('\0')),
                "Dictionnaire, ligne {}. Utilise un terme seul ou une correction comme Yousseffe => Youssef.",index+1);
            if pair.is_some() {
                let key = glossary_key(old);
                ensure!(
                    !key.is_empty(),
                    "Correction sans mot à la ligne {}",
                    index + 1
                );
                if map.insert(key.clone(), new.to_string()).is_none() {
                    keys.push(key);
                }
            }
            if vocab.len() < 32 && !vocab.iter().any(|v| v == new) {
                vocab.push(new.to_string());
            }
        }
        let pattern = if keys.is_empty() {
            None
        } else {
            keys.sort_by_key(|k| std::cmp::Reverse(k.len()));
            let terms = keys
                .iter()
                .map(|k| glossary_pattern(k))
                .collect::<Vec<_>>()
                .join("|");
            Some(
                RegexBuilder::new(&terms)
                    .case_insensitive(true)
                    .build()
                    .context("Dictionnaire trop complexe. Raccourcis les entrées.")?,
            )
        };
        let mut prompt = match language {
 "ary"=>"الدارجة المغربية، دابا، شنو، واش، غادي، خاصنا، حيت، هادشي، بزاف، مازال، ديال، بغيت، باش، غدا، واخا",
 "ma"=>"الدارجة المغربية، واش، دابا، خاصنا، غادي، ديال، واخا، شنو، باش، réunion, projet, planning, équipe, feedback",
 _=>""
}.to_owned();
        for term in vocab {
            if prompt.len() + term.len() + 2 > 360 {
                continue;
            }
            if !prompt.is_empty() {
                prompt.push_str(", ");
            }
            prompt.push_str(&term);
        }
        // A glossary entry beginning with a dash is never a CLI option.
        if prompt.starts_with('-') {
            prompt.insert(0, ' ');
        }
        Ok(Self {
            map,
            pattern,
            prompt,
        })
    }
    fn correct(&self, text: &str) -> String {
        let Some(re) = &self.pattern else {
            return text.to_owned();
        };
        let word =
            |c: char| c.is_alphanumeric() || c == '_' || matches!(c, '\u{064b}'..='\u{065f}');
        let mut result = String::new();
        let mut start = 0;
        for m in re.find_iter(text) {
            if text[..m.start()].chars().next_back().is_some_and(word)
                || text[m.end()..].chars().next().is_some_and(word)
            {
                continue;
            }
            if let Some(value) = self.map.get(&glossary_key(m.as_str())) {
                result.push_str(&text[start..m.start()]);
                result.push_str(value);
                start = m.end();
            }
        }
        result.push_str(&text[start..]);
        result
    }
}

pub const LANGUAGES: &[(&str, &str)] = &[
    ("auto", "Automatique"),
    ("ma", "Mix Maroc"),
    ("ary", "Darija marocaine"),
    ("ar", "العربية"),
    ("fr", "Français"),
    ("en", "English"),
    ("de", "Deutsch"),
    ("ru", "Русский"),
    ("uk", "Українська"),
    ("sq", "Shqip"),
    ("es", "Español"),
    ("it", "Italiano"),
    ("pt", "Português"),
    ("nl", "Nederlands"),
    ("tr", "Türkçe"),
    ("zh", "中文"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("hi", "हिन्दी"),
    ("pl", "Polski"),
    ("ro", "Română"),
    ("yue", "廣東話"),
    ("af", "Afrikaans"),
    ("am", "Amharic"),
    ("hy", "Armenian"),
    ("as", "Assamese"),
    ("az", "Azerbaijani"),
    ("ba", "Bashkir"),
    ("eu", "Basque"),
    ("be", "Belarusian"),
    ("bn", "Bengali"),
    ("bs", "Bosnian"),
    ("br", "Breton"),
    ("bg", "Bulgarian"),
    ("ca", "Catalan"),
    ("hr", "Croatian"),
    ("cs", "Czech"),
    ("da", "Danish"),
    ("et", "Estonian"),
    ("fo", "Faroese"),
    ("fi", "Finnish"),
    ("gl", "Galician"),
    ("ka", "Georgian"),
    ("el", "Greek"),
    ("gu", "Gujarati"),
    ("ht", "Haitian creole"),
    ("ha", "Hausa"),
    ("he", "Hebrew"),
    ("hu", "Hungarian"),
    ("is", "Icelandic"),
    ("id", "Indonesian"),
    ("jw", "Javanese"),
    ("kn", "Kannada"),
    ("kk", "Kazakh"),
    ("km", "Khmer"),
    ("lo", "Lao"),
    ("la", "Latin"),
    ("lv", "Latvian"),
    ("ln", "Lingala"),
    ("lt", "Lithuanian"),
    ("lb", "Luxembourgish"),
    ("mk", "Macedonian"),
    ("mg", "Malagasy"),
    ("ms", "Malay"),
    ("ml", "Malayalam"),
    ("mt", "Maltese"),
    ("mi", "Maori"),
    ("mr", "Marathi"),
    ("mn", "Mongolian"),
    ("my", "Myanmar"),
    ("ne", "Nepali"),
    ("no", "Norwegian"),
    ("nn", "Nynorsk"),
    ("oc", "Occitan"),
    ("ps", "Pashto"),
    ("fa", "Persian"),
    ("pa", "Punjabi"),
    ("sa", "Sanskrit"),
    ("sr", "Serbian"),
    ("sn", "Shona"),
    ("sd", "Sindhi"),
    ("si", "Sinhala"),
    ("sk", "Slovak"),
    ("sl", "Slovenian"),
    ("so", "Somali"),
    ("su", "Sundanese"),
    ("sw", "Swahili"),
    ("sv", "Swedish"),
    ("tl", "Tagalog"),
    ("tg", "Tajik"),
    ("ta", "Tamil"),
    ("tt", "Tatar"),
    ("te", "Telugu"),
    ("th", "Thai"),
    ("bo", "Tibetan"),
    ("tk", "Turkmen"),
    ("ur", "Urdu"),
    ("uz", "Uzbek"),
    ("vi", "Vietnamese"),
    ("cy", "Welsh"),
    ("yi", "Yiddish"),
    ("yo", "Yoruba"),
];

pub fn language_name(code: &str) -> Option<&'static str> {
    LANGUAGES
        .iter()
        .find_map(|(key, label)| (*key == code).then_some(*label))
}

fn lang(code: &str) -> Result<&'static str> {
    match code {
        "auto" | "ma" => Ok("auto"),
        "ary" | "ar" => Ok("ar"),
        _ => LANGUAGES
            .iter()
            .find_map(|(key, _)| (*key == code).then_some(*key))
            .context("Langue non reconnue. Choisis Automatique pour détecter une autre langue."),
    }
}

// This fast path only accepts the exact format produced by our recorder.
// For ongoing capture the RIFF sizes may lag, so bound reads by the file itself.
fn wav_bytes(file: &mut File, live: bool) -> Result<Option<u64>> {
    let length = file.metadata()?.len();
    if length < 44 {
        return Ok(None);
    }
    let mut h = [0u8; 44];
    file.rewind()?;
    file.read_exact(&mut h)?;
    if &h[0..4] != b"RIFF"
        || &h[8..16] != b"WAVEfmt "
        || &h[16..24] != b"\x10\0\0\0\x01\0\x01\0"
        || h[24..28] != 16000u32.to_le_bytes()
        || &h[32..40] != b"\x02\0\x10\0data"
    {
        return Ok(None);
    }
    let advertised = u32::from_le_bytes(h[40..44].try_into()?) as u64;
    if !live && (advertised == 0 || advertised > length - 44) {
        return Ok(None);
    }
    Ok(Some(if live { length - 44 } else { advertised }))
}

fn pcm(
    media: &Path,
    ffmpeg: &Path,
    scratch: &Path,
    cancel: &AtomicBool,
) -> Result<(File, u64, u64)> {
    let mut source = File::open(media).context("Aucun média lisible pour cette réunion.")?;
    if let Some(size) = wav_bytes(&mut source, false)? {
        return Ok((source, 44, size / BYTES_MS));
    }
    let path = scratch.join("mono.pcm");
    let mut cmd = Command::new(ffmpeg);
    cmd.args([
        "-nostdin",
        "-nostats",
        "-v",
        "error",
        "-protocol_whitelist",
        "file,pipe",
        "-i",
    ])
    .arg(media)
    .args([
        "-map",
        "0:a:0",
        "-vn",
        "-ac",
        "1",
        "-ar",
        "16000",
        "-c:a",
        "pcm_s16le",
        "-f",
        "s16le",
    ])
    .arg(&path);
    run(
        &mut cmd,
        "FFmpeg (extraction de la première piste audio)",
        scratch,
        cancel,
        || Ok(()),
    )?;
    let f = File::open(path)?;
    let ms = f.metadata()?.len() / BYTES_MS;
    Ok((f, 0, ms))
}

fn read_block(source: &mut File, base: u64, from: u64, to: u64) -> Result<Vec<u8>> {
    ensure!(
        from < to && to - from <= 120_000,
        "Durée d’extrait invalide."
    );
    source.seek(SeekFrom::Start(base + from * BYTES_MS))?;
    let mut bytes = vec![0; ((to - from) * BYTES_MS) as usize];
    source.read_exact(&mut bytes)?;
    Ok(bytes)
}

fn rms(bytes: &[u8]) -> f64 {
    let (mut s, mut q, mut count) = (0., 0., 0.);
    for v in bytes.as_chunks::<2>().0 {
        let x = i16::from_le_bytes([v[0], v[1]]) as f64;
        s += x;
        q += x * x;
        count += 1.;
    }
    if count == 0. {
        return 0.;
    }
    (q / count - (s / count).powi(2)).max(0.).sqrt()
}
fn audible(bytes: &[u8]) -> bool {
    bytes
        .chunks((FRAME_MS * BYTES_MS) as usize)
        .filter(|s| rms(s) >= 9.0)
        .take(3)
        .count()
        >= 3
}

/// Pick the quietest 160 ms boundary in a short search interval. A minimum
/// tail prevents tiny end windows, and raw samples are never removed.
fn boundary(source: &mut File, base: u64, from: u64, total: u64, language: &str) -> Result<u64> {
    let (min, max) = match language {
        "ma" => (11_000, 17_000),
        "auto" | "ary" | "ar" => (19_000, 26_000),
        _ => (42_000, 54_000),
    };
    if total - from <= max + 2_000 {
        return Ok(total);
    }
    let lo = from + min;
    let hi = (from + max).min(total - 5_000);
    let data = read_block(source, base, lo, hi)?;
    let levels = data
        .as_chunks::<{ (FRAME_MS * BYTES_MS) as usize }>()
        .0
        .iter()
        .map(|frame| rms(frame))
        .collect::<Vec<_>>();
    let mut best = f64::INFINITY;
    let mut selected = hi;
    for (n, part) in levels.windows(8).enumerate() {
        let score = part.iter().sum::<f64>();
        if score <= best {
            best = score;
            selected = lo + FRAME_MS * (n + 4) as u64;
        }
    }
    Ok(selected)
}

// Interpolate gain over 100 ms. Both ends of each ramp account for the
// block's peak, so a transient cannot clip or suppress an entire speaker turn.
fn level_speech(bytes: &mut [u8]) {
    const BLOCK: usize = 100 * BYTES_MS as usize;
    let targets: Vec<f32> = bytes
        .chunks(BLOCK)
        .map(|b| {
            let peak = b
                .as_chunks::<2>()
                .0
                .iter()
                .map(|v| i16::from_le_bytes([v[0], v[1]]).unsigned_abs())
                .max()
                .unwrap_or(0);
            if !(64..12000).contains(&peak) {
                1.
            } else {
                let strength = ((rms(b) as f32 - 12.) / 50.).clamp(0., 1.);
                1. + strength * ((12000. / peak as f32).min(6.) - 1.)
            }
        })
        .collect();
    for (i, b) in bytes.chunks_mut(BLOCK).enumerate() {
        let from = targets[i].min(targets[i.saturating_sub(1)]);
        let to = targets[i].min(*targets.get(i + 1).unwrap_or(&targets[i]));
        if from == 1. && to == 1. {
            continue;
        }
        let len = (b.len() / 2) as f32;
        for (j, v) in b.as_chunks_mut::<2>().0.iter_mut().enumerate() {
            let gain = from + (to - from) * (j as f32 / len);
            let sample = (i16::from_le_bytes([v[0], v[1]]) as f32 * gain).round() as i16;
            v.copy_from_slice(&sample.to_le_bytes());
        }
    }
}
fn write_clip(path: &Path, bytes: &mut [u8]) -> Result<()> {
    level_speech(bytes);
    let mut f = File::create(path)?;
    let n = bytes.len() as u32;
    f.write_all(b"RIFF")?;
    f.write_all(&(36 + n).to_le_bytes())?;
    f.write_all(b"WAVEfmt \x10\0\0\0\x01\0\x01\0")?;
    f.write_all(&16000u32.to_le_bytes())?;
    f.write_all(&32000u32.to_le_bytes())?;
    f.write_all(b"\x02\0\x10\0data")?;
    f.write_all(&n.to_le_bytes())?;
    f.write_all(bytes)?;
    Ok(())
}

#[derive(Clone, Debug)]
struct Cue {
    start: u64,
    end: u64,
    text: String,
}

#[derive(Clone, Copy, Debug)]
struct Part {
    from: u64,
    to: u64,
    first: u64,
    last: u64,
}

static TS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?m)^(\d{1,3}):(\d{2}):(\d{2})[,.](\d{3})\s+-->\s+(\d{1,3}):(\d{2}):(\d{2})[,.](\d{3})",
    )
    .unwrap()
});
static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\p{L}\p{M}\p{N}]+").unwrap());

fn parse_srt(raw: &str, part: Part, lexicon: &Lexicon) -> Result<Vec<Cue>> {
    let mut cues = Vec::new();
    let clean = raw.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    for block in clean.split("\n\n").map(str::trim).filter(|x| !x.is_empty()) {
        let caps = TS
            .captures(block)
            .context("Horodatage Whisper illisible.")?;
        let ms = |i: usize| -> Result<u64> {
            let h: u64 = caps[i].parse()?;
            let m: u64 = caps[i + 1].parse()?;
            let s: u64 = caps[i + 2].parse()?;
            let sub: u64 = caps[i + 3].parse()?;
            ensure!(m < 60 && s < 60, "Durée Whisper incorrecte.");
            Ok(part.from + ((h * 60 + m) * 60 + s) * 1000 + sub)
        };
        let start = ms(1)?;
        let end = ms(5)?.min(part.to);
        if start >= part.last || end <= part.first || start >= end {
            continue;
        }
        let words = block[caps.get(0).unwrap().end()..]
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if words.is_empty()
            || !WORD.is_match(&words)
            || matches!(
                words.to_ascii_lowercase().as_str(),
                "[blank_audio]"
                    | "[silence]"
                    | "[music]"
                    | "[musique]"
                    | "(silence)"
                    | "(music)"
                    | "(musique)"
                    | "[صمت]"
                    | "[موسيقى]"
            )
        {
            continue;
        }
        cues.push(Cue {
            start,
            end,
            text: lexicon.correct(&words),
        });
    }
    Ok(cues)
}

fn canonical(token: &str) -> String {
    token
        .chars()
        .filter(|c| !matches!(c, 'ـ' | '\u{064b}'..='\u{065f}' | '\u{0670}'))
        .map(|c| match c {
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ى' => 'ي',
            _ => c,
        })
        .flat_map(char::to_lowercase)
        .collect()
}

// Only compare words straddling a shared time window. Never remove a repeated
// phrase at another point of the meeting. Preserve the original source spelling.
fn splice(previous: &[Cue], next: &mut Vec<Cue>) {
    let (Some(last), Some(first)) = (previous.last(), next.first()) else {
        return;
    };
    if first.start >= last.end {
        return;
    }
    let prior = previous
        .iter()
        .rev()
        .take_while(|c| c.end > first.start)
        .take(5)
        .collect::<Vec<_>>();
    let left = prior
        .iter()
        .rev()
        .flat_map(|c| WORD.find_iter(&c.text))
        .map(|m| canonical(m.as_str()))
        .collect::<Vec<_>>();
    let right = next
        .iter()
        .take_while(|c| c.start < last.end)
        .take(5)
        .enumerate()
        .flat_map(|(i, c)| {
            WORD.find_iter(&c.text)
                .map(move |m| (i, m.start(), canonical(m.as_str())))
        })
        .collect::<Vec<_>>();
    let Some(shared) = (1..=left.len().min(right.len()).min(28)).rev().find(|&n| {
        left[left.len() - n..]
            .iter()
            .zip(&right)
            .all(|(a, b)| *a == b.2)
    }) else {
        return;
    };
    if shared == 1 && right[0].2.chars().count() < 5 && last.start.abs_diff(first.start) > 500 {
        return;
    }
    let end_index = right[shared - 1].0;
    if let Some(&(i, byte, _)) = right.get(shared).filter(|r| r.0 == end_index) {
        next[i].text = next[i].text[byte..].to_string();
        next[i].start = last.end.min(next[i].end.saturating_sub(1));
        next.drain(..i);
    } else {
        next.drain(..=end_index);
    }
}

fn stamp(ms: u64) -> String {
    let t = ms / 1000;
    format!("[{:02}:{:02}:{:02}]", t / 3600, t / 60 % 60, t % 60)
}

#[derive(Default)]
struct Transcript {
    rows: Vec<Cue>,
}
impl Transcript {
    fn add(&mut self, mut cues: Vec<Cue>) -> String {
        splice(&self.rows, &mut cues);
        let mut visible = String::new();
        for mut cue in cues {
            if let Some(prev) = self.rows.last_mut() {
                cue.start = cue.start.max(prev.start);
                if cue.start / 1000 == prev.start / 1000 {
                    prev.text.push(' ');
                    prev.text.push_str(&cue.text);
                    prev.end = prev.end.max(cue.end);
                    if !visible.is_empty() {
                        visible.push(' ');
                        visible.push_str(&cue.text);
                    } else {
                        visible = format!("{} {}", stamp(prev.start), prev.text);
                    }
                    continue;
                }
            }
            if !visible.is_empty() {
                visible.push('\n');
            }
            visible.push_str(&format!("{} {}", stamp(cue.start), cue.text));
            self.rows.push(cue);
        }
        visible
    }
    fn finish(self) -> String {
        self.rows
            .into_iter()
            .map(|c| format!("{} {}", stamp(c.start), c.text))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

struct Recognizer<'a> {
    exe: &'a Path,
    model: &'a Path,
    language: &'static str,
    dictionary: Lexicon,
    cancel: &'a AtomicBool,
    dir: &'a Path,
    live: bool,
}

// Reject ongoing writes on Windows. This makes the first section available
// as soon as the CLI closes the subtitle file, even during a long batch.
#[cfg(windows)]
fn subtitle_ready(files: &[Option<PathBuf>], index: usize) -> bool {
    use std::os::windows::fs::OpenOptionsExt;
    let Some(path) = &files[index] else {
        return true;
    };
    fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(path)
        .is_ok()
}
#[cfg(not(windows))]
fn subtitle_ready(files: &[Option<PathBuf>], index: usize) -> bool {
    files[index + 1..]
        .iter()
        .flatten()
        .any(|file| file.exists())
}

impl Recognizer<'_> {
    fn batch(
        &self,
        source: &mut File,
        base: u64,
        parts: &[Part],
        publish: impl FnMut(usize, Vec<Cue>),
    ) -> Result<()> {
        self.batch_inputs(
            parts,
            |_, p| read_block(source, base, p.from, p.to),
            publish,
        )
    }

    fn batch_inputs(
        &self,
        parts: &[Part],
        mut load: impl FnMut(usize, &Part) -> Result<Vec<u8>>,
        mut publish: impl FnMut(usize, Vec<Cue>),
    ) -> Result<()> {
        check(self.cancel)?;
        let mut cmd = Command::new(self.exe);
        let model = std::path::absolute(self.model)?;
        let threads = std::thread::available_parallelism()
            .map_or(4, |n| n.get().saturating_sub(1).clamp(1, 8));
        cmd.current_dir(self.dir).arg("-m").arg(model).args([
            "-l",
            self.language,
            "-t",
            &threads.to_string(),
            "-osrt",
            "-ml",
            "96",
            "-sow",
            "-bs",
            if self.live { "1" } else { "5" },
            "-bo",
            if self.live { "1" } else { "5" },
        ]);
        if !self.dictionary.prompt.is_empty() {
            cmd.arg("--prompt").arg(&self.dictionary.prompt);
        }
        let mut files = Vec::<Option<PathBuf>>::new();
        for (index, part) in parts.iter().enumerate() {
            check(self.cancel)?;
            let mut data = load(index, part)?;
            let core_start = ((part.first - part.from) * BYTES_MS) as usize;
            let core_end = ((part.last - part.from) * BYTES_MS) as usize;
            // Bypass true silence before sending any text prompt to the model.
            if !audible(&data[core_start..core_end]) {
                files.push(None);
                continue;
            }
            let id = format!("part-{index}-{}", part.first);
            let name = format!("{id}.wav");
            write_clip(&self.dir.join(&name), &mut data)?;
            cmd.arg("-f").arg(name).arg("-of").arg(&id);
            files.push(Some(self.dir.join(format!("{id}.srt"))));
        }
        // Reuse the loaded model for up to BATCH inputs. Never publish
        // partial subtitle files or combine a previous capture with this one.
        let mut pos = 0;
        let mut flush = |done: bool| -> Result<()> {
            while pos < parts.len() {
                check(self.cancel)?;
                let mut cues = Vec::new();
                if let Some(ref path) = files[pos] {
                    if !done && !subtitle_ready(&files, pos) {
                        break;
                    }
                    let raw = fs::read_to_string(path).context(
                        "Whisper n’a pas produit les sous-titres. Vérifie le modèle multilingue et la version de whisper-cli.",
                    )?;
                    cues = parse_srt(&raw, parts[pos], &self.dictionary)?;
                }
                publish(pos, cues);
                pos += 1;
            }
            Ok(())
        };
        if files.iter().any(Option::is_some) {
            let mut last_check = Instant::now();
            run(&mut cmd, "Whisper", self.dir, self.cancel, || {
                if last_check.elapsed() >= Duration::from_millis(200) {
                    flush(false)?;
                    last_check = Instant::now();
                }
                Ok(())
            })?;
        }
        flush(true)?;
        for path in files.into_iter().flatten() {
            fs::remove_file(path.with_extension("wav"))?;
            fs::remove_file(path)?;
        }
        Ok(())
    }
}

fn windows(
    source: &mut File,
    base: u64,
    begin: u64,
    total: u64,
    language: &str,
    cancel: &AtomicBool,
) -> Result<Vec<Part>> {
    let mut first = begin;
    let mut parts = Vec::new();
    while first < total {
        check(cancel)?;
        let last = boundary(source, base, first, total, language)?;
        parts.push(Part {
            from: first.saturating_sub(PAD).max(begin),
            to: (last + PAD).min(total),
            first,
            last,
        });
        first = last;
    }
    Ok(parts)
}

// Only retry uncovered intervals with sustained, varying energy. This is a
// heuristic, not speaker identification. Exclude the edges of existing cues.
fn retry_windows(
    source: &mut File,
    base: u64,
    total: u64,
    rows: &[Cue],
    cancel: &AtomicBool,
) -> Result<Vec<Part>> {
    let mut windows = Vec::new();
    let mut cursor = 0;
    for (start, end) in rows
        .iter()
        .map(|cue| (cue.start.saturating_sub(120), cue.end + 120))
        .chain([(total, total)])
    {
        let limit = start.min(total);
        while cursor + 2000 <= limit {
            check(cancel)?;
            let last = if limit - cursor > 18000 {
                cursor + 16000
            } else {
                limit
            };
            let data = read_block(source, base, cursor, last)?;
            let mut levels: Vec<_> = data
                .chunks((FRAME_MS * BYTES_MS) as usize)
                .map(rms)
                .collect();
            levels.sort_unstable_by(f64::total_cmp);
            let floor = levels[levels.len() / 5];
            if levels[levels.len() - 21] > (floor * 3.).max(40.) {
                windows.push(Part {
                    from: cursor,
                    first: cursor,
                    last,
                    to: last,
                });
            }
            cursor = last;
        }
        cursor = cursor.max(end);
    }
    Ok(windows)
}

/// Offline final pass with a new language decision per part in auto mode.
/// Progress reports 1-based part number, total, and the current text excerpt.
#[allow(clippy::too_many_arguments)]
pub fn transcribe(
    media: &Path,
    whisper: &Path,
    model: &Path,
    ffmpeg: &Path,
    language: &str,
    glossary: &str,
    precision: bool,
    progress: &mut dyn FnMut(usize, usize, &str),
    cancel: &AtomicBool,
) -> Result<Vec<crate::Evidence>> {
    check(cancel)?;
    let scratch = tempfile::Builder::new().prefix("appel-speech-").tempdir()?;
    let recognizer = Recognizer {
        exe: whisper,
        model,
        language: lang(language)?,
        dictionary: Lexicon::parse(glossary, language)?,
        cancel,
        dir: scratch.path(),
        live: false,
    };
    let (mut source, base, total) = pcm(media, ffmpeg, scratch.path(), cancel)?;
    ensure!(total > 0, "Aucune piste audio exploitable.");
    let parts = windows(&mut source, base, 0, total, language, cancel)?;
    let mut transcript = Transcript::default();
    for (batch, group) in parts.chunks(BATCH).enumerate() {
        recognizer.batch(&mut source, base, group, |index, cues| {
            let excerpt = transcript.add(cues);
            progress(batch * BATCH + index + 1, parts.len(), &excerpt);
        })?;
    }
    if precision {
        let gaps = retry_windows(&mut source, base, total, &transcript.rows, cancel)?;
        if !gaps.is_empty() {
            let mut retry = recognizer;
            // A shorter context and no vocabulary prompt for the isolated audio.
            retry.dictionary.prompt.clear();
            for group in gaps.chunks(BATCH) {
                check(cancel)?;
                retry.batch(&mut source, base, group, |_, extra| {
                    transcript.rows.extend(extra)
                })?;
            }
            transcript.rows.sort_by_key(|cue| cue.start);
        }
    }
    check(cancel)?;
    ensure!(
        !transcript.rows.is_empty(),
        "Aucune parole détectée. Vérifie le son du PC et du microphone."
    );
    Ok(transcript
        .rows
        .into_iter()
        .map(|c| crate::Evidence {
            id: crate::uid(),
            start: c.start,
            end: Some(c.end),
            text: c.text,
            kind: "segment".into(),
            language: language.into(),
            ..Default::default()
        })
        .collect())
}

#[cfg(test)]
mod tests;

/// A provisional pass over a bounded range of an active PCM capture. Millisecond
/// offsets are absolute, and a silent (or not-yet-written) range yields "".
#[allow(clippy::too_many_arguments)]
pub fn transcribe_live(
    wav: &Path,
    begin_ms: u64,
    end_ms: u64,
    whisper: &Path,
    model: &Path,
    language: &str,
    glossary: &str,
    cancel: &AtomicBool,
) -> Result<String> {
    check(cancel)?;
    let mut source = File::open(wav).context("Piste de capture introuvable.")?;
    let Some(bytes) = wav_bytes(&mut source, true)? else {
        bail!("L’aperçu en direct demande une piste WAV mono PCM 16 kHz.")
    };
    let end_ms = end_ms.min(bytes / BYTES_MS);
    if begin_ms >= end_ms {
        return Ok(String::new());
    }
    ensure!(
        end_ms - begin_ms <= 120_000,
        "Découpe l’aperçu en tranches de deux minutes maximum."
    );
    let scratch = tempfile::Builder::new().prefix("appel-live-").tempdir()?;
    let recognizer = Recognizer {
        exe: whisper,
        model,
        language: lang(language)?,
        dictionary: Lexicon::parse(glossary, language)?,
        cancel,
        dir: scratch.path(),
        live: true,
    };
    let mut transcript = Transcript::default();
    let parts = windows(&mut source, 44, begin_ms, end_ms, language, cancel)?;
    recognizer.batch(&mut source, 44, &parts, |_, cues| {
        transcript.add(cues);
    })?;
    Ok(transcript.finish())
}

/// Merge independently recognised tracks by time, never deduplicating across speakers.
fn interleave(tracks: &[(&str, String)]) -> String {
    let mut rows = Vec::new();
    for (speaker, text) in tracks {
        for line in text.lines() {
            if let Some((time, body)) = line.split_once("] ") {
                rows.push((time, format!("{time}] {speaker} · {body}")));
            }
        }
    }
    rows.sort_by_key(|(time, _)| *time);
    rows.into_iter()
        .map(|(_, text)| text)
        .collect::<Vec<_>>()
        .join("\n")
}

#[allow(clippy::too_many_arguments)]
pub fn live_capture(
    wav: &Path,
    split: bool,
    begin: u64,
    end: u64,
    whisper: &Path,
    model: &Path,
    language: &str,
    glossary: &str,
    cancel: &AtomicBool,
) -> Result<String> {
    check(cancel)?;
    ensure!(end.saturating_sub(begin) <= 120_000, "Aperçu trop long");
    let mic = wav.with_extension("micro.wav");
    let pc = wav.with_extension("pc.wav");
    if split && mic.is_file() && pc.is_file() {
        if let Ok(text) = paired_preview(
            [&mic, &pc],
            begin,
            end,
            whisper,
            model,
            language,
            glossary,
            cancel,
        ) {
            return Ok(text);
        }
        check(cancel)?;
    }
    transcribe_live(wav, begin, end, whisper, model, language, glossary, cancel)
}

/// One model load for both inputs. Keep channel boundaries through decoding and
/// overlap removal, even when both channels have a cue at the same timestamp.
#[allow(clippy::too_many_arguments)]
fn paired_preview(
    paths: [&Path; 2],
    begin: u64,
    end: u64,
    whisper: &Path,
    model: &Path,
    language: &str,
    glossary: &str,
    cancel: &AtomicBool,
) -> Result<String> {
    let scratch = tempfile::Builder::new().prefix("appel-pair-").tempdir()?;
    let recognizer = Recognizer {
        exe: whisper,
        model,
        language: lang(language)?,
        dictionary: Lexicon::parse(glossary, language)?,
        cancel,
        dir: scratch.path(),
        live: true,
    };
    let mut files = [File::open(paths[0])?, File::open(paths[1])?];
    let mut parts = Vec::new();
    let mut channels = Vec::new();
    for (channel, file) in files.iter_mut().enumerate() {
        let duration = wav_bytes(file, true)?.context("Piste PCM incomplète")? / BYTES_MS;
        for part in windows(file, 44, begin, end.min(duration), language, cancel)? {
            parts.push(part);
            channels.push(channel);
        }
    }
    let mut tracks = [Transcript::default(), Transcript::default()];
    recognizer.batch_inputs(
        &parts,
        |i, p| read_block(&mut files[channels[i]], 44, p.from, p.to),
        |i, cues| {
            tracks[channels[i]].add(cues);
        },
    )?;
    let [a, b] = tracks;
    Ok(interleave(&[
        ("Moi", a.finish()),
        ("Interlocuteurs", b.finish()),
    ]))
}
