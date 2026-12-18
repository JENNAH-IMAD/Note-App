use super::*;
use sha2::{Digest, Sha256};
use std::io::Read;
fn stream(mut input: impl Read, mut out: impl Write) -> Result<String> {
    let mut hash = Sha256::new();
    let mut buf = [0; 65536];
    loop {
        let n = input.read(&mut buf)?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n])?;
        hash.update(&buf[..n]);
    }
    Ok(hash
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>())
}
fn assets(s: &mut Store) -> impl Iterator<Item = &mut PathBuf> {
    s.meetings.iter_mut().flat_map(|m| {
        m.media
            .iter_mut()
            .chain(m.items.iter_mut().filter_map(|x| x.file.as_mut()))
    })
}
fn name(i: usize, path: &Path) -> Result<String> {
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
    ensure!(
        [
            "wav", "mp4", "webm", "mov", "mkv", "avi", "m4a", "mp3", "flac", "ogg", "opus", "aac",
            "png", "webp", "wmv"
        ]
        .contains(&ext.to_ascii_lowercase().as_str()),
        "Format de média inconnu"
    );
    Ok(format!("medias/{i}.{ext}"))
}
pub fn backup(mut s: Store, path: &Path) -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut tmp = NamedTempFile::new_in(path.parent().context("Dossier")?)?;
    let mut zip = ZipWriter::new(tmp.as_file_mut());
    let mut manifest = BTreeMap::new();
    let options = SimpleFileOptions::default()
        .large_file(true)
        .compression_method(zip::CompressionMethod::Stored);
    for (i, file) in assets(&mut s).enumerate() {
        let n = name(i, file)?;
        zip.start_file(&n, options)?;
        manifest.insert(
            n.clone(),
            stream(
                File::open(&file).with_context(|| format!("Média absent · {}", file.display()))?,
                &mut zip,
            )?,
        );
        *file = n.into();
    }
    database::initialize(dir.path(), &s)?;
    zip.start_file("studio.db", options)?;
    manifest.insert(
        "studio.db".into(),
        stream(File::open(dir.path().join("studio.db"))?, &mut zip)?,
    );
    zip.start_file("manifest.json", options)?;
    serde_json::to_writer(&mut zip, &manifest)?;
    zip.finish()?;
    storage::replace(tmp, path)
}
pub fn restore(path: &Path, root: &Path) -> Result<PathBuf> {
    let mut zip = zip::ZipArchive::new(File::open(path)?)?;
    let manifest: BTreeMap<String, String> =
        serde_json::from_reader(zip.by_name("manifest.json")?.take(16 << 20))?;
    let dir = tempfile::Builder::new()
        .prefix("restauration-")
        .tempdir_in(root)?;
    let mut extract = |n: &str| -> Result<()> {
        let hash = manifest.get(n).context("Manifeste incomplet")?;
        let actual = stream(zip.by_name(n)?, File::create_new(dir.path().join(n))?)?;
        ensure!(&actual == hash, "Archive endommagée");
        Ok(())
    };
    extract("studio.db")?;
    let mut s = database::read(&dir.path().join("studio.db"))?;
    fs::create_dir(dir.path().join("medias"))?;
    for (i, file) in assets(&mut s).enumerate() {
        let n = name(i, file)?;
        ensure!(file == Path::new(&n), "Lien média incorrect");
        extract(&n)?;
        *file = dir.path().join(n);
    }
    s.save(dir.path())?;
    Ok(dir.keep())
}
#[test]
fn roundtrip() -> Result<()> {
    let d = tempfile::tempdir()?;
    let p = d.path().join("test.zip");
    let mut s = Store::load(d.path())?;
    let file = d.path().join("son.wav");
    fs::write(&file, b"test")?;
    s.meetings[0].media = Some(file);
    backup(s, &p)?;
    let dest = restore(&p, d.path())?;
    assert_eq!(
        fs::read(Store::load(&dest)?.meetings[0].media.as_ref().unwrap())?,
        b"test"
    );
    Ok(())
}
