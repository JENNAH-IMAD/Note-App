//! Local engine discovery, pinned downloads and loopback-only Ollama provisioning.
//! No network access on startup. Network requests never include a meeting or its text.
use anyhow::{bail, ensure, Context, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    env,
    fs::{self, File},
    io::{BufRead, BufReader, Read, Write},
    os::windows::fs::MetadataExt,
    os::windows::process::CommandExt,
    path::{Component, Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex, MutexGuard, OnceLock, TryLockError,
    },
    thread::sleep,
    time::{Duration, Instant, SystemTime},
};
use tempfile::tempdir_in;
use zip::ZipArchive;

const WHISPER_URL: &str =
    "https://github.com/ggml-org/whisper.cpp/releases/download/b5907/whisper-bin-x64.zip";
// ggml-org/whisper.cpp 1.9.6, x64 hash from ScoopInstaller/Main, bucket/whisper-cpp.json.
const WHISPER_SHA: &str = "ecca07b277d943e9b9f4712856a144b857271a6b333104e511e1988e80db582b";
const MODEL_URL: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3.bin";
const MODEL_SHA: &str = "64d182b440b98d5203c4f9bd541544d84c605196c4f7b845dfa11fb23594d1e2";
const FF_URL: &str = "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip";
const FF_SHA: &str = "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip.sha256";
const OLLAMA_URL: &str =
    "https://github.com/ollama/ollama/releases/download/v0.40.22/ollama-windows-amd64.zip";
const OLLAMA_SHA: &str = "8c07d3b7cdc20d8d5a5e129b44f2001e1bd55a06623c448ddcfa91673103f0a8";
const CHAT: &str = "qwen3:8b";
const LOCAL_API: &str = "http://127.0.0.1:11434/api/";
const NO_WINDOW: u32 = 0x0800_0000;
const REPARSE: u32 = 0x400;
const GIB: u64 = 1024 * 1024 * 1024;
const FF: &str = "ffmpeg.exe";
const ASR: &str = "whisper-cli.exe";
const BIN: &str = "ggml-large-v3.bin";
const LLM: &str = "ollama.exe";

type Report<'a> = &'a mut dyn FnMut(&str);
static INSTALL: Mutex<()> = Mutex::new(());
static MODEL_CACHE: OnceLock<Mutex<Option<(PathBuf, u64, SystemTime)>>> = OnceLock::new();

fn checked(cancel: &AtomicBool) -> Result<()> {
    ensure!(!cancel.load(Ordering::Relaxed), "Opération annulée.");
    Ok(())
}

fn acquire(cancel: &AtomicBool) -> Result<MutexGuard<'static, ()>> {
    loop {
        checked(cancel)?;
        match INSTALL.try_lock() {
            Ok(g) => return Ok(g),
            Err(TryLockError::Poisoned(g)) => return Ok(g.into_inner()),
            Err(TryLockError::WouldBlock) => sleep(Duration::from_millis(100)),
        }
    }
}

fn app_dir() -> Result<PathBuf> {
    let path = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .context("Dossier LocalAppData indisponible.")?;
    Ok(path.join("AppelStudio").join("Moteurs"))
}

fn in_dir(dir: &Path, name: &str, depth: u8) -> Option<PathBuf> {
    let info = fs::symlink_metadata(dir).ok()?;
    if !info.is_dir() || info.file_attributes() & REPARSE != 0 {
        return None;
    }
    let direct = dir.join(name);
    if direct.is_file() {
        return Some(direct);
    }
    if depth == 0 {
        return None;
    }
    fs::read_dir(dir)
        .ok()?
        .flatten()
        .take(256)
        .find_map(|entry| {
            if entry.file_type().ok()?.is_dir() {
                in_dir(&entry.path(), name, depth - 1)
            } else {
                None
            }
        })
}

