use std::{collections::HashMap, mem::zeroed, path::Path, ptr::null_mut};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*};

pub const INK: u32 = 0x252522;
pub const PINE: u32 = 0x1669b2;
pub const MINT: u32 = 0xcfe6fe;
pub const SOFT: u32 = 0xefefed;
pub const DIM: u32 = 0x696963;
pub const FAINT: u32 = 0xe9e9e7;
pub const PAPER: u32 = 0xf8f8f7;
pub const ON_ACCENT: u32 = 0xfefeff;
pub const WHITE: u32 = 0xffffff;
pub const RED: u32 = 0xb33a32;
pub const DARK: u32 = 0x242423;
pub const TILE: u32 = 0x383837;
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
        self.round(x, y, w, h, 7, FAINT);
        self.round(x + 1, y + 1, w - 2, h - 2, 6, WHITE)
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
                        } else if weight == 700 {
                            "Segoe UI"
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
            1 => (if hot { 0x145892 } else { PINE }, WHITE, PINE),
            2 => (if hot { 0xe7e7e4 } else { SOFT }, INK, SOFT),
            3 => (if hot { 0xffe2df } else { 0xfff0ed }, RED, 0xffddd6),
            4 => (if hot { 0x424667 } else { TILE }, WHITE, 0x454863),
            5 => (if hot { 0xa9a3fa } else { MINT }, DARK, MINT),
            _ => (
                if hot { PAPER } else { WHITE },
                INK,
                if hot { 0xbdbdb8 } else { FAINT },
            ),
        };
        let corner = if kind >= 4 && self.w <= 400 {
            h / 2
        } else if h >= 34 {
            8
        } else {
            6
        };
        self.round(
            x,
            y,
            w,
            h,
            corner,
            if id == self.focus {
                if self.dark {
                    0x85c0fa
                } else {
                    0x08457b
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
            self.round(x, y, 30, 30, 5, SOFT);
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
