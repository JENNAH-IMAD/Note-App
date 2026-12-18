//! Windows audio capture. Both endpoints are aligned on the same performance
//! counter timeline before a single mono, 16 kHz PCM file is committed.
use anyhow::{bail, ensure, Context, Result};
use std::{
    collections::VecDeque,
    fs::File,
    io::{Seek, SeekFrom, Write},
    path::Path,
    ptr,
    sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
    thread,
    time::Duration,
};
use windows::Win32::{
    Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
    Media::Audio::*,
    System::{
        Com::*,
        Performance::{QueryPerformanceCounter, QueryPerformanceFrequency},
    },
};

mod screen;
pub use screen::{blocked, observe, screenshot};

const RATE: u64 = 16_000;
const HNS: i64 = 10_000_000;
const HOLD_BACK: u64 = RATE / 10;
const LIMIT: u64 = (u32::MAX as u64 - 36) / 2;

#[derive(Default)]
pub struct Control {
    pub photo: AtomicBool,
    pub position: AtomicU64,
    pub started: AtomicBool,
    pub stop: AtomicBool,
    pub paused: AtomicBool,
    pub muted: AtomicBool,
    /// Level of the recorded mix on a 0..100 dB-based scale.
    pub level: AtomicU32,
}

struct Com;
impl Com {
    fn init() -> Result<Self> {
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok()? };
        Ok(Self)
    }
}
impl Drop for Com {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}

struct Clock(i64);
impl Clock {
    fn new() -> Result<Self> {
        let mut hz = 0;
        unsafe { QueryPerformanceFrequency(&mut hz)? };
        ensure!(hz > 0, "Horloge de capture indisponible.");
        Ok(Self(hz))
    }
    /// In 100 ns units, as returned by IAudioCaptureClient::GetBuffer.
    fn now(&self) -> Result<i64> {
        let mut now = 0;
        unsafe { QueryPerformanceCounter(&mut now)? };
        Ok((now as i128 * HNS as i128 / self.0 as i128) as i64)
    }
}

struct MixFormat(*mut WAVEFORMATEX);
impl Drop for MixFormat {
    fn drop(&mut self) {
        unsafe { CoTaskMemFree(Some(self.0.cast())) }
    }
}

#[derive(Clone, Copy)]
struct Format {
    rate: u32,
    channels: usize,
    bytes: usize,
    float: bool,
}
impl Format {
    fn from_mix(m: &MixFormat) -> Result<Self> {
        ensure!(!m.0.is_null(), "Format de piste absent.");
        // The COM-allocated structure is packed. Copy fields instead of
        // forming Rust references to possibly unaligned members.
        let f = unsafe { m.0.read_unaligned() };
        let kind = match f.wFormatTag {
            0xfffe if f.cbSize >= 22 => {
                let id = unsafe {
                    m.0.cast::<WAVEFORMATEXTENSIBLE>()
                        .read_unaligned()
                        .SubFormat
                };
                if id == windows::core::GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71) {
                    3
                } else if id
                    == windows::core::GUID::from_u128(0x00000001_0000_0010_8000_00aa00389b71)
                {
                    1
                } else {
                    bail!("Sous-format audio incompatible. Choisis PCM dans Windows.")
                }
            }
            tag => tag,
        };
        let bits = f.wBitsPerSample;
        let rate = f.nSamplesPerSec;
        let channels = f.nChannels as usize;
        let bytes = bits as usize / 8;
        ensure!(
            (1..=32).contains(&channels)
                && (8000..=384000).contains(&rate)
                && matches!((kind, bits), (1, 8 | 16 | 24 | 32) | (3, 32 | 64))
                && f.nBlockAlign as usize == bytes * channels,
            "Format audio non pris en charge ({channels} canaux, {rate} Hz, {bits} bits)."
        );
        Ok(Self {
            rate,
            channels,
            bytes,
            float: kind == 3,
        })
    }
    fn mono(self, frame: &[u8]) -> f32 {
        let mut sum = 0.;
        for s in frame.chunks_exact(self.bytes) {
            let v = match (self.float, self.bytes) {
                (true, 4) => f32::from_le_bytes(s.try_into().unwrap()),
                (true, 8) => f64::from_le_bytes(s.try_into().unwrap()) as f32,
                (false, 1) => (s[0] as f32 - 128.) / 128.,
                (false, 2) => i16::from_le_bytes(s.try_into().unwrap()) as f32 / 32768.,
                (false, 3) => i32::from_le_bytes([0, s[0], s[1], s[2]]) as f32 / 2147483648.,
                (false, 4) => i32::from_le_bytes(s.try_into().unwrap()) as f32 / 2147483648.,
                _ => 0.,
            };
            if v.is_finite() {
                sum += v.clamp(-1., 1.)
            }
        }
        sum / self.channels as f32
    }
}

