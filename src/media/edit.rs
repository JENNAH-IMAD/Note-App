//! Montage non destructif. Les repères restent toujours dans le temps du fichier source.
use anyhow::{bail, ensure, Context, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicU64, Ordering},
        LazyLock, Mutex,
    },
    time::{Duration, Instant},
};
use tempfile::{Builder, TempPath};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Clip {
    pub start: f64,
    pub text: String,
    #[serde(default)]
    pub drop: bool,
}

fn seconds(raw: &str) -> Option<f64> {
    let mut parts = raw.trim().split(':').rev();
    let secs: f64 = parts.next()?.replace(',', ".").parse().ok()?;
    let mins: u32 = parts.next()?.parse().ok()?;
    let hour = parts.next();
    let hours: u32 = hour.unwrap_or("0").parse().ok()?;
    if parts.next().is_some() || !(0.0..60.0).contains(&secs) || (hour.is_some() && mins >= 60) {
        return None;
    }
    Some(hours as f64 * 3600.0 + mins as f64 * 60.0 + secs)
}

fn caption(line: &str) -> String {
    static VOICE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)<v(?:\.[^ >]+)?\s+([^>]+)>").unwrap());
    static TAGS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)</?(?:v|i|u|b|c|font|ruby|rt|lang)(?:[. ][^>]*)?>|<[0-9:.]+>").unwrap()
    });
    TAGS.replace_all(&VOICE.replace_all(line, "$1 : "), "")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
}

/// SRT/VTT : un repère vide signale un silence. Une ligne sans horodatage vaut -1.
pub fn clips(text: &str) -> Vec<Clip> {
    static STAMP: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r"^\s*\[((?:\d+:)?\d+:\d{2}(?:[.,]\d+)?)(?:\s*-->\s*((?:\d+:)?\d+:\d{2}(?:[.,]\d+)?))?\]\s*(.*)$"
    ).unwrap()
    });
    static CUE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r"^\s*((?:\d+:)?\d+:\d{2}(?:[.,]\d+)?)\s*-->\s*((?:\d+:)?\d+:\d{2}(?:[.,]\d+)?)(?:\s+.*)?$"
    ).unwrap()
    });
    let lines: Vec<_> = text
        .trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .collect();
    let cues = lines.iter().any(|s| CUE.is_match(s));
    let mut result: Vec<Clip> = vec![];
    let mut previous_end = None;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        i += 1;
        if line.is_empty() {
            continue;
        }
        let (start, end, phrase) = if let Some(c) = CUE.captures(line) {
            let mut words = vec![];
            while i < lines.len() && !lines[i].is_empty() && !CUE.is_match(lines[i]) {
                if lines[i].parse::<usize>().is_ok()
                    && lines.get(i + 1).is_some_and(|s| CUE.is_match(s))
                {
                    break;
                }
                words.push(caption(lines[i]));
                i += 1;
            }
            (
                seconds(&c[1]).unwrap_or(-1.0),
                seconds(&c[2]),
                words.join(" "),
            )
        } else if let Some(c) = STAMP.captures(line) {
            (
                seconds(&c[1]).unwrap_or(-1.0),
                c.get(2).and_then(|s| seconds(s.as_str())),
                c[3].to_owned(),
            )
        } else if cues {
            continue;
        } else {
            (-1.0, None, line.to_owned())
        };
        if let Some(stop) = previous_end {
            if stop + 0.0005 < start {
                result.push(Clip {
                    start: stop,
                    ..Default::default()
                });
            }
        }
        previous_end = end.filter(|e| *e > start);
        if let Some(last) = result.last_mut() {
            if start >= 0.0 && (last.start - start).abs() < 0.0005 {
                if !last.text.is_empty() {
                    last.text.push('\n');
                }
                last.text.push_str(&phrase);
                continue;
            }
        }
        result.push(Clip {
            start,
            text: phrase,
            drop: false,
        });
    }
    if let Some(stop) = previous_end {
        result.push(Clip {
            start: stop,
            ..Default::default()
        });
    }
    result
}

