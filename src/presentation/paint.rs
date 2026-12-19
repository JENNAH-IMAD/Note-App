use std::{collections::HashMap, mem::zeroed, path::Path, ptr::null_mut};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*};

// The identity shared with the site and the phone app: a deep ink, cool
// greys and an iris accent that keeps 4.5:1 with white text and on SOFT.
pub const INK: u32 = 0x0f1015;
pub const PINE: u32 = 0x5b4df5;
pub const MINT: u32 = 0xeeedff;
pub const SOFT: u32 = 0xeceef3;
pub const DIM: u32 = 0x62646f;
pub const FAINT: u32 = 0xe4e6ee;
pub const PAPER: u32 = 0xf4f5f8;
/// The sidebar and the title bar, a shade lighter than the page.
pub const SIDE: u32 = 0xf9f9fb;
/// Height of the title bar: brand, centred search, window controls.
pub const BAR: i32 = 46;
/// Hover shade of the accent.
pub const PINE_HOT: u32 = 0x4a3ce0;
pub const ON_ACCENT: u32 = 0xfefeff;
pub const WHITE: u32 = 0xffffff;
pub const RED: u32 = 0xb33a32;
pub const DARK: u32 = 0x1a1a22;
pub const TILE: u32 = 0x2a2a35;
/// The aurora of the identity, from blue to orange: `t` from 0 to 1. The same
/// in both themes, like the island.
/// Segoe UI Variable, as on the site and in Windows 11: Display for titles, Text for
/// reading sizes. GDI names each weight as its own family. Windows 10 keeps Segoe UI.
fn face(weight: i32, title: bool) -> &'static str {
    static VARIABLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let variable = *VARIABLE.get_or_init(|| {
        std::env::var_os("SystemRoot").is_some_and(|root| {
            std::path::Path::new(&root)
                .join("Fonts/SegUIVar.ttf")
                .is_file()
        })
    });
    match (variable, weight, title) {
        (false, 600, _) => "Segoe UI Semibold",
        (false, ..) => "Segoe UI",
        (true, 600, true) => "Segoe UI Variable Display Semib",
        (true, 600, false) => "Segoe UI Variable Text Semibold",
        (true, _, true) => "Segoe UI Variable Display",
        (true, _, false) => "Segoe UI Variable Text",
    }
}

