use super::*;
pub fn surface(c: u32, dark: bool) -> u32 {
    if !dark {
        return c;
    }
    match c {
        INK => 0xf0eeeb,
        PAPER => 0x202020,
        WHITE => 0x191919,
        FAINT => 0x333333,
        SOFT | 0xf4f3ff => 0x2c2c2c,
        0xe7e7e4 | 0xbdbdb8 => 0x393939,
        0xe2efdc => 0x244333,
        0xfdebd3 => 0x503823,
        0xe3effb => 0x203c57,
        0xffeeeb | 0xffe2df | 0xfff0ed | 0xffddd6 => 0x502d38,
        _ => c,
    }
}
pub fn text(c: u32, dark: bool) -> u32 {
    if !dark {
        return c;
    }
    match c {
        INK => 0xf0eeeb,
        DIM | 0x52576a => 0xaaa9a6,
        PINE => 0x85c0fa,
        RED => 0xffa49e,
        0x16755d => 0x67e4c0,
        0x90561c => 0xffc982,
        _ => c,
    }
}

#[test]
fn readable_controls_in_both_themes() {
    fn luminance(c: u32) -> f64 {
        let channel = |shift: u32| {
            let v = ((c >> shift) & 255) as f64 / 255.;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        channel(16) * 0.2126 + channel(8) * 0.7152 + channel(0) * 0.0722
    }
    for dark in [false, true] {
        for (fg, bg) in [
            (INK, PAPER),
            (INK, WHITE),
            (DIM, WHITE),
            (DIM, PAPER),
            (PINE, SOFT),
            (WHITE, PINE),
            (RED, 0xfff0ed),
            (DARK, MINT),
            (WHITE, TILE),
        ] {
            let a = luminance(text(fg, dark));
            let b = luminance(surface(bg, dark));
            assert!(
                (a.max(b) + 0.05) / (a.min(b) + 0.05) >= 4.5,
                "fg {fg:x}, bg {bg:x}, dark {dark}"
            );
        }
    }
}