pub fn text(clips: &[Clip]) -> String {
    clips
        .iter()
        .filter(|c| !c.drop && !c.text.trim().is_empty())
        .map(|c| c.text.trim())
        .collect::<Vec<_>>()
        .join("\n")
}

fn check_time(clips: &[Clip], total: f64) -> Result<()> {
    ensure!(
        total.is_finite() && total > 0. && total <= 604800.,
        "Durée du média invalide."
    );
    let mut last = -1.;
    for c in clips {
        ensure!(
            c.start >= 0. && c.start.is_finite(),
            "La coupe exige une transcription horodatée."
        );
        ensure!(
            c.start > last,
            "Les repères doivent être strictement croissants."
        );
        ensure!(
            c.start < total || (c.text.is_empty() && c.start <= total + 0.1),
            "Un repère dépasse la durée du média."
        );
        last = c.start;
    }
    Ok(())
}

/// Intervalles semi-ouverts conservés. L'introduction avant le premier repère est gardée.
pub fn ranges(clips: &[Clip], total: f64) -> Result<Vec<(f64, f64)>> {
    if !clips.iter().any(|c| c.drop) {
        check_time(&[], total)?;
        return Ok(vec![(0., total)]);
    }
    check_time(clips, total)?;
    let mut kept = Vec::new();
    let mut cursor = 0.;
    for (i, c) in clips.iter().enumerate() {
        if !c.drop {
            continue;
        }
        if c.start > cursor {
            kept.push((cursor, c.start.min(total)));
        }
        cursor = clips.get(i + 1).map_or(total, |n| n.start.min(total));
    }
    if cursor < total {
        kept.push((cursor, total));
    }
    ensure!(
        !kept.is_empty(),
        "Tout le média est coupé. Rétablis un passage."
    );
    Ok(kept)
}

fn srt_time(s: f64) -> String {
    let t = (s * 1000.).round() as u64;
    format!(
        "{:02}:{:02}:{:02},{:03}",
        t / 3600000,
        t / 60000 % 60,
        t / 1000 % 60,
        t % 1000
    )
}

fn srt(clips: &[Clip], total: f64) -> Result<String> {
    check_time(clips, total)?;
    let mut result = String::new();
    let mut removed = 0.0;
    let mut n = 0;
    for (i, c) in clips.iter().enumerate() {
        let end = clips.get(i + 1).map_or(total, |x| x.start).min(total);
        if c.drop {
            removed += (end - c.start).max(0.);
            continue;
        }
        if c.text.trim().is_empty() || end <= c.start {
            continue;
        }
        n += 1;
        let body = c
            .text
            .lines()
            .filter(|s| !s.trim().is_empty())
            .collect::<Vec<_>>()
            .join("\r\n");
        result.push_str(&format!(
            "{n}\r\n{} --> {}\r\n{body}\r\n\r\n",
            srt_time(c.start - removed),
            srt_time(end - removed)
        ));
    }
    ensure!(n > 0, "Aucun sous-titre à exporter.");
    Ok(result)
}

struct Wave {
    file: File,
    _backing: Option<TempPath>,
    offset: u64,
    frames: u64,
    channels: u16,
    rate: u32,
    bits: u16,
    floating: bool,
}
fn u16le(p: &[u8]) -> u16 {
    u16::from_le_bytes([p[0], p[1]])
}
fn u32le(p: &[u8]) -> u32 {
    u32::from_le_bytes([p[0], p[1], p[2], p[3]])
}