/// Fourth order low-pass before decimation. The two stages retain their
/// state across packet boundaries, including fractional 44.1 kHz frames.
struct LowPass {
    b: f32,
    a1: f32,
    a2: f32,
    s1: f32,
    s2: f32,
}
impl LowPass {
    fn new(rate: u32, q: f32) -> Self {
        let w = std::f32::consts::TAU * 6600. / rate.max(16_000) as f32;
        let alpha = w.sin() / (2. * q);
        let k = 1. / (1. + alpha);
        Self {
            b: (1. - w.cos()) * 0.5 * k,
            a1: -2. * w.cos() * k,
            a2: (1. - alpha) * k,
            s1: 0.,
            s2: 0.,
        }
    }
    fn next(&mut self, x: f32) -> f32 {
        let y = self.b * x + self.s1;
        self.s1 = 2. * self.b * x - self.a1 * y + self.s2;
        self.s2 = self.b * x - self.a2 * y;
        y
    }
}
struct Resampler {
    rate: u32,
    phase: u32,
    last: f32,
    filters: [LowPass; 2],
}
impl Resampler {
    fn new(rate: u32) -> Self {
        Self {
            rate,
            phase: 0,
            last: 0.,
            filters: [LowPass::new(rate, 0.5411961), LowPass::new(rate, 1.306563)],
        }
    }
    fn push(&mut self, mut x: f32, out: &mut Vec<f32>) {
        if self.rate > RATE as u32 {
            for f in &mut self.filters {
                x = f.next(x);
            }
        }
        self.phase += RATE as u32;
        while self.phase >= self.rate {
            self.phase -= self.rate;
            let back = self.phase as f32 / RATE as f32;
            out.push(x * (1. - back) + self.last * back);
        }
        self.last = x;
    }
}