fn find(root: &Path, key: &str, name: &str) -> Option<PathBuf> {
    for folder in [format!("{key}-Rust"), key.to_owned()] {
        if let Some(p) = in_dir(&root.join(folder), name, 5) {
            return Some(p);
        }
    }
    if name == LLM {
        if let Some(p) = env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .map(|p| p.join("Programs/Ollama/ollama.exe"))
            .filter(|p| p.is_file())
        {
            return Some(p);
        }
    }
    if name == BIN {
        return None;
    }
    // Ignore empty / relative PATH entries, never search the working directory implicitly.
    env::split_paths(&env::var_os("PATH")?)
        .filter(|d| d.is_absolute())
        .map(|d| d.join(name))
        .find(|p| p.is_file())
}

/// Cached paths only. No network, subprocess, hash check, or directory creation.
pub fn local_ffmpeg() -> Option<PathBuf> {
    find(&app_dir().ok()?, "FFmpeg", FF)
}
pub fn local_audio() -> Option<(PathBuf, PathBuf, PathBuf)> {
    let root = app_dir().ok()?;
    let model = find(&root, "Whisper-large-v3", BIN)?;
    if model.metadata().ok()?.len() <= 2 * GIB {
        return None;
    }
    Some((
        find(&root, "Whisper", ASR)?,
        model,
        find(&root, "FFmpeg", FF)?,
    ))
}
/// Detects cached files only. No network access or subprocess at startup.
pub fn available() -> (bool, bool) {
    let Ok(root) = app_dir() else {
        return (false, false);
    };
    let audio = find(&root, "Whisper", ASR).is_some()
        && find(&root, "FFmpeg", FF).is_some()
        && find(&root, "Whisper-large-v3", BIN)
            .and_then(|p| p.metadata().ok())
            .is_some_and(|m| m.len() > 2 * GIB);
    let ollama = find(&root, "Ollama", LLM).is_some();
    (audio, ollama)
}

fn curl() -> Result<Command> {
    let system = env::var_os("SystemRoot")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .context("Windows introuvable")?;
    let exe = system.join("System32/curl.exe");
    ensure!(exe.is_file(),"Le composant curl de Windows est absent. Répare Windows ou installe les moteurs manuellement.");
    let mut cmd = Command::new(exe);
    cmd.creation_flags(NO_WINDOW)
        .args([
            "--disable",
            "--silent",
            "--show-error",
            "--fail",
            "--user-agent",
            "AppelStudio/1.0",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    Ok(cmd)
}

fn curl_error(code: i32) -> &'static str {
    match code {
        5 | 6 => "nom de serveur introuvable",
        7 => "connexion refusée",
        22 => "fichier ou service indisponible",
        23 => "espace disque ou droits d’écriture insuffisants",
        28 => "délai dépassé",
        35 | 60 => "certificat ou connexion TLS invalide",
        63 => "taille de fichier excessive",
        _ => "échec du transfert",
    }
}

fn download(
    url: &str,
    dest: &Path,
    label: &str,
    max: u64,
    report: Report<'_>,
    cancel: &AtomicBool,
) -> Result<()> {
    checked(cancel)?;
    ensure!(url.starts_with("https://"), "Source HTTPS obligatoire");
    report(&format!("{label} · téléchargement initial…"));
    let mut proc = curl()?
        .args([
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--location",
            "--max-redirs",
            "7",
            "--retry",
            "2",
            "--connect-timeout",
            "18",
            "--max-time",
            "14400",
            "--speed-time",
            "90",
            "--speed-limit",
            "512",
            "--max-filesize",
        ])
        .arg(max.to_string())
        .arg("--output")
        .arg(dest)
        .arg(url)
        .spawn()
        .context("Démarrage du transfert Windows")?;
    let mut last = Instant::now();
    loop {
        if let Some(status) = proc.try_wait()? {
            let code = status.code().unwrap_or(-1);
            ensure!(
                status.success(),
                "{label} · {} ({code}). Vérifie la connexion puis réessaie.",
                curl_error(code)
            );
            break;
        }
        let size = dest.metadata().map_or(0, |m| m.len());
        if cancel.load(Ordering::Relaxed) || size > max {
            let _ = proc.kill();
            let _ = proc.wait();
            checked(cancel)?;
            bail!("{label} · téléchargement trop volumineux");
        }
        if last.elapsed() >= Duration::from_millis(400) {
            last = Instant::now();
            report(&format!("{label} · {} Mo téléchargés", size / 1_000_000));
        }
        sleep(Duration::from_millis(100));
    }
    checked(cancel)?;
    let size = dest.metadata()?.len();
    ensure!(
        size > 0 && size <= max,
        "Fichier téléchargé invalide pour {label}"
    );
    Ok(())
}

fn digest(s: &str) -> Result<String> {
    let hex = s.trim().strip_prefix("sha256:").unwrap_or(s.trim());
    ensure!(
        hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()),
        "Empreinte SHA-256 du fournisseur absente ou incorrecte."
    );
    Ok(hex.to_ascii_lowercase())
}