impl Wave {
    fn open(path: &Path) -> Result<Self> {
        let mut f = File::open(path)?;
        let len = f.metadata()?.len();
        let mut riff = [0u8; 12];
        f.read_exact(&mut riff)?;
        ensure!(
            &riff[..4] == b"RIFF" && &riff[8..] == b"WAVE",
            "Conteneur WAV non pris en charge."
        );
        let mut format = None;
        let mut audio = None;
        while f.stream_position()? + 8 <= len {
            let mut hdr = [0u8; 8];
            f.read_exact(&mut hdr)?;
            let size = u32le(&hdr[4..]) as u64;
            let pos = f.stream_position()?;
            ensure!(pos + size <= len, "Bloc WAV tronqué.");
            match &hdr[..4] {
                b"fmt " => {
                    ensure!(size >= 16, "Format WAV incomplet.");
                    let mut buf = [0u8; 40];
                    f.read_exact(&mut buf[..size.min(40) as usize])?;
                    let mut format_id = u16le(&buf);
                    if format_id == 65534 && size >= 40 {
                        format_id = u16le(&buf[24..]);
                    }
                    let channels = u16le(&buf[2..]);
                    let rate = u32le(&buf[4..]);
                    let bits = u16le(&buf[14..]);
                    ensure!(
                        (1..=2).contains(&channels) && (4000..=384000).contains(&rate),
                        "Canaux ou fréquence WAV non pris en charge."
                    );
                    ensure!(
                        (format_id == 1 && matches!(bits, 8 | 16 | 24 | 32))
                            || (format_id == 3 && bits == 32),
                        "Format WAV à convertir par FFmpeg."
                    );
                    ensure!(
                        u16le(&buf[12..]) == channels * (bits / 8),
                        "Alignement WAV incohérent."
                    );
                    format = Some((channels, rate, bits, format_id == 3));
                }
                b"data" => audio = Some((pos, size)),
                _ => {}
            }
            if format.is_some() && audio.is_some() {
                break;
            }
            f.seek(SeekFrom::Start(pos + size + (size & 1)))?;
        }
        let (channels, rate, bits, floating) = format.context("Format WAV absent.")?;
        let (offset, length) = audio.context("Piste WAV absente.")?;
        let block = u64::from(channels * bits / 8);
        ensure!(
            length >= block && length % block == 0,
            "Piste WAV vide ou tronquée."
        );
        Ok(Self {
            file: f,
            _backing: None,
            offset,
            frames: length / block,
            channels,
            rate,
            bits,
            floating,
        })
    }
    fn block(&self) -> u64 {
        u64::from(self.channels * self.bits / 8)
    }
    fn duration(&self) -> f64 {
        self.frames as f64 / self.rate as f64
    }
    fn frame(&self, seconds: f64) -> u64 {
        ((seconds * self.rate as f64).round() as u64).min(self.frames)
    }
    fn seek(&mut self, frame: u64) -> Result<()> {
        self.file
            .seek(SeekFrom::Start(self.offset + frame * self.block()))?;
        Ok(())
    }
    fn copy(&mut self, path: &Path, spans: &[(f64, f64)]) -> Result<()> {
        let frames = spans
            .iter()
            .map(|&(a, b)| self.frame(b) - self.frame(a))
            .sum::<u64>();
        let block = self.block();
        let size = frames * block;
        ensure!(
            size > 0 && size + 38 <= u32::MAX as u64,
            "Export WAV vide ou trop grand."
        );
        let mut out = File::create(path)?;
        let size = size as u32;
        out.write_all(b"RIFF")?;
        out.write_all(&(size + 36 + (size & 1)).to_le_bytes())?;
        out.write_all(b"WAVEfmt \x10\x00\x00\x00")?;
        out.write_all(&(if self.floating { 3u16 } else { 1 }).to_le_bytes())?;
        out.write_all(&self.channels.to_le_bytes())?;
        out.write_all(&self.rate.to_le_bytes())?;
        out.write_all(&(self.rate * block as u32).to_le_bytes())?;
        out.write_all(&(block as u16).to_le_bytes())?;
        out.write_all(&self.bits.to_le_bytes())?;
        out.write_all(b"data")?;
        out.write_all(&size.to_le_bytes())?;
        for &(a, b) in spans {
            let (i, j) = (self.frame(a), self.frame(b));
            self.seek(i)?;
            let bytes = (j - i) * block;
            let done = io::copy(&mut (&mut self.file).take(bytes), &mut out)?;
            ensure!(
                done == bytes,
                "Le fichier source a changé pendant la copie."
            );
        }
        if size % 2 == 1 {
            out.write_all(&[0])?;
        }
        out.sync_all()?;
        Ok(())
    }
    fn value(&self, s: &[u8]) -> f32 {
        let x = match self.bits {
            8 => (s[0] as f32 - 128.) / 128.,
            16 => u16le(s) as i16 as f32 / 32768.,
            24 => i32::from_le_bytes([0, s[0], s[1], s[2]]) as f32 / 2147483648.,
            _ if self.floating => f32::from_bits(u32le(s)),
            _ => u32le(s) as i32 as f32 / 2147483648.,
        };
        if x.is_finite() {
            x.clamp(-1., 1.)
        } else {
            0.
        }
    }
}