struct Tap {
    capture: IAudioCaptureClient,
    client: IAudioClient,
    format: Format,
    convert: Resampler,
    samples: Vec<f32>,
    tail: Option<i64>,
    is_mic: bool,
}
/// Smoke-test the production WAV writer with silence only, outside the meeting library.
pub fn check_storage(folder: &Path) -> Result<()> {
    std::fs::create_dir_all(folder).context("Dossier des médias inaccessible")?;
    let scratch =
        tempfile::tempdir_in(folder).context("Impossible d’écrire dans le dossier médias")?;
    let path = scratch.path().join("essai.wav");
    {
        let mut out = Wav::create(&path)?;
        let mut mix = Mixer::default();
        mix.commit(2 * RATE, &mut out, &Control::default())?;
        out.checkpoint()?;
        out.file.sync_all()?;
    }
    let data = std::fs::read(path)?;
    ensure!(
        data.len() == 44 + 4 * RATE as usize && data[..44] == header(2 * RATE),
        "Vérification du fichier WAV impossible"
    );
    Ok(())
}
/// Endpoint id of the microphone to record; empty follows the Windows default.
static MICROPHONE: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
/// Chooses the microphone used by the next diagnosis and capture.
pub fn use_microphone(id: &str) {
    if let Ok(mut current) = MICROPHONE.lock() {
        id.clone_into(&mut current);
    }
}
/// Active microphones as (endpoint id, friendly name), in Windows order.
pub fn microphones() -> Result<Vec<(String, String)>> {
    thread::spawn(|| {
        let _com = Com::init()?;
        unsafe {
            let devices: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let list = devices.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
            let mut found = vec![];
            for i in 0..list.GetCount()? {
                let device = list.Item(i)?;
                let raw = device.GetId()?;
                let id = raw.to_string();
                CoTaskMemFree(Some(raw.0 as _));
                let name = device
                    .OpenPropertyStore(STGM_READ)
                    .and_then(|p| p.GetValue(&PKEY_Device_FriendlyName))
                    .map(|v| v.to_string())
                    .unwrap_or_default();
                if let Ok(id) = id {
                    let name = if name.trim().is_empty() {
                        format!("Microphone {}", i + 1)
                    } else {
                        name
                    };
                    found.push((id, name));
                }
            }
            Ok(found)
        }
    })
    .join()
    .map_err(|_| anyhow::anyhow!("Liste des micros interrompue"))?
}
/// Validate both endpoints independently without starting a stream or reading samples.
pub fn diagnose(mic: bool, pc: bool) -> Result<[Option<String>; 2]> {
    thread::spawn(move || {
        let _com = Com::init()?;
        let devices: IMMDeviceEnumerator =
            unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)? };
        let check = |enabled: bool, input: bool| {
            if enabled {
                Tap::open(&devices, input).err().map(|e| format!("{e:#}"))
            } else {
                None
            }
        };
        Ok([check(mic, true), check(pc, false)])
    })
    .join()
    .map_err(|_| anyhow::anyhow!("Diagnostic audio interrompu"))?
}
impl Tap {
    fn open(devices: &IMMDeviceEnumerator, is_mic: bool) -> Result<Self> {
        unsafe {
            // A chosen microphone that was unplugged falls back to the default one.
            let chosen = MICROPHONE.lock().map(|v| v.clone()).unwrap_or_default();
            let picked = if is_mic && !chosen.is_empty() {
                devices
                    .GetDevice(&windows_core::HSTRING::from(chosen.as_str()))
                    .ok()
                    .filter(|d| d.GetState().is_ok_and(|s| s == DEVICE_STATE_ACTIVE))
            } else {
                None
            };
            let device = match picked {
                Some(d) => d,
                None => devices
                    .GetDefaultAudioEndpoint(if is_mic { eCapture } else { eRender }, eConsole)?,
            };
            let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
            let m = MixFormat(client.GetMixFormat()?);
            let format = Format::from_mix(&m)?;
            client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                if is_mic {
                    0
                } else {
                    AUDCLNT_STREAMFLAGS_LOOPBACK
                },
                2_000_000,
                0,
                m.0,
                None,
            )?;
            let capture: IAudioCaptureClient = client.GetService()?;
            Ok(Self {
                capture,
                client,
                format,
                convert: Resampler::new(format.rate),
                samples: Vec::new(),
                tail: None,
                is_mic,
            })
        }
    }
    fn reset(&mut self) {
        self.tail = None;
        self.convert = Resampler::new(self.format.rate);
    }
    fn poll(
        &mut self,
        mix: &mut Mixer,
        track: Option<&mut Mixer>,
        origin: i64,
        now: i64,
        skip: bool,
    ) -> Result<()> {
        let mut track = track;
        // Do not let a stalled driver starve the other endpoint.
        for _ in 0..128 {
            if unsafe { self.capture.GetNextPacketSize()? } == 0 {
                break;
            }
            let (mut data, mut n, mut flags, mut position) = (ptr::null_mut(), 0, 0, 0);
            unsafe {
                self.capture
                    .GetBuffer(&mut data, &mut n, &mut flags, None, Some(&mut position))?;
            }
            let silent = flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || data.is_null();
            let stamp_ok = flags & AUDCLNT_BUFFERFLAGS_TIMESTAMP_ERROR.0 as u32 == 0
                && position.abs_diff(now.max(0) as u64) < HNS as u64;
            let raw = if stamp_ok {
                position as i64
            } else {
                now - n as i64 * HNS / self.format.rate as i64
            };
            if flags & AUDCLNT_BUFFERFLAGS_DATA_DISCONTINUITY.0 as u32 != 0 {
                self.reset();
            }
            if !skip {
                let stride = self.format.bytes * self.format.channels;
                self.samples.clear();
                if silent {
                    for _ in 0..n {
                        self.convert.push(0., &mut self.samples);
                    }
                } else {
                    // WASAPI owns exactly n frames until ReleaseBuffer.
                    let pcm = unsafe { std::slice::from_raw_parts(data, n as usize * stride) };
                    for p in pcm.chunks_exact(stride) {
                        self.convert.push(self.format.mono(p), &mut self.samples);
                    }
                }
            }
            unsafe {
                self.capture.ReleaseBuffer(n)?;
            }
            if skip {
                self.reset();
                continue;
            }
            let begin = (raw - origin) * RATE as i64 / HNS;
            let start = self
                .tail
                .filter(|t| t.abs_diff(begin) < 64)
                .unwrap_or(begin);
            self.tail = Some(start + self.samples.len() as i64);
            mix.append(start, &self.samples);
            if let Some(one) = track.as_deref_mut() {
                one.append(start, &self.samples);
            }
        }
        Ok(())
    }
}
impl Drop for Tap {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
        }
    }
}

