//! Local playback. Windows owns the audio clock. A bounded pipe supplies GDI video frames.
use super::edit;
use anyhow::{ensure, Context, Result};
use std::{
    io::Read,
    path::{Path, PathBuf},
    process::{Child, Stdio},
    sync::{
        mpsc::{self, Receiver, Sender, TryRecvError},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};
use windows::{
    Foundation::TimeSpan,
    Media::{
        Core::MediaSource,
        Playback::{MediaPlaybackState, MediaPlayer},
    },
    Storage::StorageFile,
    Win32::System::WinRT::*,
};
pub const WIDTH: usize = 1024;
pub const HEIGHT: usize = 576;
const FPS: u64 = 15;
#[derive(Default, Clone)]
pub struct State {
    pub ms: u64,
    pub duration: u64,
    pub playing: bool,
    pub video: bool,
    pub ready: bool,
    pub error: bool,
    pub muted: bool,
    pub frame: Option<Arc<Vec<u8>>>,
    pub peaks: Arc<Vec<f32>>,
}
pub enum Control {
    Toggle,
    Seek(u64, bool),
    Mute,
}
struct Session {
    path: PathBuf,
    send: Sender<Control>,
    updates: Receiver<State>,
}
#[derive(Default)]
pub struct Deck {
    session: Option<Session>,
    pub state: State,
    pub large: bool,
    pub followed: Option<u64>,
}
pub fn video_path(p: &Path) -> bool {
    matches!(
        p.extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_ascii_lowercase()
            .as_str(),
        "mp4" | "webm" | "avi" | "mkv" | "mov" | "m4v" | "wmv"
    )
}
impl Deck {
    pub fn load(&mut self, path: Option<&Path>, duration: u64, ff: Option<&Path>) -> bool {
        if self.session.as_ref().map(|s| s.path.as_path()) == path {
            return false;
        }
        *self = Self::default();
        if let Some(p) = path {
            self.state = State {
                duration,
                video: video_path(p),
                ..Default::default()
            };
            let (send, commands) = mpsc::channel();
            let (tx, updates) = mpsc::sync_channel(2);
            self.session = Some(Session {
                path: p.to_owned(),
                send,
                updates,
            });
            let path = p.to_owned();
            let ff = ff.map(Path::to_owned);
            thread::spawn(move || {
                let _ = run(&path, ff.as_deref(), commands, tx);
            });
        }
        true
    }
    pub fn command(&self, c: Control) {
        if let Some(s) = &self.session {
            let _ = s.send.send(c);
        }
    }
    pub fn poll(&mut self) -> bool {
        let Some(s) = &self.session else { return false };
        if self.state.error {
            return false;
        }
        let mut changed = false;
        loop {
            match s.updates.try_recv() {
                Ok(v) => {
                    self.state = v;
                    changed = true
                }
                Err(TryRecvError::Empty) => return changed,
                Err(TryRecvError::Disconnected) => {
                    self.state.error = true;
                    self.state.playing = false;
                    return true;
                }
            }
        }
    }
}
struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { RoUninitialize() }
    }
}
struct Player(MediaPlayer);
impl Drop for Player {
    fn drop(&mut self) {
        let _ = self.0.Pause();
        let _ = self.0.Close();
    }
}
struct Frames {
    child: Child,
    rx: Receiver<Vec<u8>>,
    start: u64,
    index: u64,
}
impl Drop for Frames {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Frames {
    fn open(ff: &Path, path: &Path, start: u64) -> Result<Self> {
        let filter=format!("fps={FPS},scale={WIDTH}:{HEIGHT}:force_original_aspect_ratio=decrease,pad={WIDTH}:{HEIGHT}:(ow-iw)/2:(oh-ih)/2,setsar=1");
        let offset = format!("{:.3}", start as f64 / 1000.);
        let mut child = edit::cmd(ff)
            .args([
                "-v",
                "error",
                "-nostdin",
                "-protocol_whitelist",
                "file,pipe",
                "-ss",
                &offset,
                "-i",
            ])
            .arg(path)
            .args([
                "-an", "-sn", "-vf", &filter, "-pix_fmt", "bgra", "-f", "rawvideo", "pipe:1",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let mut pipe = child.stdout.take().context("Flux vidéo")?;
        let (tx, rx) = mpsc::sync_channel(2);
        thread::spawn(move || loop {
            let mut bytes = vec![0; WIDTH * HEIGHT * 4];
            if pipe.read_exact(&mut bytes).is_err() || tx.send(bytes).is_err() {
                break;
            }
        });
        Ok(Self {
            child,
            rx,
            start,
            index: 0,
        })
    }
    fn update(&mut self, v: &mut State) -> bool {
        let target = v.ms.saturating_sub(self.start) * FPS / 1000;
        let mut changed = false;
        while self.index <= target {
            let bytes = match self.rx.try_recv() {
                Ok(data) => data,
                Err(TryRecvError::Disconnected) if self.index == 0 => {
                    v.error = true;
                    return true;
                }
                _ => break,
            };
            v.frame = Some(Arc::new(bytes));
            self.index += 1;
            changed = true;
        }
        changed
    }
}
fn run(
    path: &Path,
    ff: Option<&Path>,
    commands: Receiver<Control>,
    out: mpsc::SyncSender<State>,
) -> Result<()> {
    ensure!(path.is_file(), "Média absent");
    unsafe {
        RoInitialize(RO_INIT_MULTITHREADED)?;
    }
    let _apt = Apartment;
    let path = std::path::absolute(path)?;
    let file = StorageFile::GetFileFromPathAsync(&windows::core::HSTRING::from(path.as_os_str()))?
        .join()?;
    let player = Player(MediaPlayer::new()?);
    let p = &player.0;
    p.SetAutoPlay(false)?;
    p.SetSource(&MediaSource::CreateFromStorageFile(&file)?)?;
    let session = p.PlaybackSession()?;
    let mut state = State::default();
    let started = Instant::now();
    let mut frames = None;
    let (peak_tx, peak_rx) = mpsc::channel();
    let mut pending = vec![];
    let mut seeking = None;
    let mut dirty = true;
    loop {
        match commands.recv_timeout(Duration::from_millis(25)) {
            Ok(c) => pending.push(c),
            Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(()),
            _ => {}
        }
        let mode = session.PlaybackState()?;
        if state.ready && mode == MediaPlaybackState::None {
            anyhow::bail!("Média indisponible");
        }
        if !state.ready {
            let duration = session.NaturalDuration()?.duration;
            ensure!(
                started.elapsed() < Duration::from_secs(12),
                "Ouverture impossible"
            );
            if duration <= 0
                || mode == MediaPlaybackState::Opening
                || mode == MediaPlaybackState::None
            {
                continue;
            }
            state.duration = duration as u64 / 10000;
            state.video = session.NaturalVideoWidth()? > 0;
            state.ready = true;
            if state.video {
                if let Some(ff) = ff {
                    frames = Some(Frames::open(ff, &path, 0)?);
                }
            } else if path
                .extension()
                .is_some_and(|v| v.eq_ignore_ascii_case("wav"))
            {
                let tx = peak_tx.clone();
                let path = path.clone();
                thread::spawn(move || {
                    if let Ok(bars) = edit::peaks(&path, None) {
                        let _ = tx.send(bars);
                    }
                });
            }
        }
        if let Ok(bars) = peak_rx.try_recv() {
            state.peaks = Arc::new(bars);
            dirty = true;
        }
        for cmd in pending.drain(..) {
            dirty = true;
            let (ms, play) = match cmd {
                Control::Toggle if state.playing => {
                    p.Pause()?;
                    state.playing = false;
                    continue;
                }
                Control::Toggle if state.ms + 100 < state.duration => {
                    p.Play()?;
                    state.playing = true;
                    continue;
                }
                Control::Toggle => (0, true),
                Control::Seek(ms, play) => (
                    ms.min(
                        state
                            .duration
                            .saturating_sub(if state.video { 100 } else { 1 }),
                    ),
                    play,
                ),
                Control::Mute => {
                    state.muted = !state.muted;
                    p.SetIsMuted(state.muted)?;
                    continue;
                }
            };
            session.SetPosition(TimeSpan {
                duration: ms as i64 * 10000,
            })?;
            state.ms = ms;
            seeking = Some(Instant::now());
            if state.video {
                if let Some(ff) = ff {
                    frames = Some(Frames::open(ff, &path, ms)?);
                    state.frame = None;
                }
            }
            if play {
                p.Play()?;
                state.playing = true;
            }
        }
        let pos = session.Position()?.duration.max(0) as u64 / 10000;
        if seeking.is_some_and(|t| {
            t.elapsed() > Duration::from_millis(600) || pos.abs_diff(state.ms) < 200
        }) {
            seeking = None;
        }
        if state.playing && seeking.is_none() {
            dirty = true;
            if mode == MediaPlaybackState::Paused
                && (pos + 80 >= state.duration || state.ms + 150 >= state.duration)
            {
                state.ms = state.duration;
                state.playing = false;
            } else {
                state.ms = pos.min(state.duration);
            }
        }
        if let Some(f) = &mut frames {
            dirty |= f.update(&mut state);
            if state.error {
                anyhow::bail!("Aucune image vidéo");
            }
        }
        if dirty && out.try_send(state.clone()).is_ok() {
            dirty = false;
        }
    }
}
#[test]
#[ignore = "Nécessite les codecs Windows et FFmpeg local"]
fn local_player() -> Result<()> {
    let ff = crate::engines::local_ffmpeg().context("FFmpeg absent")?;
    let dir = tempfile::tempdir()?;
    for video in [false, true] {
        let path = dir.path().join(if video {
            "Démo écran.mp4"
        } else {
            "Démo son.wav"
        });
        let mut c = edit::cmd(&ff);
        c.args([
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "anullsrc=r=16000:cl=mono",
        ]);
        if video {
            c.args([
                "-f",
                "lavfi",
                "-i",
                "testsrc2=size=320x180:rate=15",
                "-c:v",
                "libx264",
                "-c:a",
                "aac",
            ]);
        }
        ensure!(
            c.args(["-t", "3"]).arg(&path).status()?.success(),
            "Génération"
        );
        let mut d = Deck::default();
        d.load(Some(&path), 0, Some(&ff));
        let wait = |d: &mut Deck, done: fn(&State) -> bool| -> Result<()> {
            let t = Instant::now();
            loop {
                d.poll();
                let s = &d.state;
                ensure!(
                    !s.error && t.elapsed().as_secs() < 14,
                    "Échec lecteur video={video} ready={} ms={} playing={} frame={} error={}",
                    s.ready,
                    s.ms,
                    s.playing,
                    s.frame.is_some(),
                    s.error
                );
                if done(s) {
                    return Ok(());
                }
                thread::sleep(Duration::from_millis(20));
            }
        };
        wait(&mut d, |s| s.ready && (!s.video || s.frame.is_some()))?;
        assert_eq!(d.state.video, video);
        let old_frame = d.state.frame.clone();
        d.command(Control::Mute);
        d.command(Control::Toggle);
        wait(&mut d, |s| s.muted && s.playing && s.ms >= 350)?;
        d.command(Control::Toggle);
        wait(&mut d, |s| !s.playing)?;
        d.command(Control::Seek(1700, true));
        wait(&mut d, |s| {
            s.playing && s.ms > 1900 && (!s.video || s.frame.is_some())
        })?;
        if video {
            assert!(
                d.state.frame != old_frame,
                "Le déplacement doit produire une nouvelle image"
            );
        }
        wait(&mut d, |s| !s.playing && s.ms >= 2900)?;
        d.load(None, 0, None);
    }
    Ok(())
}