fn verify(file: &Path, expected: &str, cancel: &AtomicBool) -> Result<()> {
    let mut h = Sha256::new();
    let mut f = File::open(file)?;
    let mut buf = vec![0u8; 1024 * 1024];
    loop {
        checked(cancel)?;
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    ensure!(
        format!("{:x}", h.finalize()) == digest(expected)?,
        "L’empreinte SHA-256 ne correspond pas. Le fichier n’a pas été activé."
    );
    Ok(())
}

fn safe_name(p: &Path) -> bool {
    if p.as_os_str().is_empty() || p.is_absolute() {
        return false;
    }
    p.components().all(|c| {
        let Component::Normal(s) = c else {
            return false;
        };
        let name = s.to_string_lossy();
        let base = name
            .split('.')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_uppercase();
        !(name.ends_with([' ', '.'])
            || name.contains(':')
            || name.chars().any(char::is_control)
            || matches!(
                base.as_str(),
                "CON" | "AUX" | "PRN" | "NUL" | "CONIN$" | "CONOUT$"
            )
            || ((base.starts_with("COM") || base.starts_with("LPT"))
                && base.len() == 4
                && base.as_bytes()[3].is_ascii_digit()))
    })
}

fn extract(zip_path: &Path, dir: &Path, limit: u64, cancel: &AtomicBool) -> Result<()> {
    let archive = File::open(zip_path)?;
    let mut zip = ZipArchive::new(archive).context("Archive ZIP illisible")?;
    ensure!(zip.len() <= 16000, "Trop de fichiers dans l’archive.");
    let mut left = limit;
    let mut buf = vec![0u8; 256 * 1024];
    for i in 0..zip.len() {
        checked(cancel)?;
        let mut entry = zip.by_index(i)?;
        let relative = entry
            .enclosed_name()
            .context("Chemin de fichier ZIP interdit")?;
        ensure!(
            safe_name(&relative) && !entry.is_symlink(),
            "Chemin ZIP interdit"
        );
        let path = dir.join(&relative);
        if entry.is_dir() {
            fs::create_dir_all(path)?;
            continue;
        }
        ensure!(entry.size() <= left, "Taille après décompression excessive");
        fs::create_dir_all(path.parent().context("Dossier ZIP invalide")?)?;
        let mut file = File::create_new(&path)?;
        let mut n_out = 0;
        loop {
            checked(cancel)?;
            let n = entry.read(&mut buf)?;
            if n == 0 {
                break;
            }
            left = left
                .checked_sub(n as u64)
                .context("Archive trop volumineuse")?;
            n_out += n as u64;
            file.write_all(&buf[..n])?;
        }
        ensure!(n_out == entry.size(), "Archive incomplète");
    }
    Ok(())
}

fn install(
    root: &Path,
    key: &str,
    name: &str,
    report: Report<'_>,
    cancel: &AtomicBool,
) -> Result<PathBuf> {
    checked(cancel)?;
    let dest = root.join(format!("{key}-Rust"));
    ensure!(
        !dest.exists(),
        "Installation de {key} incomplète. Vérifie le dossier {}.",
        dest.display()
    );
    fs::create_dir_all(root).context("Impossible de créer le stockage local des moteurs.")?;
    let tmp = tempdir_in(root)?;
    let version = tmp.path().join("version");
    fs::create_dir(&version)?;
    let meta = tmp.path().join("checksum");
    let (url, sha, max) = match name {
        BIN => (MODEL_URL, MODEL_SHA.to_owned(), 4 * GIB),
        ASR => (WHISPER_URL, WHISPER_SHA.to_owned(), 128 * 1024 * 1024),
        FF => {
            download(FF_SHA, &meta, "Version de FFmpeg", 4096, report, cancel)?;
            let raw = fs::read_to_string(&meta)?;
            (
                FF_URL,
                digest(raw.split_whitespace().next().unwrap_or_default())?,
                400 * 1024 * 1024,
            )
        }
        LLM => (OLLAMA_URL, OLLAMA_SHA.to_owned(), 3 * GIB),
        _ => bail!("Moteur inconnu"),
    };
    let package = if name == BIN {
        version.join(BIN)
    } else {
        tmp.path().join("archive.zip")
    };
    download(url, &package, key, max, report, cancel)?;
    report(&format!("{key} · contrôle SHA-256…"));
    verify(&package, &sha, cancel)?;
    if name != BIN {
        report(&format!("{key} · extraction…"));
        extract(
            &package,
            &version,
            if name == LLM { 12 * GIB } else { 2 * GIB },
            cancel,
        )?;
    }
    let binary = in_dir(&version, name, 5)
        .with_context(|| format!("Le paquet {key} ne contient pas {name}."))?;
    let final_path = dest.join(binary.strip_prefix(&version)?);
    checked(cancel)?;
    fs::rename(&version, &dest).with_context(|| format!("Impossible d’activer le moteur {key}"))?;
    Ok(final_path)
}

fn locate(
    root: &Path,
    key: &str,
    name: &str,
    report: Report<'_>,
    cancel: &AtomicBool,
) -> Result<PathBuf> {
    checked(cancel)?;
    let existing = find(root, key, name);
    let fresh = existing.is_none();
    let p = match existing {
        Some(p) => p,
        None => install(root, key, name, report, cancel)?,
    };
    if name == BIN {
        let metadata = p.metadata()?;
        let fingerprint = (p.clone(), metadata.len(), metadata.modified()?);
        let mut cache = MODEL_CACHE
            .get_or_init(|| Mutex::new(None))
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        if cache.as_ref() != Some(&fingerprint) {
            if !fresh {
                report("Whisper Large V3 · vérification du modèle local…");
                verify(&p, MODEL_SHA, cancel).with_context(|| {
                    format!(
                        "Modèle Whisper inutilisable à cet emplacement : {}.",
                        p.display()
                    )
                })?;
            }
            *cache = Some(fingerprint);
        }
    }
    Ok(p)
}

pub fn ensure_audio(
    report: Report<'_>,
    cancel: &AtomicBool,
) -> Result<(PathBuf, PathBuf, PathBuf)> {
    let _guard = acquire(cancel)?;
    let root = app_dir()?;
    let whisper = locate(&root, "Whisper", ASR, report, cancel)?;
    let ffmpeg = locate(&root, "FFmpeg", FF, report, cancel)?;
    let model = locate(&root, "Whisper-large-v3", BIN, report, cancel)?;
    checked(cancel)?;
    Ok((whisper, model, ffmpeg))
}

pub fn ensure_ffmpeg(report: Report<'_>, cancel: &AtomicBool) -> Result<PathBuf> {
    let _guard = acquire(cancel)?;
    locate(&app_dir()?, "FFmpeg", FF, report, cancel)
}

fn local_curl(route: &str, timeout: &str) -> Result<Command> {
    let mut cmd = curl()?;
    cmd.args([
        "--noproxy",
        "*",
        "--proto",
        "=http",
        "--connect-timeout",
        "2",
        "--max-time",
        timeout,
        "--max-filesize",
        "16777216",
        "--no-buffer",
    ])
    .arg(format!("{LOCAL_API}{route}"));
    Ok(cmd)
}

fn installed_model(tags: &Value) -> Result<bool> {
    let models = tags["models"]
        .as_array()
        .context("Le port 11434 ne fournit pas la liste des modèles Ollama.")?;
    Ok(models
        .iter()
        .any(|v| v["name"] == CHAT || v["model"] == CHAT))
}

/// None only if no process is listening. Unexpected services must not receive a model pull.
fn ollama_state() -> Result<Option<bool>> {
    let out = local_curl("tags", "5")?.stdout(Stdio::piped()).output()?;
    if out.status.code() == Some(7) {
        return Ok(None);
    }
    ensure!(
        out.status.success(),
        "Ollama ne répond pas correctement sur le port local 11434."
    );
    Ok(Some(installed_model(
        &serde_json::from_slice(&out.stdout).context("Réponse inattendue sur le port 11434.")?,
    )?))
}

fn format_progress(line: &str) -> Result<Option<String>> {
    let item: Value =
        serde_json::from_str(line).context("Réponse de téléchargement Ollama invalide")?;
    if let Some(err) = item["error"].as_str() {
        bail!(
            "Téléchargement du modèle interrompu : {}",
            err.chars().take(180).collect::<String>()
        );
    }
    if let Some(bytes) = item["completed"].as_u64() {
        let suffix = item["total"]
            .as_u64()
            .map(|n| format!(" / {}", n / 1_000_000))
            .unwrap_or_default();
        return Ok(Some(format!("Qwen3 · {}{suffix} Mo", bytes / 1_000_000)));
    }
    Ok(None)
}

fn pull(report: Report<'_>, cancel: &AtomicBool) -> Result<()> {
    report("Qwen3 8B · téléchargement initial du modèle local…");
    let tmp = tempfile::tempdir()?;
    let path = tmp.path().join("progress");
    let mut proc = local_curl("pull", "14400")?
        .args([
            "--header",
            "Content-Type: application/json",
            "--data-binary",
        ])
        .arg(json!({"model":CHAT,"stream":true}).to_string())
        .stdout(Stdio::from(File::create(&path)?))
        .spawn()?;
    let result = (|| {
        let mut input = BufReader::new(File::open(path)?);
        let mut line = String::new();
        let mut last = Instant::now();
        loop {
            checked(cancel)?;
            let done = proc.try_wait()?;
            loop {
                let n = input.read_line(&mut line)?;
                ensure!(line.len() < 65536, "Réponse du moteur local trop longue.");
                if n == 0 {
                    break;
                }
                if line.ends_with('\n') {
                    if !line.trim().is_empty() {
                        if let Some(message) = format_progress(&line)? {
                            if last.elapsed() >= Duration::from_millis(350) {
                                report(&message);
                                last = Instant::now();
                            }
                        }
                    }
                    line.clear();
                }
            }
            if let Some(status) = done {
                ensure!(status.success(),"Échec du téléchargement de Qwen3. Vérifie Internet et l’espace disque puis réessaie.");
                if !line.trim().is_empty() {
                    format_progress(&line)?;
                }
                break;
            }
            sleep(Duration::from_millis(200));
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = proc.kill();
        let _ = proc.wait();
    }
    result
}

pub fn ensure_ollama(report: Report<'_>, cancel: &AtomicBool) -> Result<()> {
    let _guard = acquire(cancel)?;
    let mut state = ollama_state()?;
    if state.is_none() {
        let exe = locate(&app_dir()?, "Ollama", LLM, report, cancel)?;
        checked(cancel)?;
        report("Démarrage d’Ollama sur ce PC…");
        let mut proc = Command::new(&exe)
            .current_dir(exe.parent().context("Dossier Ollama manquant")?)
            .arg("serve")
            .env("OLLAMA_HOST", "127.0.0.1:11434")
            .env("OLLAMA_NO_CLOUD", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(NO_WINDOW)
            .spawn()
            .context("Impossible de lancer Ollama.")?;
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(40) {
            checked(cancel)?;
            sleep(Duration::from_millis(250));
            state = ollama_state()?;
            if state.is_some() || proc.try_wait()?.is_some() {
                break;
            }
        }
        ensure!(
            state.is_some(),
            "Impossible de démarrer Ollama sur le port local 11434."
        );
    }
    if state == Some(false) {
        checked(cancel)?;
        pull(report, cancel)?;
        ensure!(
            ollama_state()? == Some(true),
            "Le modèle Qwen3 8B est incomplet. Relance l’analyse."
        );
    }
    checked(cancel)?;
    report("Qwen3 8B prêt sur cet ordinateur.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valid_vendor_digest() {
        for expected in [WHISPER_SHA, OLLAMA_SHA, MODEL_SHA] {
            assert_eq!(digest(expected).unwrap(), expected);
        }
        assert!(digest("sha256:xyz").is_err());
    }
    #[test]
    fn locked_archive_paths() {
        for item in [
            "../file",
            "..\\file",
            "C:\\test",
            "/root",
            "dll:stream",
            "com1.txt",
            "bad.",
            "folder/con.dll",
        ] {
            assert!(!safe_name(Path::new(item)), "{item}");
        }
        assert!(safe_name(Path::new("Release/whisper-cli.exe")));
    }
    #[test]
    fn extract_good_and_reject_bad_zip() -> Result<()> {
        use zip::{write::SimpleFileOptions, ZipWriter};
        let tmp = tempfile::tempdir()?;
        let file = tmp.path().join("in.zip");
        let out = tmp.path().join("unpacked");
        let cancel = AtomicBool::new(false);
        for (entry, limit, ok) in [
            ("bin/whisper-cli.exe", 5, true),
            ("../file", 5, false),
            ("big", 3, false),
        ] {
            let mut writer = ZipWriter::new(File::create(&file)?);
            writer.start_file(entry, SimpleFileOptions::default())?;
            writer.write_all(b"HELLO")?;
            writer.finish()?;
            assert_eq!(extract(&file, &out, limit, &cancel).is_ok(), ok);
        }
        assert_eq!(fs::read(out.join("bin/whisper-cli.exe"))?, b"HELLO");
        assert!(!tmp.path().join("file").exists());
        Ok(())
    }
    #[test]
    fn cancelled_before_network() {
        assert!(ensure_audio(&mut |_| panic!(), &AtomicBool::new(true)).is_err());
        assert!(ensure_ollama(&mut |_| panic!(), &AtomicBool::new(true)).is_err());
    }
    #[test]
    fn ollama_model_and_progress() {
        assert!(installed_model(&json!({"models":[{"name":"qwen3:8b"}]})).unwrap());
        assert!(!installed_model(&json!({"models":[{"name":"qwen3:8b-cloud"}]})).unwrap());
        assert!(installed_model(&json!({})).is_err());
        assert_eq!(
            format_progress(r#"{"completed":4000000,"total":8000000}"#)
                .unwrap()
                .unwrap(),
            "Qwen3 · 4 / 8 Mo"
        );
        assert!(format_progress(r#"{"error":"broken"}"#).is_err());
    }
    #[test]
    fn model_verification_and_legacy_reuse() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let path = tmp.path().join("Whisper/Release");
        fs::create_dir_all(&path)?;
        fs::write(path.join(ASR), b"abc")?;
        assert_eq!(find(tmp.path(), "Whisper", ASR), Some(path.join(ASR)));
        let cancel = AtomicBool::new(false);
        assert!(verify(&path.join(ASR), MODEL_SHA, &cancel).is_err());
        assert!(verify(
            &path.join(ASR),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            &cancel
        )
        .is_ok());
        Ok(())
    }
}