#[derive(Default)]
struct Mixer {
    written: u64,
    pending: VecDeque<f32>,
}
impl Mixer {
    fn append(&mut self, at: i64, pcm: &[f32]) {
        let offset = at - self.written as i64;
        let skip = (-offset).max(0) as usize;
        let pos = offset.max(0) as usize;
        if skip >= pcm.len() || pos > RATE as usize * 2 {
            return;
        }
        let len = pos + pcm.len() - skip;
        if self.pending.len() < len {
            self.pending.resize(len, 0.)
        }
        for (i, s) in pcm[skip..].iter().enumerate() {
            self.pending[pos + i] += s;
        }
    }
    fn commit(&mut self, to: u64, wav: &mut Wav, c: &Control) -> Result<()> {
        if to <= self.written {
            return Ok(());
        }
        ensure!(
            to - self.written < RATE * 15,
            "Le PC a été suspendu. La partie enregistrée reste disponible."
        );
        let count = (to - self.written) as usize;
        let mut bytes = Vec::with_capacity(count * 2);
        let mut energy = 0.;
        for _ in 0..count {
            let x = self.pending.pop_front().unwrap_or(0.);
            // Preserve quiet speech and gently limit simultaneous peaks.
            let y = if x.abs() < 0.78 {
                x
            } else {
                x.signum() * (0.78 + 0.22 * ((x.abs() - 0.78) / 0.22).tanh())
            };
            energy += y * y;
            bytes.extend_from_slice(&((y * 32767.).round() as i16).to_le_bytes());
        }
        let level = (100. + (energy / count as f32).max(1e-9).log10() * 18.).clamp(0., 100.) as u32;
        c.level.store(level, Ordering::Relaxed);
        wav.write(&bytes)?;
        self.written = to;
        Ok(())
    }
}

fn header(samples: u64) -> [u8; 44] {
    let mut h = *b"RIFF....WAVEfmt ....................data....";
    let bytes = (samples * 2) as u32;
    h[4..8].copy_from_slice(&(36 + bytes).to_le_bytes());
    h[16..20].copy_from_slice(&16_u32.to_le_bytes());
    h[20..24].copy_from_slice(&[1, 0, 1, 0]);
    h[24..28].copy_from_slice(&(RATE as u32).to_le_bytes());
    h[28..32].copy_from_slice(&(RATE as u32 * 2).to_le_bytes());
    h[32..36].copy_from_slice(&[2, 0, 16, 0]);
    h[40..].copy_from_slice(&bytes.to_le_bytes());
    h
}
struct Wav {
    file: File,
    samples: u64,
    previous: u64,
}
impl Wav {
    fn create(path: &Path) -> Result<Self> {
        let mut file =
            File::create_new(path).context("Impossible de créer un nouvel enregistrement WAV.")?;
        file.write_all(&header(0))?;
        Ok(Self {
            file,
            samples: 0,
            previous: 0,
        })
    }
    fn write(&mut self, pcm: &[u8]) -> Result<()> {
        let count = (pcm.len() / 2) as u64;
        ensure!(
            self.samples + count <= LIMIT,
            "Taille limite WAV atteinte. La partie enregistrée est conservée."
        );
        self.file.write_all(pcm)?;
        self.samples += count;
        if self.samples - self.previous >= RATE / 2 {
            self.checkpoint()?;
        }
        Ok(())
    }
    fn checkpoint(&mut self) -> Result<()> {
        self.file.rewind()?;
        self.file.write_all(&header(self.samples))?;
        self.file.seek(SeekFrom::Start(44 + self.samples * 2))?;
        self.file.flush()?;
        self.previous = self.samples;
        Ok(())
    }
}
impl Drop for Wav {
    fn drop(&mut self) {
        let _ = self.checkpoint();
    }
}

struct Timeline {
    origin: i64,
    pause: Option<i64>,
}

