//! Explicit opt-in capture of the primary display only.
use super::{run, Control, RATE};
use anyhow::{bail, ensure, Context, Result};
use std::{
    fs::File,
    io::{BufWriter, Write},
    os::windows::process::CommandExt,
    path::Path,
    process::{Command, Stdio},
    ptr,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    thread,
    time::Duration,
};
use windows::Win32::{
    Graphics::Gdi::*,
    UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN},
};

const FPS: u64 = 12;
const HIDDEN: u32 = 0x08000000;

struct Screen {
    from: HDC,
    into: HDC,
    dib: HBITMAP,
    old: HGDIOBJ,
    pixels: *mut u8,
    w: i32,
    h: i32,
    sw: i32,
    sh: i32,
}
impl Screen {
    fn open(video: bool) -> Result<Self> {
        unsafe {
            let sw = GetSystemMetrics(SM_CXSCREEN);
            let sh = GetSystemMetrics(SM_CYSCREEN);
            ensure!(
                sw > 0 && sh > 0 && sw as i64 * sh as i64 <= 80_000_000,
                "Dimensions d’écran incompatibles."
            );
            let (w, h) = if video {
                let factor = (1920.0 / sw as f64).min(1080.0 / sh as f64).min(1.0);
                (
                    ((sw as f64 * factor) as i32 & !1).max(2),
                    ((sh as f64 * factor) as i32 & !1).max(2),
                )
            } else {
                (sw, sh)
            };
            let mut target = Self {
                from: GetDC(None),
                into: HDC::default(),
                dib: HBITMAP::default(),
                old: HGDIOBJ::default(),
                pixels: ptr::null_mut(),
                w,
                h,
                sw,
                sh,
            };
            ensure!(
                !target.from.is_invalid(),
                "Accès à l’écran principal indisponible."
            );
            target.into = CreateCompatibleDC(Some(target.from));
            ensure!(
                !target.into.is_invalid(),
                "Impossible de préparer la capture."
            );
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut pixels = ptr::null_mut();
            target.dib = CreateDIBSection(
                Some(target.from),
                &info,
                DIB_RGB_COLORS,
                &mut pixels,
                None,
                0,
            )?;
            target.pixels = pixels.cast();
            target.old = SelectObject(target.into, target.dib.into());
            ensure!(
                !target.pixels.is_null() && !target.old.is_invalid(),
                "Mémoire vidéo indisponible."
            );
            let _ = SetStretchBltMode(target.into, HALFTONE);
            Ok(target)
        }
    }
    fn frame(&mut self) -> Result<&[u8]> {
        unsafe {
            let rop = SRCCOPY | CAPTUREBLT;
            if self.w == self.sw && self.h == self.sh {
                BitBlt(self.into, 0, 0, self.w, self.h, Some(self.from), 0, 0, rop)?;
            } else {
                ensure!(
                    StretchBlt(
                        self.into,
                        0,
                        0,
                        self.w,
                        self.h,
                        Some(self.from),
                        0,
                        0,
                        self.sw,
                        self.sh,
                        rop
                    )
                    .as_bool(),
                    "Copie de l’écran impossible."
                );
            }
            ensure!(GdiFlush().as_bool(), "Lecture des pixels impossible.");
            // The DIB is a top-down, 32-bit BGRA buffer with no row padding.
            Ok(std::slice::from_raw_parts(
                self.pixels,
                (self.w * self.h * 4) as usize,
            ))
        }
    }
}
impl Drop for Screen {
    fn drop(&mut self) {
        unsafe {
            if !self.old.is_invalid() {
                let _ = SelectObject(self.into, self.old);
            }
            if !self.dib.is_invalid() {
                let _ = DeleteObject(self.dib.into());
            }
            if !self.into.is_invalid() {
                let _ = DeleteDC(self.into);
            }
            if !self.from.is_invalid() {
                let _ = ReleaseDC(None, self.from);
            }
        }
    }
}

fn write_png(path: &Path, w: u32, h: u32, bgra: &[u8]) -> Result<()> {
    ensure!(
        w as usize * h as usize * 4 == bgra.len(),
        "Dimensions de l’image incorrectes."
    );
    let mut pixels = Vec::with_capacity(w as usize * h as usize * 3);
    for p in bgra.as_chunks::<4>().0 {
        pixels.extend_from_slice(&[p[2], p[1], p[0]]);
    }
    let output = BufWriter::new(File::create_new(path)?);
    let mut png = png::Encoder::new(output, w, h);
    png.set_color(png::ColorType::Rgb);
    png.set_depth(png::BitDepth::Eight);
    let mut writer = png.write_header()?;
    writer.write_image_data(&pixels)?;
    writer.finish()?;
    Ok(())
}

pub fn screenshot(path: &Path) -> Result<()> {
    let mut screen = Screen::open(false)?;
    write_png(path, screen.w as u32, screen.h as u32, screen.frame()?)
}

