//! One vector mark shared by the Windows resource and both Studio windows.

/// A straight-alpha RGBA pixel for a square icon of physical side `size`.
/// Distances use a 100-unit drawing grid, with one physical pixel of antialiasing.
pub fn pixel(x: u32, y: u32, size: u32) -> [u8; 4] {
    if x >= size || y >= size {
        return [0; 4];
    }
    let scale = size as f32 / 100.0;
    let x = ((x as f32 + 0.5) / scale - 50.0).abs();
    let y = (y as f32 + 0.5) / scale;
    let coverage = |distance: f32| (0.5 - distance * scale).clamp(0.0, 1.0);

    let dx = (x - 25.0).max(0.0);
    let dy = ((y - 50.0).abs() - 25.0).max(0.0);
    let alpha = coverage((dx * dx + dy * dy).sqrt() - 24.0);

    // Mirror a rounded diagonal to form the A. The three voice levels
    // replace the crossbar and have the same optical baseline as its feet.
    let t = ((x * 30.0 + (y - 23.0) * 50.0) / 3400.0).clamp(0.0, 1.0);
    let ax = x - t * 30.0;
    let ay = y - 23.0 - t * 50.0;
    let arch = (ax * ax + ay * ay).sqrt() - 5.6;
    let bar = |cx: f32, top: f32, radius: f32| {
        let bx = x - cx;
        let by = y - y.clamp(top, 78.5 - radius);
        (bx * bx + by * by).sqrt() - radius
    };
    // Align the two outside levels to pixel centres at the smallest shell sizes.
    let levels = if size == 16 || size == 20 {
        bar(0.0, 57.0, 0.96 / scale).min(bar(2.5 / scale, 71.0, 3.5))
    } else {
        bar(0.0, 55.0, 4.0).min(bar(11.6, 68.0, 4.0))
    };
    let ink = coverage(arch.min(levels));
    let tint = |base: u8| (base as f32 + (255 - base) as f32 * ink).round() as u8;
    [
        tint(0x28),
        tint(0x28),
        tint(0x26),
        (255.0 * alpha).round() as u8,
    ]
}