pub(super) fn cmd(exe: &Path) -> Command {
    let mut c = Command::new(exe);
    c.stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x08000000);
    }
    c
}
fn tool(ffmpeg: Option<&Path>) -> Result<&Path> {
    ffmpeg
        .filter(|p| p.is_file())
        .context("Ce format nécessite FFmpeg. Installe le moteur local dans les réglages.")
}
fn source(media: &Path) -> Result<PathBuf> {
    ensure!(media.is_file(), "Enregistrement introuvable.");
    Ok(std::path::absolute(media)?)
}
fn input(ff: &Path, media: &Path) -> Result<Command> {
    let mut c = cmd(ff);
    c.args([
        "-hide_banner",
        "-nostdin",
        "-y",
        "-protocol_whitelist",
        "file,pipe",
        "-i",
    ])
    .arg(source(media)?);
    Ok(c)
}
fn finish(c: &mut Command) -> Result<()> {
    let out = c
        .args(["-v", "error"])
        .output()
        .context("Impossible de lancer FFmpeg.")?;
    if !out.status.success() {
        bail!(
            "FFmpeg n’a pas pu traiter le média. {}",
            String::from_utf8_lossy(&out.stderr)
                .chars()
                .take(340)
                .collect::<String>()
        );
    }
    Ok(())
}
fn scratch_wav() -> Result<TempPath> {
    Ok(Builder::new().suffix(".wav").tempfile()?.into_temp_path())
}
fn decoded(media: &Path, ffmpeg: Option<&Path>) -> Result<Wave> {
    if let Ok(w) = Wave::open(media) {
        return Ok(w);
    }
    let tmp = scratch_wav()?;
    finish(
        input(tool(ffmpeg)?, media)?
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
            ])
            .arg(&tmp),
    )?;
    let mut w = Wave::open(&tmp)?;
    w._backing = Some(tmp);
    Ok(w)
}
pub fn duration(media: &Path, ffmpeg: Option<&Path>) -> Result<f64> {
    if let Ok(w) = Wave::open(media) {
        return Ok(w.duration());
    }
    let ff = tool(ffmpeg)?;
    let probe = ff.with_file_name("ffprobe.exe");
    if probe.is_file() {
        let out = cmd(&probe)
            .args([
                "-v",
                "error",
                "-protocol_whitelist",
                "file,pipe",
                "-show_entries",
                "format=duration",
                "-of",
                "default=nokey=1:noprint_wrappers=1",
            ])
            .arg(source(media)?)
            .output()?;
        if let Ok(d) = String::from_utf8_lossy(&out.stdout).trim().parse::<f64>() {
            if d.is_finite() && d > 0. {
                return Ok(d);
            }
        }
    }
    // Certains fichiers WebM issus d'une capture en direct n'ont pas de durée déclarée.
    let out = input(ff, media)?
        .args([
            "-v",
            "error",
            "-map",
            "0",
            "-c",
            "copy",
            "-progress",
            "pipe:1",
            "-nostats",
            "-f",
            "null",
            "-",
        ])
        .output()?;
    let us = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.strip_prefix("out_time_us=")?.parse::<u64>().ok())
        .max()
        .unwrap_or(0);
    if out.status.success() && us > 0 {
        return Ok(us as f64 / 1_000_000.);
    }
    Ok(decoded(media, ffmpeg)?.duration())
}

