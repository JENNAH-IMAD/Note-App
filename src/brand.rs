//! The NoteAI mark, shared by the Windows resource and both windows: two code
//! brackets around three rising voice levels, white on a black rounded square
//! lit from the top left. Measured on the reference artwork (1254 px, square
//! from 57 to 1194): one unit is 11.6 px.
//! The same 100-unit geometry is drawn by the phone (widgets.dart) and the site (icons.tsx).

/// Stroke radius of the brackets, then of the voice levels.
pub const STROKE: f32 = 3.4;
pub const LEVEL: f32 = 3.0;
/// Corner radius of the square, 98 units wide.
pub const CORNER: f32 = 26.0;
/// The brackets: three points each.
pub const LEFT: [(f32, f32); 3] = [(34.0, 32.1), (19.2, 49.2), (34.0, 66.3)];
pub const RIGHT: [(f32, f32); 3] = [(66.2, 32.1), (81.0, 49.2), (66.2, 66.3)];
/// The three voice levels, bottom to top, slanted like a forward slash.
pub const LEVELS: [[(f32, f32); 2]; 3] = [
    [(36.9, 53.8), (38.7, 48.7)],
    [(45.0, 57.4), (48.6, 45.2)],
    [(54.5, 57.9), (59.4, 36.8)],
];
/// The square: lighter at the top, almost black at the bottom.
pub const TOP: u8 = 0x26;
pub const BOTTOM: u8 = 0x0e;

fn segment(x: f32, y: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (u, v) = (b.0 - a.0, b.1 - a.1);
    let t = (((x - a.0) * u + (y - a.1) * v) / (u * u + v * v)).clamp(0.0, 1.0);
    (x - a.0 - u * t).hypot(y - a.1 - v * t)
}

/// A straight-alpha RGBA pixel for a square icon of physical side `size`.
/// Distances use a 100-unit drawing grid, with one physical pixel of antialiasing.
pub fn pixel(x: u32, y: u32, size: u32) -> [u8; 4] {
    if x >= size || y >= size {
        return [0; 4];
    }
    let scale = size as f32 / 100.0;
    let px = (x as f32 + 0.5) / scale;
    let py = (y as f32 + 0.5) / scale;
    let coverage = |distance: f32| (0.5 - distance * scale).clamp(0.0, 1.0);

    // Rounded square, 98 units wide.
    let half = 49.0 - CORNER;
    let dx = ((px - 50.0).abs() - half).max(0.0);
    let dy = ((py - 50.0).abs() - half).max(0.0);
    let edge = dx.hypot(dy) - CORNER;
    let alpha = coverage(edge);

    // Small shells get slightly bolder lines, so the bars do not vanish.
    let bold = 0.75 / scale;
    let mut d = f32::MAX;
    for bracket in [LEFT, RIGHT] {
        d = d.min(segment(px, py, bracket[0], bracket[1]) - STROKE.max(bold));
        d = d.min(segment(px, py, bracket[1], bracket[2]) - STROKE.max(bold));
    }
    for [a, b] in LEVELS {
        d = d.min(segment(px, py, a, b) - LEVEL.max(bold));
    }
    let ink = coverage(d);
    // Vertical light, and a thin highlight on the rim, strongest at the top left.
    let shade = |t: f32| BOTTOM as f32 + (TOP as f32 - BOTTOM as f32) * t;
    let mut base = shade(1.0 - ((py - 1.0) / 98.0).clamp(0.0, 1.0));
    if size >= 48 {
        let rim = (1.0 + edge / 1.2).clamp(0.0, 1.0);
        let light = (1.0 - (px + py - 2.0) / 120.0).clamp(0.0, 1.0);
        base += (150.0 - base) * rim * light * 0.8;
    }
    let tint = |c: f32| (c + (255.0 - c) * ink).round() as u8;
    let blue = base + 1.0;
    [
        tint(base),
        tint(base),
        tint(blue),
        (255.0 * alpha).round() as u8,
    ]
}

/// Writes a large proof of the vector mark: `cargo test brand_icons -- --ignored`.
#[cfg(test)]
mod icons {
    fn write(path: &std::path::Path, size: u32, opaque: bool) {
        let mut data = Vec::with_capacity((size * size * 4) as usize);
        for y in 0..size {
            for x in 0..size {
                let mut p = super::pixel(x, y, size);
                if opaque {
                    // iOS icons have no transparency: the system rounds the corners itself.
                    let a = p[3] as f32 / 255.0;
                    for (c, bg) in [super::BOTTOM; 3].into_iter().enumerate() {
                        p[c] = (p[c] as f32 * a + bg as f32 * (1.0 - a)).round() as u8;
                    }
                    p[3] = 255;
                }
                data.extend_from_slice(&p);
            }
        }
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
        let mut enc = png::Encoder::new(file, size, size);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(&data).unwrap();
    }

    #[test]
    #[ignore = "writes the icon files"]
    fn brand_icons() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        write(&root.join("target/brand/mark-512.png"), 512, false);
        // The phone icons come from the artwork itself: scripts/icons.ps1.
    }
}