impl Timeline {
    fn position(&mut self, now: i64, paused: bool) -> u64 {
        if paused {
            self.pause.get_or_insert(now);
        } else if let Some(start) = self.pause.take() {
            self.origin += now - start;
        }
        (self.pause.unwrap_or(now) - self.origin).max(0) as u64 * RATE / HNS as u64
    }
}

fn run(path: &Path, mic: bool, pc: bool, control: &Control, video: &AtomicU64) -> Result<()> {
    ensure!(mic || pc, "Choisis le micro ou le son du PC.");
    let _com = Com::init()?;
    let clock = Clock::new()?;
    let devices: IMMDeviceEnumerator =
        unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)? };
    let mut taps = Vec::new();
    if mic {
        taps.push(Tap::open(&devices, true).context(
            "Microphone indisponible. Vérifie les autorisations Windows ou désactive le micro.",
        )?);
    }
    if pc {
        taps.push(
            Tap::open(&devices, false)
                .context("Son du PC indisponible. Vérifie le périphérique de sortie par défaut.")?,
        );
    }

    let mut mix = Mixer::default();
    let mut timeline = Timeline {
        origin: clock.now()?,
        pause: None,
    };
    for t in &taps {
        unsafe {
            t.client.Start().context(if t.is_mic {
                "Impossible de démarrer le microphone. Essaie avec le son du PC seul."
            } else {
                "Impossible de démarrer le son du PC. Essaie avec le micro seul."
            })?;
        }
    }
    let mut wav = Wav::create(path)?;
    let mut tracks = Vec::new();
    if mic && pc {
        for ext in ["micro.wav", "pc.wav"] {
            tracks.push((Mixer::default(), Wav::create(&path.with_extension(ext))?));
        }
    }
    control.started.store(true, Ordering::Release);
    let mut last_space = 0;
    let mut was_muted = false;
    loop {
        let stop = control.stop.load(Ordering::Acquire);
        let paused = control.paused.load(Ordering::Acquire);
        let muted = control.muted.load(Ordering::Acquire);
        let now = clock.now()?;
        let was_paused = timeline.pause.is_some();
        let current = timeline.position(now, paused);
        if current > last_space + RATE * 15 {
            last_space = current;
            if path.parent().and_then(crate::host::free_space) == Some(0) {
                control.stop.store(true, Ordering::Release);
            }
        }
        for (k, t) in taps.iter_mut().enumerate() {
            // Drain the driver on resume so the tail of a muted packet
            // cannot leak into the first packet heard after unmuting.
            t.poll(
                &mut mix,
                tracks.get_mut(k).map(|v| &mut v.0),
                timeline.origin,
                now,
                was_paused || (t.is_mic && (muted || was_muted)),
            )
            .with_context(|| {
                if t.is_mic {
                    "Le microphone a été interrompu."
                } else {
                    "La sortie audio a été interrompue."
                }
            })?;
        }
        was_muted = muted;
        for (channel, out) in &mut tracks {
            channel.commit(
                if paused || stop {
                    current
                } else {
                    current.saturating_sub(HOLD_BACK)
                },
                out,
                control,
            )?;
            if paused || stop {
                channel.pending.clear();
            }
        }
        if paused || stop {
            mix.commit(current, &mut wav, control)?;
            mix.pending.clear();
            for t in &mut taps {
                t.reset();
            }
            control.level.store(0, Ordering::Relaxed);
        } else {
            mix.commit(current.saturating_sub(HOLD_BACK), &mut wav, control)?;
        }
        control
            .position
            .store(current * 1000 / RATE, Ordering::Release);
        video.store(current, Ordering::Release);
        if stop {
            break;
        }
        thread::sleep(Duration::from_millis(7));
    }
    for (_, out) in &mut tracks {
        out.checkpoint()?;
        out.file.sync_data()?;
    }
    wav.checkpoint()?;
    wav.file.sync_data()?;
    ensure!(wav.samples > 0, "L’enregistrement n’a pas démarré.");
    Ok(())
}

pub fn record(path: &Path, mic: bool, pc: bool, control: &Control) -> Result<()> {
    let r = run(path, mic, pc, control, &AtomicU64::default());
    control.level.store(0, Ordering::Relaxed);
    r
}