pub struct Snapshot {
    pub key: u64,
    pub text: String,
    pub pixels: Vec<u32>,
}
pub fn observe(
    path: &Path,
    previous: Option<u64>,
    threshold: u32,
    excluded: &str,
) -> Result<Option<Snapshot>> {
    if blocked(excluded) {
        return Ok(None);
    }
    let mut screen = Screen::open(false)?;
    let (w, h) = (screen.w as usize, screen.h as usize);
    let frame = screen.frame()?;
    if blocked(excluded) {
        return Ok(None);
    }
    let mut key = 0u64;
    for y in 0..8 {
        for x in 0..8 {
            let at = |i: usize| frame[4 * ((y * h / 8) * w + i * w / 9) + 1];
            key = (key << 1) | u64::from(at(x) > at(x + 1));
        }
    }
    if previous.is_some_and(|v| (v ^ key).count_ones() <= threshold) {
        return Ok(None);
    }
    write_png(path, w as u32, h as u32, frame)?;
    let text = ocr(frame, w as i32, h as i32).unwrap_or_default();
    let mut pixels = Vec::with_capacity(160 * 90);
    for y in 0..90 {
        for x in 0..160 {
            let i = 4 * ((y * h / 90) * w + x * w / 160);
            pixels.push(u32::from_le_bytes([
                frame[i],
                frame[i + 1],
                frame[i + 2],
                0,
            ]));
        }
    }
    Ok(Some(Snapshot { key, text, pixels }))
}
pub fn blocked(excluded: &str) -> bool {
    use windows_sys::Win32::{Foundation::*, UI::WindowsAndMessaging::*};
    unsafe extern "system" fn inspect(hwnd: HWND, data: LPARAM) -> i32 {
        if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
            return 1;
        }
        let mut buf = [0u16; 1024];
        let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), 1024);
        if n > 0 {
            let title = String::from_utf16_lossy(&buf[..n as usize]).to_lowercase();
            let filter = &*(data as *const String);
            if filter
                .split(',')
                .map(str::trim)
                .any(|word| !word.is_empty() && title.contains(word))
            {
                return 0;
            }
        }
        1
    }
    let list = excluded.to_lowercase();
    unsafe { EnumWindows(Some(inspect), &list as *const _ as isize) == 0 }
}
fn ocr(frame: &[u8], w: i32, h: i32) -> Result<String> {
    use windows::{
        Graphics::Imaging::*, Media::Ocr::OcrEngine, Storage::Streams::DataWriter,
        Win32::System::WinRT::*,
    };
    unsafe {
        RoInitialize(RO_INIT_MULTITHREADED)?;
    }
    struct Guard;
    impl Drop for Guard {
        fn drop(&mut self) {
            unsafe { RoUninitialize() }
        }
    }
    let _guard = Guard;
    let writer = DataWriter::new()?;
    writer.WriteBytes(frame)?;
    let bitmap = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(
        &writer.DetachBuffer()?,
        BitmapPixelFormat::Bgra8,
        w,
        h,
        BitmapAlphaMode::Ignore,
    )?;
    let engine = OcrEngine::TryCreateFromUserProfileLanguages()?;
    Ok(engine
        .RecognizeAsync(&bitmap)?
        .join()?
        .Text()?
        .to_string_lossy())
}
fn frames(current: u64) -> u64 {
    (current * FPS).div_ceil(RATE)
}

fn encode(
    ffmpeg: &Path,
    out: &Path,
    timeline: &AtomicU64,
    done: &AtomicBool,
    c: &Control,
) -> Result<()> {
    let mut screen = Screen::open(true)?;
    let mut child = Command::new(ffmpeg)
        .creation_flags(HIDDEN)
        .args([
            "-nostdin",
            "-hide_banner",
            "-loglevel",
            "error",
            "-n",
            "-f",
            "rawvideo",
            "-pixel_format",
            "bgra",
            "-video_size",
        ])
        .arg(format!("{}x{}", screen.w, screen.h))
        .arg("-framerate")
        .arg(FPS.to_string())
        .args([
            "-i", "pipe:0", "-an", "-c:v", "libx264", "-preset", "veryfast", "-crf", "21",
            "-pix_fmt", "yuv420p",
        ])
        .arg(out)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("FFmpeg ne démarre pas.")?;
    let written = (|| -> Result<u64> {
        let mut dest = child.stdin.take().context("Entrée vidéo FFmpeg absente.")?;
        let mut last = vec![0; (screen.w * screen.h * 4) as usize];
        let mut count = 0u64;
        loop {
            let finished = done.load(Ordering::Acquire);
            let due = frames(timeline.load(Ordering::Acquire));
            if count < due {
                // During pause or finalisation, duplicate the last permitted frame.
                // Never poll the desktop beyond the user's stop request.
                if !finished && !c.stop.load(Ordering::Acquire) && !c.paused.load(Ordering::Acquire)
                {
                    last.copy_from_slice(screen.frame()?);
                }
                ensure!(
                    due - count <= FPS * 10,
                    "Encodage vidéo trop lent. L’audio est conservé."
                );
                while count < due {
                    dest.write_all(&last)
                        .context("La piste vidéo a été interrompue.")?;
                    count += 1;
                }
            }
            if finished {
                break;
            }
            if child.try_wait()?.is_some() {
                bail!("FFmpeg a quitté l’enregistrement avant la fin.");
            }
            thread::sleep(Duration::from_millis(9));
        }
        Ok(count)
    })();
    if written.is_err() {
        let _ = child.kill();
    }
    let status = child.wait()?;
    ensure!(
        written? > 0 && status.success(),
        "La vidéo n’a pas été encodée. Le son est disponible en WAV."
    );
    Ok(())
}

