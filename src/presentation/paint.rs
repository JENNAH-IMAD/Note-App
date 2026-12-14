use std::{collections::HashMap, mem::zeroed, path::Path, ptr::null_mut};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*};

pub const INK: u32 = 0x171e34;
pub const PINE: u32 = 0x5145d9;
pub const MINT: u32 = 0xc6c2ff;
pub const SOFT: u32 = 0xefeeff;
pub const DIM: u32 = 0x55637a;
pub const FAINT: u32 = 0xdfe3ed;
pub const PAPER: u32 = 0xf6f7fb;
pub const ON_ACCENT: u32 = 0xfefeff;
pub const WHITE: u32 = 0xffffff;
pub const RED: u32 = 0xb33a32;
pub const DARK: u32 = 0x18233f;
pub const SKY: u32 = 0xbfc1db;
pub const TILE: u32 = 0x30334f;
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
    clip: (i32, i32),
    dirty: bool,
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
    pub fn panel(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.round(x, y, w, h, 13, FAINT);
        self.round(x + 1, y + 1, w - 2, h - 2, 12, WHITE)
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
        let weight = if bold { 600 } else { 400 };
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
                        } else if bold {
                            "Segoe UI Semibold"
                        } else {
                            "Segoe UI"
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
        let (bg, fg, border) = match kind {
            1 => (if hot { 0x4237ac } else { PINE }, WHITE, PINE),
            2 => (if hot { 0xe1dfff } else { SOFT }, PINE, SOFT),
            3 => (if hot { 0xffe2df } else { 0xfff0ed }, RED, 0xffddd6),
            4 => (if hot { 0x424667 } else { TILE }, WHITE, 0x454863),
            5 => (if hot { 0xa9a3fa } else { MINT }, DARK, MINT),
            _ => (
                if hot { PAPER } else { WHITE },
                INK,
                if hot { 0x938ce0 } else { FAINT },
            ),
        };
        let corner = if kind >= 4 && self.w <= 400 {
            h / 2
        } else {
            10
        };
        self.round(
            x,
            y,
            w,
            h,
            corner,
            if id == self.focus { 0xf9ae52 } else { border },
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
        thread_local! {static MARK:std::cell::RefCell<(i32,Vec<[u8;4]>)>=const{std::cell::RefCell::new((0,Vec::new()))};}
        let d = self.px(34);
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
    /// Cache the static audio illustration so hovering does not recalculate its curves.
    pub fn ribbon(&mut self, x: i32, y: i32, w: i32, h: i32) {
        type Art = (i32, i32, Vec<u32>);
        thread_local! {static ART:std::cell::RefCell<Art>=const{std::cell::RefCell::new((0,0,Vec::new()))};}
        let (x, y, w, h) = (self.px(x), self.px(y), self.px(w), self.px(h));
        if w < 2 || h < 2 || x < 0 || x + w > self.sw {
            return;
        }
        if self.dirty {
            unsafe {
                GdiFlush();
            }
            self.dirty = false
        }
        ART.with_borrow_mut(|cache| {
            if (cache.0, cache.1) != (w, h) {
                let mut data = vec![DARK; (w * h) as usize];
                for i in 0..w {
                    let u = i as f32 / w as f32;
                    let fade = (u * 5.).min(1.) * ((1. - u) * 7.).min(1.);
                    for n in 0..33 {
                        let t = n as f32 / 32.;
                        let phase = u * 11. + t * 2.4;
                        let center = 0.5
                            + 0.28 * (phase.sin() * (u * std::f32::consts::PI).sin())
                            + 0.15 * (t - 0.5) * (u * 17.).cos()
                            + 0.07 * (u * 8. - t * 4.).cos();
                        let v = center * h as f32;
                        let color = if n < 16 {
                            [147., 136., 255.]
                        } else {
                            [94., 223., 235.]
                        };
                        for j in (v as i32 - 2).max(0)..=(v as i32 + 2).min(h - 1) {
                            let a =
                                (1. - (j as f32 - v).abs() / (1.25 * self.k)).max(0.) * fade * 0.72;
                            let p = &mut data[(j * w + i) as usize];
                            let blend = |shift: u32, c: f32| {
                                (((*p >> shift) & 255) as f32 * (1. - a) + c * a) as u32
                            };
                            *p = blend(16, color[0]) << 16
                                | blend(8, color[1]) << 8
                                | blend(0, color[2]);
                        }
                    }
                }
                *cache = (w, h, data);
            }
            for j in y.max(self.clip.0)..(y + h).min(self.clip.1) {
                let start = ((j - y) * w) as usize;
                // Row bounds are clipped to the DIB above.
                unsafe {
                    std::ptr::copy_nonoverlapping(
                        cache.2.as_ptr().add(start),
                        self.ptr.add((j * self.sw + x) as usize),
                        w as usize,
                    );
                }
            }
        });
    }
    pub fn png(&self, path: &Path) -> anyhow::Result<()> {
        unsafe {
            GdiFlush();
        }
        let buf =
            unsafe { std::slice::from_raw_parts(self.ptr, self.sw as usize * self.sh as usize) };
        let rgb: Vec<_> = buf
            .iter()
            .flat_map(|v| [(v >> 16) as u8, (v >> 8) as u8, *v as u8])
            .collect();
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