/// Une amplitude par fenêtre, répartie sur tout le fichier, bornée entre 0 et 1.
pub fn peaks(media: &Path, ffmpeg: Option<&Path>) -> Result<Vec<f32>> {
    let mut wave = decoded(media, ffmpeg)?;
    let width = wave.frames.div_ceil(8192).max(u64::from(wave.rate) / 50);
    let mut bars = vec![0f32; wave.frames.div_ceil(width) as usize];
    let block = wave.block() as usize;
    let mut buf = vec![0u8; block * 8192];
    let mut i = 0;
    wave.seek(0)?;
    while i < wave.frames {
        let len = block * ((wave.frames - i).min(8192) as usize);
        wave.file.read_exact(&mut buf[..len])?;
        for frame in buf[..len].chunks_exact(block) {
            let bar = &mut bars[(i / width) as usize];
            for s in frame.chunks_exact(wave.bits as usize / 8) {
                *bar = bar.max(wave.value(s).abs());
            }
            i += 1;
        }
    }
    Ok(bars)
}

fn extension(path: &Path) -> String {
    path.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase()
}

/// Un seul décodage, sans créer un décodeur par extrait. Les trous de la vidéo sont
/// retirés de ses horodatages sans substituer un taux d'images fixe à une vidéo VFR.
fn filters(spans: &[(f64, f64)], clean: bool) -> (String, String) {
    let mut keep = vec![];
    let mut shifts = vec![];
    let mut prev = 0.;
    for &(start, end) in spans {
        keep.push(format!("gte(t,{start:.6})*lt(t,{end:.6})"));
        if start > prev {
            shifts.push(format!("{:.6}*gte(T,{start:.6})", start - prev));
        }
        prev = end;
    }
    let keep = keep.join("+");
    let shift = if shifts.is_empty() {
        "0".to_owned()
    } else {
        shifts.join("+")
    };
    let video = format!("setpts=PTS-STARTPTS,select='{keep}',setpts='PTS-({shift})/TB'");
    let mut audio=format!("asetpts=PTS-STARTPTS,asetnsamples=n=128:p=0,aselect='{keep}',asetpts='PTS-({shift})/TB',aresample=async=1:first_pts=0");
    if clean {
        audio.push_str(",afftdn=nf=-25,alimiter=limit=0.94:latency=1");
    }
    (video, audio)
}

fn encode(
    ff: &Path,
    media: &Path,
    dest: &Path,
    ext: &str,
    spans: &[(f64, f64)],
    clean: bool,
) -> Result<()> {
    let video = ext == "mp4";
    let (vf, af) = filters(spans, clean);
    let mut c = input(ff, media)?;
    let mut script = Builder::new().suffix(".filter").tempfile()?;
    if video {
        writeln!(script, "[0:v:0]{vf},pad=ceil(iw/2)*2:ceil(ih/2)*2[v];")?;
    }
    writeln!(script, "[0:a:0]{af}[a]")?;
    let script = script.into_temp_path();
    c.arg("-filter_complex_script").arg(&script);
    if video {
        c.args([
            "-map",
            "[v]",
            "-c:v",
            "libx264",
            "-crf",
            "19",
            "-preset",
            "veryfast",
            "-pix_fmt",
            "yuv420p",
            "-fps_mode",
            "vfr",
            "-movflags",
            "+faststart",
        ]);
    }
    c.args(["-map", "[a]", "-map_metadata", "-1"]);
    match ext {
        "mp4" | "m4a" => c.args(["-c:a", "aac", "-b:a", "192k"]),
        "mp3" => c.args(["-c:a", "libmp3lame", "-q:a", "2"]),
        "wav" => c.args(["-c:a", "pcm_s16le"]),
        "flac" => c.args(["-c:a", "flac"]),
        _ => bail!("Format de sortie non pris en charge."),
    };
    finish(c.arg(dest))
}

