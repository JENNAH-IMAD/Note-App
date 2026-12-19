//! The NoteAI mark, shared by the Windows resource and both windows: two code
//! brackets around three rising voice levels, white on a black rounded square.
//! The same 100-unit geometry is drawn by the phone (widgets.dart) and the site (icons.tsx).

/// Stroke radius of the brackets, then of the voice levels.
pub const STROKE: f32 = 3.4;
pub const LEVEL: f32 = 2.9;
/// The brackets: three points each.
pub const LEFT: [(f32, f32); 3] = [(34.0, 31.0), (18.5, 50.0), (34.0, 69.0)];
pub const RIGHT: [(f32, f32); 3] = [(66.0, 31.0), (81.5, 50.0), (66.0, 69.0)];
/// The three voice levels, bottom to top, slanted like a forward slash.
pub const LEVELS: [[(f32, f32); 2]; 3] = [
    [(36.6, 55.0), (39.6, 49.0)],
    [(44.4, 58.6), (49.0, 44.2)],
    [(54.4, 58.6), (59.6, 36.4)],
];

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

    // Rounded square, 98 units wide, corner radius 24.
    let dx = ((px - 50.0).abs() - 25.0).max(0.0);
    let dy = ((py - 50.0).abs() - 25.0).max(0.0);
    let alpha = coverage(dx.hypot(dy) - 24.0);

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
    let tint = |base: u8| (base as f32 + (255 - base) as f32 * ink).round() as u8;
    [
        tint(0x0b),
        tint(0x0b),
        tint(0x0d),
        (255.0 * alpha).round() as u8,
    ]
}

/// Writes the phone icons and a large proof: `cargo test brand_icons -- --ignored`.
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
                    for (c, bg) in [0x0b, 0x0b, 0x0d].into_iter().enumerate() {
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
        let android = root.join("mobile/app/android/app/src/main/res");
        for (dir, size) in [
            ("mdpi", 48),
            ("hdpi", 72),
            ("xhdpi", 96),
            ("xxhdpi", 144),
            ("xxxhdpi", 192),
        ] {
            write(
                &android.join(format!("mipmap-{dir}/ic_launcher.png")),
                size,
                false,
            );
        }
        let ios = root.join("mobile/app/ios/Runner/Assets.xcassets/AppIcon.appiconset");
        for entry in std::fs::read_dir(&ios).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            let Some(spec) = name
                .strip_prefix("Icon-App-")
                .and_then(|s| s.strip_suffix(".png"))
            else {
                continue;
            };
            let (side, scale) = spec.split_once('@').unwrap();
            let side: f32 = side.split('x').next().unwrap().parse().unwrap();
            let scale: f32 = scale.trim_end_matches('x').parse().unwrap();
            write(&path, (side * scale).round() as u32, true);
        }
    }
}