pub fn aurora(t: f32) -> u32 {
    const STOPS: [u32; 4] = [0x3e7bfa, 0x7a5cfa, 0xd95bd0, 0xff8a4c];
    let t = t.clamp(0., 1.) * 3.;
    let i = (t as usize).min(2);
    mix(STOPS[i], STOPS[i + 1], t - i as f32)
}
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub fn arabic(s: &str) -> bool {
    s.chars()
        .find(|c| c.is_alphabetic())
        .is_some_and(|c| ('\u{0600}'..='\u{06ff}').contains(&c))
}
pub(crate) fn rgb(v: u32) -> u32 {
    (v & 255) << 16 | (v & 0xff00) | ((v >> 16) & 255)
}
#[derive(Clone)]
pub struct Hit {
    pub id: String,
    pub r: [i32; 4],
}
impl Hit {
    pub fn has(&self, x: i32, y: i32) -> bool {
        let [a, b, w, h] = self.r;
        x >= a && x < a + w && y >= b && y < b + h
    }
}
pub struct Canvas {
    pub dark: bool,
    pub dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    ptr: *mut u32,
    sw: i32,
    sh: i32,
    pub k: f32,
    pub w: i32,
    pub h: i32,
    fonts: HashMap<(i32, i32, bool), HFONT>,
    pub hits: Vec<Hit>,
    pub hover: String,
    pub focus: String,
    /// Progress of the hover fade on the hovered control, from 0 to 1.
    pub hover_mix: f32,
    /// Live window: selections glide (false in renders and tests, which stay still).
    pub motion: bool,
    /// Set while a glide runs: the window asks for another frame.
    pub moving: bool,
    /// Control held down by the mouse: it sinks slightly until released.
    pub pressed: String,
    clip: (i32, i32),
    dirty: bool,
}
/// A selection moving to its new place (menu row, tab underline, segment, switch knob).
struct Glide {
    from: [f32; 4],
    to: [i32; 4],
    since: std::time::Instant,
    /// Spring with overshoot; false: plain ease out (numbers).
    spring: bool,
}
thread_local! {
    static GLIDES: std::cell::RefCell<HashMap<String, Glide>> = std::cell::RefCell::new(HashMap::new());
}
/// Length of a glide, in seconds.
const GLIDE: f32 = 0.34;
/// Spring: fast start, a slight overshoot, then rest (ease-out back).
pub fn spring(t: f32) -> f32 {
    let t = t.clamp(0., 1.) - 1.;
    let c1 = 1.1;
    1. + (c1 + 1.) * t * t * t + c1 * t * t
}
impl Glide {
    fn at(&self, now: std::time::Instant) -> ([i32; 4], bool) {
        let t = now.duration_since(self.since).as_secs_f32() / GLIDE;
        if t >= 1. {
            return (self.to, false);
        }
        let e = if self.spring {
            spring(t)
        } else {
            1. - (1. - t).powi(3)
        };
        let r = std::array::from_fn(|i| {
            (self.from[i] + (self.to[i] as f32 - self.from[i]) * e).round() as i32
        });
        (r, true)
    }
}
impl Canvas {
    /// Where the selection `key` is drawn this frame: it glides to `to` when
    /// that changes. Renders and tests get `to` at once.
    pub fn glide(&mut self, key: &str, to: [i32; 4]) -> [i32; 4] {
        self.glide_on(key, to, false)
    }
    /// Same, sideways only: on a page that scrolls, the selection follows the
    /// scroll at once and only its moves from left to right are animated.
    pub fn glide_x(&mut self, key: &str, to: [i32; 4]) -> [i32; 4] {
        self.glide_on(key, to, true)
    }
    fn glide_on(&mut self, key: &str, to: [i32; 4], sideways: bool) -> [i32; 4] {
        if !self.motion {
            return to;
        }
        let now = std::time::Instant::now();
        let (r, moving) = GLIDES.with_borrow_mut(|g| {
            let e = g.entry(key.to_owned()).or_insert(Glide {
                from: to.map(|v| v as f32),
                to,
                since: now - std::time::Duration::from_secs(1),
                spring: true,
            });
            if sideways && (e.to[0], e.to[2]) == (to[0], to[2]) {
                // Scrolled, not moved: follow at once.
                e.from[1] = to[1] as f32;
                e.from[3] = to[3] as f32;
                e.to = to;
            } else if e.to != to {
                // From where it is now, so a new click mid-way stays smooth.
                e.from = e.at(now).0.map(|v| v as f32);
                if sideways {
                    e.from[1] = to[1] as f32;
                    e.from[3] = to[3] as f32;
                }
                e.to = to;
                e.since = now;
            }
            e.at(now)
        });
        self.moving |= moving;
        r
    }
    /// A number that counts up to `value` the first time it is shown, and
    /// rolls to its new value when it changes.
    pub fn count(&mut self, key: &str, value: i32) -> i32 {
        if !self.motion {
            return value;
        }
        let now = std::time::Instant::now();
        let to = [value, 0, 0, 0];
        let (r, moving) = GLIDES.with_borrow_mut(|g| {
            let e = g.entry(key.to_owned()).or_insert(Glide {
                from: [0.; 4],
                to,
                since: now,
                spring: false,
            });
            if e.to != to {
                e.from = e.at(now).0.map(|v| v as f32);
                e.to = to;
                e.since = now;
            }
            e.at(now)
        });
        self.moving |= moving;
        r[0]
    }
}
/// Mixes two colours; `t` 0 gives `a`, 1 gives `b`.
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let t = (t.clamp(0., 1.) * 256.) as u32;
    let mut out = 0;
    for shift in [0, 8, 16] {
        let (x, y) = ((a >> shift) & 255, (b >> shift) & 255);
        out |= ((x * (256 - t) + y * t) >> 8) << shift;
    }
    out
}
impl Canvas {
    pub fn new(sw: i32, sh: i32, k: f32) -> Self {
        unsafe {
            let mut bi: BITMAPINFO = zeroed();
            bi.bmiHeader.biWidth = sw;
            bi.bmiHeader.biHeight = -sh;
            bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            bi.bmiHeader.biPlanes = 1;
            bi.bmiHeader.biBitCount = 32;
            let mut raw = null_mut();
            let dc = CreateCompatibleDC(null_mut());
            let bitmap = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut raw, null_mut(), 0);
            assert!(!raw.is_null());
            let old = SelectObject(dc, bitmap);
            SetBkMode(dc, TRANSPARENT as i32);
            Self {
                dark: false,
                dc,
                bitmap,
                old,
                ptr: raw.cast(),
                sw,
                sh,
                k,
                w: (sw as f32 / k).round() as i32,
                h: (sh as f32 / k).round() as i32,
                fonts: HashMap::new(),
                hits: vec![],
                hover: String::new(),
                focus: String::new(),
                hover_mix: 1.,
                motion: false,
                moving: false,
                pressed: String::new(),
                clip: (0, sh),
                dirty: false,
            }
        }
    }
    pub fn clip(&mut self, top: i32, bottom: i32) {
        let a = self.px(top).max(0);
        let b = self.px(bottom).min(self.sh);
        self.clip = (a, b);
        unsafe {
            SelectClipRgn(self.dc, null_mut());
            IntersectClipRect(self.dc, 0, a, self.sw, b);
        }
    }
    pub fn unclip(&mut self) {
        self.clip(0, self.h + 1)
    }
    pub fn px(&self, n: i32) -> i32 {
        (n as f32 * self.k).round() as i32
    }
    pub fn round(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, color: u32) {
        let color = theme::surface(color, self.dark);
        if w <= 0 || h <= 0 {
            return;
        }
        let (x1, y1, x2, y2) = (self.px(x), self.px(y), self.px(x + w), self.px(y + h));
        let l = x1.max(0);
        let rr = x2.min(self.sw);
        if l >= rr || y1 >= self.clip.1 || y2 <= self.clip.0 {
            return;
        }
        if self.dirty {
            unsafe {
                GdiFlush();
            }
            self.dirty = false
        }
        let radius = self.px(r).min((x2 - x1) / 2).min((y2 - y1) / 2).max(0);
        for j in y1.max(self.clip.0)..y2.min(self.clip.1) {
            let dy = radius - (j - y1).min(y2 - 1 - j);
            let edge = if dy > 0 {
                let a = radius as f32;
                a - (a * a - (dy as f32 - 0.5).powi(2)).max(0.).sqrt()
            } else {
                0.
            };
            let a = l.max(x1 + edge as i32);
            let b = rr.min(x2 - edge as i32);
            if a >= b {
                continue;
            }
            unsafe {
                let row = self.ptr.add((j as usize) * (self.sw as usize));
                let alpha = ((1.0 - edge.fract()) * 255.0) as u32;
                let blend = |v: u32| {
                    let mut res = 0;
                    for shift in [0, 8, 16] {
                        res |= ((((color >> shift) & 255) * alpha
                            + ((v >> shift) & 255) * (255 - alpha))
                            / 255)
                            << shift;
                    }
                    res
                };
                if edge > 0. && b - a > 1 {
                    let left = row.add(a as usize);
                    *left = blend(*left);
                    let right = row.add((b - 1) as usize);
                    *right = blend(*right);
                    std::slice::from_raw_parts_mut(left.add(1), (b - a - 2) as usize).fill(color);
                } else {
                    std::slice::from_raw_parts_mut(row.add(a as usize), (b - a) as usize)
                        .fill(color);
                }
            }
        }
    }
    /// Composites `src` at logical (x, y) with an opacity, and keeps its click zones.
    /// Pixels still showing `keep` (the backdrop outside a rounded shape) stay intact.
    pub fn blend_from(&mut self, src: &Canvas, x: i32, y: i32, alpha: f32, keep: u32) {
        unsafe { GdiFlush() };
        self.dirty = false;
        let a = (alpha.clamp(0., 1.) * 255.).round() as u32;
        let (dx, dy) = (self.px(x), self.px(y));
        for j in 0..src.sh {
            let ty = dy + j;
            if ty < self.clip.0.max(0) || ty >= self.clip.1.min(self.sh) {
                continue;
            }
            for i in 0..src.sw {
                let tx = dx + i;
                if tx < 0 || tx >= self.sw {
                    continue;
                }
                // Both rectangles were bounds-checked above.
                unsafe {
                    let d = &mut *self.ptr.add((ty * self.sw + tx) as usize);
                    if *d & 0xffffff == keep {
                        continue;
                    }
                    let s = *src.ptr.add((j * src.sw + i) as usize);
                    let mut out = 0;
                    for shift in [0, 8, 16] {
                        out |= ((((s >> shift) & 255) * a + ((*d >> shift) & 255) * (255 - a))
                            / 255)
                            << shift;
                    }
                    *d = out;
                }
            }
        }
        for hit in &src.hits {
            let [hx, hy, hw, hh] = hit.r;
            self.hit(&hit.id, [hx + x, hy + y, hw, hh]);
        }
    }
    /// Copy of the finished frame, for the next page transition.
    #[cfg(test)]
    pub fn snapshot(&mut self) -> Vec<u32> {
        let mut frame = Vec::new();
        self.snapshot_into(&mut frame);
        frame
    }
    /// Same as `snapshot`, reusing the buffer of the previous copy.
    pub fn snapshot_into(&mut self, frame: &mut Vec<u32>) {
        unsafe { GdiFlush() };
        self.dirty = false;
        // The DIB holds exactly sw × sh pixels.
        let pixels = unsafe { std::slice::from_raw_parts(self.ptr, (self.sw * self.sh) as usize) };
        frame.clear();
        frame.extend_from_slice(pixels);
    }
    /// Page transition inside the logical rectangle `area`: the old page fades
    /// into the background, then the new one rises from 18 px lower and fades
    /// in as a cascade, the top first and each lower band a little later, so
    /// the two pages never read on top of each other. `t` runs from 0 to 1.
    pub fn reveal(&mut self, previous: &[u32], area: [i32; 4], t: f32) {
        if previous.len() != (self.sw * self.sh) as usize {
            return;
        }
        let x0 = self.px(area[0]).clamp(0, self.sw);
        let x1 = self.px(area[0] + area[2]).clamp(0, self.sw);
        let y0 = self.px(area[1]).clamp(0, self.sh);
        let y1 = self.px(area[1] + area[3]).clamp(0, self.sh);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        unsafe { GdiFlush() };
        self.dirty = false;
        let t = t.clamp(0., 1.);
        // The old page is gone after 35 %.
        let out = (1. - t / 0.35).max(0.);
        let wo = (out * out * 256.) as i32;
        let rise = self.px(18) as f32;
        let span = (y1 - y0).max(1) as f32;
        // The page background, read where pages draw nothing: the bottom-right corner.
        let bg = unsafe { *self.ptr.add(((y1 - 1) * self.sw + x1 - 1) as usize) };
        // Bottom-up, so each row still reads the untouched rows above it.
        for j in (y0..y1).rev() {
            // Each band starts up to 28 % later than the top one; ease out cubic.
            let lag = 0.28 * (j - y0) as f32 / span;
            let e = 1. - (1. - ((t - 0.12 - lag) / 0.6).clamp(0., 1.)).powi(3);
            let wn = (e * 256.) as i32;
            let from = (j - ((1. - e) * rise).round() as i32).max(y0);
            for i in x0..x1 {
                // Both coordinates were clamped to the bitmap above.
                unsafe {
                    let new = *self.ptr.add((from * self.sw + i) as usize);
                    let old = previous[(j * self.sw + i) as usize];
                    let mut px = 0;
                    for s in [0, 8, 16] {
                        let b = (bg >> s & 255) as i32;
                        let (n, o) = ((new >> s & 255) as i32 - b, (old >> s & 255) as i32 - b);
                        px |= ((b + ((n * wn + o * wo) >> 8)).clamp(0, 255) as u32) << s;
                    }
                    *self.ptr.add((j * self.sw + i) as usize) = px;
                }
            }
        }
    }
    /// A rounded shape filled with the aurora from left to right, as the
    /// halo of the main actions. Its corners are smoothed like `round`.
    pub fn aurora_round(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32) {
        if w <= 0 || h <= 0 {
            return;
        }
        let (x1, y1, x2, y2) = (self.px(x), self.px(y), self.px(x + w), self.px(y + h));
        let l = x1.max(0);
        let rr = x2.min(self.sw);
        if l >= rr || y1 >= self.clip.1 || y2 <= self.clip.0 {
            return;
        }
        if self.dirty {
            unsafe {
                GdiFlush();
            }
            self.dirty = false
        }
        let radius = self.px(r).min((x2 - x1) / 2).min((y2 - y1) / 2).max(0);
        let span = (x2 - x1).max(1) as f32;
        for j in y1.max(self.clip.0)..y2.min(self.clip.1) {
            let dy = radius - (j - y1).min(y2 - 1 - j);
            let edge = if dy > 0 {
                let a = radius as f32;
                a - (a * a - (dy as f32 - 0.5).powi(2)).max(0.).sqrt()
            } else {
                0.
            };
            let a = l.max(x1 + edge as i32);
            let b = rr.min(x2 - edge as i32);
            if a >= b {
                continue;
            }
            let cover = 1.0 - edge.fract();
            for i in a..b {
                let color = aurora((i - x1) as f32 / span);
                // The row is inside the DIB: a and b are clamped to it above.
                let p = unsafe { &mut *self.ptr.add((j * self.sw + i) as usize) };
                *p = if edge > 0. && (i == a || i == b - 1) {
                    mix(*p, color, cover)
                } else {
                    color
                };
            }
        }
    }
    /// A soft aurora light centred on (`cx`, `cy`), fading out at `radius`,
    /// within the rectangle `area`. Only pixels of the `on` surface take it:
    /// text, icons and rounded edges already drawn stay crisp.
    pub fn glow(&mut self, area: [i32; 4], cx: i32, cy: i32, radius: i32, strength: f32, on: u32) {
        let on = theme::surface(on, self.dark);
        let [x, y, w, h] = area;
        let (x1, y1) = (self.px(x).max(0), self.px(y).max(self.clip.0));
        let (x2, y2) = (self.px(x + w).min(self.sw), self.px(y + h).min(self.clip.1));
        let (cx, cy, r) = (
            self.px(cx) as f32,
            self.px(cy) as f32,
            self.px(radius).max(1) as f32,
        );
        if x1 >= x2 || y1 >= y2 {
            return;
        }
        if self.dirty {
            unsafe {
                GdiFlush();
            }
            self.dirty = false
        }
        for j in y1..y2 {
            for i in x1..x2 {
                let (dx, dy) = (i as f32 - cx, j as f32 - cy);
                let d = (dx * dx + dy * dy).sqrt() / r;
                if d >= 1. {
                    continue;
                }
                // The row is inside the DIB: the area is clamped to it above.
                let p = unsafe { &mut *self.ptr.add((j * self.sw + i) as usize) };
                if *p != on {
                    continue;
                }
                // The light fades out before the edges of the area: never a hard line.
                let feather = self.px(56).max(1) as f32;
                let ex = ((i - x1).min(x2 - 1 - i) as f32 / feather).min(1.);
                let ey = ((j - y1).min(y2 - 1 - j) as f32 / feather).min(1.);
                let falloff = (1. - d) * (1. - d) * ex * ey;
                // Blue at the left of the light, orange at its right, as the aurora.
                let color = aurora(0.5 + dx / (2. * r));
                *p = mix(*p, color, strength * falloff);
            }
        }
    }
    /// Card: 16 px corners, a hairline and, in the light theme, a soft drop shadow.
    pub fn panel(&mut self, x: i32, y: i32, w: i32, h: i32) {
        if !self.dark {
            self.round(x - 1, y + 1, w + 2, h + 3, 18, 0xeef0f5);
            self.round(x, y + 1, w, h + 1, 17, 0xe3e5ee);
        }
        self.round(x, y, w, h, 16, FAINT);
        self.round(x + 1, y + 1, w - 2, h - 2, 15, WHITE)
    }
    #[allow(
        clippy::too_many_arguments,
        reason = "GDI text layout and font parameters are independent"
    )]
    fn glyphs(
        &mut self,
        r: [i32; 4],
        s: &str,
        size: i32,
        bold: bool,
        c: u32,
        mut flags: u32,
        symbol: bool,
    ) -> i32 {
        let [x, y, w, h] = r;
        if w < 1 || s.is_empty() {
            return 0;
        }
        let rtl = !symbol && arabic(s);
        let size = if rtl { size + 1 } else { size };
        let height = self.px(size.max(12));
        if rtl {
            flags |= DT_RTLREADING;
            if flags & DT_CENTER == 0 {
                flags |= DT_RIGHT
            }
        }
        let weight = if bold && size >= 20 {
            700
        } else if bold {
            600
        } else {
            400
        };
        let title = height >= self.px(20);
        unsafe {
            let font = *self
                .fonts
                .entry((height, weight, symbol))
                .or_insert_with(|| {
                    CreateFontW(
                        -height,
                        0,
                        0,
                        0,
                        weight,
                        0,
                        0,
                        0,
                        DEFAULT_CHARSET as _,
                        0,
                        0,
                        CLEARTYPE_QUALITY as _,
                        0,
                        wide(if symbol {
                            "Segoe MDL2 Assets"
                        } else {
                            face(weight, title)
                        })
                        .as_ptr(),
                    )
                });
            let old = SelectObject(self.dc, font);
            SetTextColor(self.dc, rgb(theme::text(c, self.dark)));
            let mut bounds = RECT {
                left: self.px(x),
                top: self.px(y),
                right: self.px(x + w),
                bottom: self.px(y + h),
            };
            let buf = wide(s);
            let val = DrawTextW(
                self.dc,
                buf.as_ptr(),
                buf.len() as i32 - 1,
                &mut bounds,
                flags | DT_NOPREFIX,
            );
            SelectObject(self.dc, old);
            self.dirty = true;
            (val as f32 / self.k).ceil() as i32
        }
    }
    #[allow(
        clippy::too_many_arguments,
        reason = "Keep drawing coordinates explicit at call sites"
    )]
    pub fn txt(&mut self, x: i32, y: i32, w: i32, s: &str, size: i32, bold: bool, c: u32) {
        self.glyphs(
            [x, y, w, size + 9],
            s,
            size,
            bold,
            c,
            DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
            false,
        );
    }
    pub fn mid(&mut self, r: [i32; 4], s: &str, size: i32, bold: bool, c: u32) {
        self.glyphs(
            r,
            s,
            size,
            bold,
            c,
            DT_SINGLELINE | DT_VCENTER | DT_CENTER | DT_END_ELLIPSIS,
            false,
        );
    }
    pub fn icon(&mut self, r: [i32; 4], code: char, size: i32, c: u32) {
        self.glyphs(
            r,
            &code.to_string(),
            size,
            false,
            c,
            DT_SINGLELINE | DT_VCENTER | DT_CENTER,
            true,
        );
    }
    pub fn measure(&mut self, w: i32, s: &str, size: i32) -> i32 {
        self.glyphs(
            [0, 0, w, 5000],
            s,
            size,
            false,
            INK,
            DT_WORDBREAK | DT_CALCRECT,
            false,
        )
        .max(size + 6)
    }
    pub fn wrap(&mut self, x: i32, y: i32, w: i32, s: &str, size: i32, c: u32) -> i32 {
        let h = self.measure(w, s, size);
        if self.px(y + h) >= self.clip.0 && self.px(y) < self.clip.1 {
            self.glyphs([x, y, w, h + 3], s, size, false, c, DT_WORDBREAK, false);
        }
        h
    }
    pub fn hit(&mut self, id: &str, r: [i32; 4]) -> bool {
        let [x, y, w, h] = r;
        let start = y.max((self.clip.0 as f32 / self.k).ceil() as i32);
        let end = (y + h).min((self.clip.1 as f32 / self.k) as i32);
        if start < end {
            self.hits.push(Hit {
                id: id.into(),
                r: [x, start, w, end - start],
            })
        }
        self.hover == id || self.focus == id
    }
    pub fn button(&mut self, id: &str, r: [i32; 4], s: &str, kind: i32) {
        let [x, y, w, h] = r;
        let hot = self.hit(id, r);
        let dark = self.dark;
        let colours = |hot: bool| {
            // Primary actions use the island ink: black in light mode, white in dark mode.
            let ink = match (dark, hot) {
                (false, false) => INK,
                (false, true) => 0x3a3a3c,
                (true, false) => 0xe8e8ed,
                (true, true) => 0xfefefe,
            };
            let (bg, fg, border) = match kind {
                1 => (ink, if dark { 0x111113 } else { WHITE }, ink),
                2 => (if hot { 0xe3e6ee } else { SOFT }, INK, SOFT),
                3 => (if hot { 0xffe2df } else { 0xfff0ed }, RED, 0xffddd6),
                4 => (if hot { 0x424667 } else { TILE }, WHITE, 0x454863),
                5 => (if hot { 0xa9a3fa } else { MINT }, DARK, MINT),
                _ => (
                    if hot { PAPER } else { WHITE },
                    INK,
                    if hot { 0xbfc2cc } else { FAINT },
                ),
            };
            (theme::surface(bg, dark), fg, theme::surface(border, dark))
        };
        // The hovered button eases from its resting colours to its hover colours.
        let (bg, fg, border) = if hot && self.hover_mix < 1. {
            let ((b0, _, r0), (b1, f, r1)) = (colours(false), colours(true));
            (mix(b0, b1, self.hover_mix), f, mix(r0, r1, self.hover_mix))
        } else {
            colours(hot)
        };
        // Held down: the button sinks 1 px on each side and darkens a little.
        let (x, y, w, h, bg) = if hot && self.pressed == id {
            let shade = if dark { WHITE } else { 0x000000 };
            (x + 1, y + 1, w - 2, h - 2, mix(bg, shade, 0.09))
        } else {
            (x, y, w, h, bg)
        };
        let r = [x, y, w, h];
        // Every action is a capsule, like the island controls.
        let corner = if kind >= 4 && self.w > 400 { 10 } else { h / 2 };
        self.round(
            x,
            y,
            w,
            h,
            corner,
            if id == self.focus {
                if self.dark {
                    0x8e80ff
                } else {
                    PINE_HOT
                }
            } else {
                border
            },
        );
        self.round(x + 1, y + 1, w - 2, h - 2, corner - 1, bg);
        let size = if h >= 35 && w >= 100 && s.chars().count() as i32 * 8 + 14 <= w {
            14
        } else {
            13
        };
        self.mid(r, s, size, kind != 0 || h >= 35, fg);
    }
    pub fn logo(&mut self, x: i32, y: i32) {
        self.mark(x, y, 34);
    }
    pub fn mark(&mut self, x: i32, y: i32, side: i32) {
        thread_local! {static MARK:std::cell::RefCell<(i32,Vec<[u8;4]>)>=const{std::cell::RefCell::new((0,Vec::new()))};}
        let d = self.px(side);
        let x = self.px(x);
        let y = self.px(y);
        if x < 0 || y < 0 || x + d > self.sw || y + d > self.sh {
            return;
        }
        if self.dirty {
            unsafe {
                GdiFlush();
            }
            self.dirty = false;
        }
        MARK.with_borrow_mut(|(size, pixels)| {
            if *size != d {
                *size = d;
                *pixels = (0..d * d)
                    .map(|i| crate::brand::pixel((i % d) as _, (i / d) as _, d as _))
                    .collect();
            }
            for (i, &[r, g, b, a]) in pixels.iter().enumerate() {
                let i = i as i32;
                // The full square is inside the top-down DIB, as checked above.
                let p = unsafe { &mut *self.ptr.add(((y + i / d) * self.sw + x + i % d) as usize) };
                let blend = |v: u8, shift: u32| {
                    (u32::from(v) * u32::from(a) + ((*p >> shift) & 255) * u32::from(255 - a)) / 255
                };
                *p = blend(r, 16) << 16 | blend(g, 8) << 8 | blend(b, 0);
            }
        });
    }
    pub fn tool(&mut self, id: &str, icon: &'static str, x: i32, y: i32, color: u32) {
        if self.hit(id, [x, y, 30, 30]) {
            self.round(x, y, 30, 30, 15, SOFT);
        }
        self.symbol(icon, [x + 15, y + 15], 18, color);
    }
    pub fn width_of(&mut self, text: &str, size: i32, bold: bool) -> i32 {
        if text.is_empty() {
            return 0;
        }
        // Use the same font selection as glyphs, including the DPI-scaled GDI weight.
        self.glyphs(
            [0, 0, 16000, 200],
            text,
            size,
            bold,
            INK,
            DT_SINGLELINE | DT_CALCRECT,
            false,
        );
        let weight = if bold && size >= 20 {
            700
        } else if bold {
            600
        } else {
            400
        };
        let key = (
            self.px(size + if arabic(text) { 1 } else { 0 }),
            weight,
            false,
        );
        let Some(font) = self.fonts.get(&key) else {
            return 0;
        };
        let mut sz = SIZE::default();
        let chars = wide(text);
        unsafe {
            let old = SelectObject(self.dc, *font);
            GetTextExtentPoint32W(self.dc, chars.as_ptr(), (chars.len() - 1) as i32, &mut sz);
            SelectObject(self.dc, old);
        }
        (sz.cx as f32 / self.k).ceil() as i32
    }
    pub fn heading(&mut self, x: i32, y: i32, w: i32, s: &str, size: i32) -> i32 {
        let flags = DT_WORDBREAK | DT_EDITCONTROL;
        let h = self
            .glyphs(
                [x, y, w, 8000],
                s,
                size,
                true,
                INK,
                flags | DT_CALCRECT,
                false,
            )
            .max(size + 5);
        self.glyphs([x, y, w, h + 3], s, size, true, INK, flags, false);
        h
    }
    pub(crate) fn pixels(&self) -> Vec<u8> {
        unsafe {
            GdiFlush();
        }
        let buf =
            unsafe { std::slice::from_raw_parts(self.ptr, self.sw as usize * self.sh as usize) };
        buf.iter()
            .flat_map(|v| [(v >> 16) as u8, (v >> 8) as u8, *v as u8])
            .collect()
    }
    pub fn png(&self, path: &Path) -> anyhow::Result<()> {
        let rgb = self.pixels();
        let mut enc = png::Encoder::new(
            std::io::BufWriter::new(std::fs::File::create(path)?),
            self.sw as u32,
            self.sh as u32,
        );
        enc.set_color(png::ColorType::Rgb);
        enc.write_header()?.write_image_data(&rgb)?;
        Ok(())
    }
}
impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            for &f in self.fonts.values() {
                DeleteObject(f);
            }
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