pub(super) fn video(path: &Path, mic: bool, pc: bool, c: &Control, ffmpeg: &Path) -> Result<()> {
    ensure!(mic || pc, "Active le micro ou le son du PC pour la vidéo.");
    let output = path.with_extension("mp4");
    ensure!(
        !output.exists() && !path.exists(),
        "Choisis un nouveau nom de capture."
    );
    let scratch = tempfile::Builder::new()
        .prefix("studio-video-")
        .tempdir_in(
            path.parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new(".")),
        )?;
    let temp = scratch.path().join("video.mp4");
    let timeline = AtomicU64::new(0);
    let done = AtomicBool::new(false);
    thread::scope(|scope| -> Result<()> {
        let worker = scope.spawn(|| {
            let result = encode(ffmpeg, &temp, &timeline, &done, c);
            if result.is_err() && !done.load(Ordering::Acquire) {
                c.stop.store(true, Ordering::Release);
            }
            result
        });
        // A panic on the audio thread must also release the encoder.
        struct Finish<'a>(&'a AtomicBool);
        impl Drop for Finish<'_> {
            fn drop(&mut self) {
                self.0.store(true, Ordering::Release);
            }
        }
        let finish = Finish(&done);
        let audio = run(path, mic, pc, c, &timeline);
        drop(finish);
        let video = worker
            .join()
            .map_err(|_| anyhow::anyhow!("Échec du processus vidéo."))?;
        if timeline.load(Ordering::Acquire) == 0 && c.stop.load(Ordering::Acquire) {
            video?;
            audio?;
        } else {
            audio?;
            video?;
        }
        Ok(())
    })?;
    let final_copy = scratch.path().join("final.mp4");
    let status = Command::new(ffmpeg)
        .creation_flags(HIDDEN)
        .args(["-nostdin", "-hide_banner", "-loglevel", "error", "-n", "-i"])
        .arg(&temp)
        .arg("-i")
        .arg(path)
        .args([
            "-map",
            "0:v:0",
            "-map",
            "1:a:0",
            "-c:v",
            "copy",
            "-c:a",
            "aac",
            "-b:a",
            "96k",
            "-ar",
            "48000",
            "-shortest",
            "-movflags",
            "+faststart",
        ])
        .arg(&final_copy)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    ensure!(
        status.success(),
        "Assemblage vidéo indisponible. Le son est conservé en WAV."
    );
    tempfile::TempPath::try_from_path(final_copy)?.persist_noclobber(output)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn png_channel_order_no_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("fixture.png");
        write_png(&file, 1, 1, &[3, 2, 1, 0]).unwrap();
        assert!(write_png(&file, 1, 1, &[6, 7, 8, 9]).is_err());
        let mut decoder = png::Decoder::new(std::io::BufReader::new(File::open(file).unwrap()))
            .read_info()
            .unwrap();
        let mut out = vec![0; decoder.output_buffer_size().unwrap()];
        decoder.next_frame(&mut out).unwrap();
        assert_eq!(out, [1, 2, 3]);
    }
    #[test]
    fn video_follows_audio_not_wall_time() {
        assert_eq!(frames(0), 0);
        assert_eq!(frames(1), 1);
        assert_eq!(frames(RATE), 12);
        assert_eq!(frames(RATE * 60 * 60), 43200);
    }
}
#[test]
#[ignore = "Nécessite une langue OCR installée dans Windows"]
fn local_slide() -> Result<()> {
    let mut c = crate::Canvas::new(900, 220, 1.);
    c.round(0, 0, 900, 220, 0, crate::WHITE);
    c.txt(
        30,
        55,
        840,
        "Studio Atlas   Budget 48200 EUR",
        36,
        true,
        crate::INK,
    );
    let frame: Vec<_> = c
        .pixels()
        .as_chunks::<3>()
        .0
        .iter()
        .flat_map(|v| [v[2], v[1], v[0], 255])
        .collect();
    let text = ocr(&frame, 900, 220)?;
    assert!(
        text.replace(' ', "").contains("48200"),
        "Lecture de la diapositive fictive incorrecte"
    );
    Ok(())
}