/// Le fichier final n'est remplacé qu'après l'écriture réussie d'une copie temporaire.
pub fn export(
    media: &Path,
    dest: &Path,
    clips: &[Clip],
    ffmpeg: Option<&Path>,
    clean: bool,
) -> Result<()> {
    let ext = extension(dest);
    ensure!(
        matches!(
            ext.as_str(),
            "txt" | "srt" | "wav" | "mp4" | "mp3" | "flac" | "m4a"
        ),
        "Choisis TXT, SRT, WAV, MP4, MP3, FLAC ou M4A."
    );
    if dest.exists() {
        ensure!(
            dest.is_file() && !dest.is_symlink(),
            "Destination non valide."
        );
        if media.is_file() {
            ensure!(
                media.canonicalize()? != dest.canonicalize()?,
                "L’original est protégé. Choisis un autre nom."
            );
        }
    }
    let parent = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let tmp = Builder::new()
        .suffix(&format!(".{ext}"))
        .tempfile_in(parent)?
        .into_temp_path();
    match ext.as_str() {
        "txt" => {
            let body = text(clips);
            ensure!(
                !body.trim().is_empty(),
                "Il ne reste aucun texte à exporter."
            );
            fs::write(&tmp, body)?;
        }
        "srt" => {
            let explicit_end = clips
                .last()
                .filter(|c| c.text.is_empty() && c.start > 0.)
                .map(|c| c.start);
            let total=match explicit_end{
                Some(end)=>end,
                None if media.is_file()=>duration(media,ffmpeg)?,
                None=>bail!("Joins le média pour connaître la fin du dernier passage ou importe un SRT/VTT."),
            };
            fs::write(&tmp, srt(clips, total)?)?;
        }
        _ => {
            let spans = ranges(clips, duration(media, ffmpeg)?)?;
            if let ("wav", false, Ok(mut wav)) = (ext.as_str(), clean, Wave::open(media)) {
                wav.copy(&tmp, &spans)?;
            } else {
                encode(tool(ffmpeg)?, media, &tmp, &ext, &spans, clean)?;
            }
        }
    }
    ensure!(fs::metadata(&tmp)?.len() > 0, "Export vide.");
    tmp.persist(dest)
        .map_err(|e| e.error)
        .context("Impossible de remplacer le fichier de destination.")?;
    Ok(())
}

// Une seule préécoute est active. Un clic ultérieur invalide la lecture précédente.
static PLAYBACK: AtomicU64 = AtomicU64::new(0);
static SOUND: Mutex<()> = Mutex::new(());

#[cfg(windows)]
#[link(name = "winmm")]
extern "system" {
    fn PlaySoundW(file: *const u16, module: isize, flags: u32) -> i32;
}
fn stop_wave() {
    #[cfg(windows)]
    unsafe {
        // Un pointeur nul termine la lecture asynchrone de ce processus.
        PlaySoundW(std::ptr::null(), 0, 0);
    }
}

pub fn stop() {
    let _guard = SOUND.lock().unwrap_or_else(|e| e.into_inner());
    PLAYBACK.fetch_add(1, Ordering::SeqCst);
    stop_wave();
}
fn begin() -> u64 {
    let _guard = SOUND.lock().unwrap_or_else(|e| e.into_inner());
    let id = PLAYBACK.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
    stop_wave();
    id
}
fn active(id: u64) -> bool {
    PLAYBACK.load(Ordering::SeqCst) == id
}