pub fn record_video(
    path: &Path,
    mic: bool,
    pc: bool,
    control: &Control,
    ffmpeg: &Path,
) -> Result<()> {
    let result = screen::video(path, mic, pc, control, ffmpeg);
    control.level.store(0, Ordering::Relaxed);
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn silent_capture_storage_is_clean() -> Result<()> {
        let folder = tempfile::tempdir()?;
        check_storage(folder.path())?;
        assert_eq!(std::fs::read_dir(folder.path())?.count(), 0);
        Ok(())
    }
    #[test]
    fn downmix_supports_integer_and_float() {
        let mono = Format {
            rate: 48_000,
            channels: 1,
            bytes: 3,
            float: false,
        };
        assert_eq!(mono.mono(&[0, 0, 128]), -1.);
        assert_eq!(mono.mono(&[0, 0, 64]), 0.5);
        let stereo = Format {
            channels: 2,
            bytes: 2,
            ..mono
        };
        assert_eq!(stereo.mono(&[0, 128, 0, 64]), -0.25);
        let float = Format {
            bytes: 4,
            float: true,
            ..mono
        };
        assert_eq!(float.mono(&f32::NAN.to_le_bytes()), 0.);
        assert_eq!(float.mono(&0.625_f32.to_le_bytes()), 0.625);
    }

    #[test]
    fn capture_stays_in_sync_with_44k_and_48k() {
        for frequency in [8_000, 16_000, 44_100, 48_000, 96_000] {
            let mut resampler = Resampler::new(frequency);
            let mut samples = Vec::new();
            for _ in 0..frequency * 2 {
                resampler.push(0.5, &mut samples);
            }
            assert_eq!(samples.len(), 32_000);
            assert!((samples[31_999] - 0.5).abs() < 1e-4);
        }
    }

    #[test]
    fn rejects_aliasing_above_speech_band() {
        fn rms(hz: f32) -> f32 {
            let mut filter = Resampler::new(48000);
            let mut out = Vec::new();
            for i in 0..48000 {
                filter.push(
                    (std::f32::consts::TAU * i as f32 * hz / 48000.).sin(),
                    &mut out,
                );
            }
            (out[100..].iter().map(|y| y * y).sum::<f32>() / 15900.).sqrt()
        }
        assert!(rms(440.) > 0.65);
        assert!(rms(15_000.) < 0.02);
    }

    #[test]
    fn stereo_sources_add_synchronously_without_extending_time() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("solo.wav");
        let mut out = Wav::create(&file).unwrap();
        let mut mix = Mixer::default();
        let c = Control::default();
        mix.append(1, &[0.25, 0.5, 0.0]);
        mix.append(2, &[-0.5, -0.25]);
        mix.commit(4, &mut out, &c).unwrap();
        assert!(c.level.load(Ordering::Relaxed) > 0);
        mix.append(0, &[1., 1., 1.]); // late packet, cannot alter committed data
        mix.commit(8_000, &mut out, &c).unwrap();
        assert_eq!(c.level.load(Ordering::Relaxed), 0);
        let live = std::fs::read(&file).unwrap();
        assert_eq!(&live[..44], &header(8000));
        assert_eq!(live.len(), 16044);
        assert_eq!(&live[44..52], &[0, 0, 0, 32, 0, 0, 0, 224]);
        assert!(live[52..].iter().all(|&b| b == 0));
        mix.commit(8_003, &mut out, &c).unwrap();
        drop(out);
        let fixed = std::fs::read(&file).unwrap();
        assert_eq!(u32::from_le_bytes(fixed[40..44].try_into().unwrap()), 16006);
        assert!(Wav::create(&file).is_err());
    }

    #[test]
    fn pause_excludes_inactive_wall_time() {
        let mut clock = Timeline {
            origin: HNS,
            pause: None,
        };
        assert_eq!(clock.position(2 * HNS, false), RATE);
        assert_eq!(clock.position(3 * HNS, true), 2 * RATE);
        assert_eq!(clock.position(15 * HNS, true), 2 * RATE);
        assert_eq!(clock.position(20 * HNS, false), 2 * RATE);
        assert_eq!(clock.position(21 * HNS, false), 3 * RATE);
    }

    #[test]
    fn no_accidental_audio_or_screen_capture() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("no-source.wav");
        assert!(record(&path, false, false, &Control::default()).is_err());
        assert!(!path.exists());
    }
}