mod icons;
pub(crate) mod theme;
impl Canvas {
    pub fn video_frame(&self, x: i32, y: i32, w: i32, frame: &[u8]) {
        use crate::media::player::{HEIGHT, WIDTH};
        if frame.len() == WIDTH * HEIGHT * 4 {
            self.blit_media(x, y, w, WIDTH as i32, HEIGHT as i32, frame.as_ptr().cast());
        }
    }
    pub fn thumbnail(&self, x: i32, y: i32, w: i32, pixels: &[u32]) {
        if pixels.len() != 160 * 90 || y > self.h || y + w * 9 / 16 < 0 {
            return;
        }
        self.blit_media(x, y, w, 160, 90, pixels.as_ptr().cast());
    }
    fn blit_media(
        &self,
        x: i32,
        y: i32,
        w: i32,
        width: i32,
        height: i32,
        bits: *const std::ffi::c_void,
    ) {
        unsafe {
            let mut bi: BITMAPINFO = zeroed();
            bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            bi.bmiHeader.biWidth = width;
            bi.bmiHeader.biHeight = -height;
            bi.bmiHeader.biPlanes = 1;
            bi.bmiHeader.biBitCount = 32;
            let old_mode = SetStretchBltMode(self.dc, HALFTONE);
            SetBrushOrgEx(self.dc, 0, 0, null_mut());
            StretchDIBits(
                self.dc,
                self.px(x),
                self.px(y),
                self.px(w),
                self.px(w * 9 / 16),
                0,
                0,
                width,
                height,
                bits,
                &bi,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
            SetStretchBltMode(self.dc, old_mode);
        }
    }
}
#[test]
fn page_transition_goes_from_old_to_new_frame() {
    let mut old = Canvas::new(40, 40, 1.);
    old.round(0, 0, 40, 40, 0, 0x000000);
    let before = old.snapshot();
    let frame = |t: f32| {
        let mut c = Canvas::new(40, 40, 1.);
        c.round(0, 0, 40, 40, 0, 0xffffff);
        c.reveal(&before, [10, 0, 30, 40], t);
        c.snapshot()
    };
    let (start, middle, end) = (frame(0.), frame(0.1), frame(1.));
    // Left of the area: always the new frame. Inside: old at 0, new at 1, fading early on.
    assert_eq!(start[20 * 40 + 5] & 0xffffff, 0xffffff);
    assert_eq!(start[20 * 40 + 25] & 0xffffff, 0x000000);
    assert_eq!(end[20 * 40 + 25] & 0xffffff, 0xffffff);
    let grey = middle[20 * 40 + 25] & 255;
    assert!(grey > 64 && grey < 192, "{grey}");
    assert_eq!(mix(0x000000, 0xffffff, 0.5) & 255, 127);
}
#[test]
fn selections_glide_and_numbers_count() {
    let mut c = Canvas::new(40, 40, 1.);
    // Renders and tests: no motion, the target at once.
    assert_eq!(c.glide("test-still", [5, 0, 10, 2]), [5, 0, 10, 2]);
    c.motion = true;
    assert_eq!(c.glide("test-glide", [0, 0, 10, 2]), [0, 0, 10, 2]);
    assert!(!c.moving, "a first appearance does not move");
    let mid = c.glide("test-glide", [100, 0, 10, 2]);
    assert!(c.moving && mid[0] < 100, "{mid:?}");
    // Sideways: a scroll follows at once, a move to the side glides.
    c.glide_x("test-side", [0, 0, 10, 2]);
    assert_eq!(c.glide_x("test-side", [0, 50, 10, 2]), [0, 50, 10, 2]);
    assert!(c.glide_x("test-side", [80, 50, 10, 2])[0] < 80);
    // The spring overshoots a little, then rests exactly on the target.
    assert!((0..10).any(|i| spring(0.5 + i as f32 * 0.04) > 1.0));
    assert_eq!(spring(1.), 1.);
    assert!(spring(0.).abs() < 1e-4);
    // A number counts up from zero the first time.
    assert!(c.count("test-count", 40) < 40);
    std::thread::sleep(std::time::Duration::from_millis(400));
    c.moving = false;
    assert_eq!(c.glide("test-glide", [100, 0, 10, 2]), [100, 0, 10, 2]);
    assert_eq!(c.count("test-count", 40), 40);
    assert!(!c.moving);
}