#[cfg(windows)]
fn play_wave(path: &Path, id: u64) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    let ms = Duration::from_secs_f64(Wave::open(path)?.duration() + 0.12);
    let name: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    {
        let _guard = SOUND.lock().unwrap_or_else(|e| e.into_inner());
        if !active(id) {
            return Ok(());
        }
        // SND_FILENAME | SND_ASYNC | SND_NODEFAULT. Le chemin vit jusqu'à l'arrêt.
        ensure!(
            unsafe { PlaySoundW(name.as_ptr(), 0, 0x20003) } != 0,
            "Lecture Windows indisponible. Vérifie la sortie audio."
        );
    }
    let started = Instant::now();
    while active(id) && started.elapsed() < ms {
        std::thread::sleep(Duration::from_millis(25));
    }
    let _guard = SOUND.lock().unwrap_or_else(|e| e.into_inner());
    if active(id) {
        stop_wave();
    }
    Ok(())
}
#[cfg(not(windows))]
fn play_wave(_: &Path, _: u64) -> Result<()> {
    bail!("Le lecteur WAV natif nécessite Windows.")
}

fn preview(media: &Path, spans: &[(f64, f64)], ffmpeg: Option<&Path>, id: u64) -> Result<()> {
    if !active(id) {
        return Ok(());
    }
    if let Ok(mut wave) = Wave::open(media) {
        let copy = scratch_wav()?;
        wave.copy(&copy, spans)?;
        return play_wave(&copy, id);
    }
    let ff = tool(ffmpeg)?;
    let player = ff.with_file_name("ffplay.exe");
    if player.is_file() {
        let (vf, af) = filters(spans, false);
        if vf.len() + af.len() < 24000 {
            let mut c = cmd(&player);
            c.args([
                "-v",
                "error",
                "-autoexit",
                "-protocol_whitelist",
                "file,pipe",
                "-window_title",
                "Appel Studio · Préécoute",
            ]);
            if !matches!(
                extension(media).as_str(),
                "mp4" | "mkv" | "webm" | "mov" | "avi" | "m4v" | "flv"
            ) {
                c.arg("-nodisp");
            }
            if let [(a, b)] = spans {
                c.arg("-ss")
                    .arg(format!("{a:.6}"))
                    .arg("-t")
                    .arg(format!("{:.6}", b - a));
            } else {
                c.arg("-vf").arg(vf).arg("-af").arg(af);
            }
            c.arg("-i").arg(source(media)?);
            let mut child = c.spawn().context("Lecture FFplay impossible.")?;
            loop {
                if !active(id) {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Ok(());
                }
                if let Some(status) = child.try_wait()? {
                    if status.success() {
                        return Ok(());
                    }
                    break;
                }
                std::thread::sleep(Duration::from_millis(30));
            }
        }
    }
    let tmp = scratch_wav()?;
    encode(ff, media, &tmp, "wav", spans, false)?;
    play_wave(&tmp, id)
}

pub fn play(media: &Path, start: f64, end: f64, ffmpeg: Option<&Path>) -> Result<()> {
    ensure!(
        start >= 0.0 && start.is_finite() && end.is_finite(),
        "Repères de lecture incorrects."
    );
    let id = begin();
    let total = duration(media, ffmpeg)?;
    let last = if end <= 0.0 { total } else { end.min(total) };
    ensure!(last > start, "Le passage ne contient pas de son.");
    preview(media, &[(start, last)], ffmpeg, id)
}

pub fn play_montage(media: &Path, clips: &[Clip], total: f64, ffmpeg: Option<&Path>) -> Result<()> {
    let id = begin();
    let total = if total > 0.0 {
        total
    } else {
        duration(media, ffmpeg)?
    };
    preview(media, &ranges(clips, total)?, ffmpeg, id)
}
