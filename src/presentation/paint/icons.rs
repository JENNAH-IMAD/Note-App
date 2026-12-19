//! Rounded strokes on a shared 24-unit grid. Only coverage is cached, independent of theme.
use super::*;
use std::cell::RefCell;
thread_local! {static ICONS:RefCell<HashMap<(&'static str,i32),Vec<u8>>>=RefCell::new(HashMap::new());}
fn sample(name: &str, x: f32, y: f32) -> bool {
    let w = 0.94;
    let line = |a: f32, b: f32, c: f32, d: f32| {
        let (u, v) = (c - a, d - b);
        let t = (((x - a) * u + (y - b) * v) / (u * u + v * v)).clamp(0., 1.);
        (x - a - u * t).powi(2) + (y - b - v * t).powi(2) <= w * w
    };
    let path = |points: &[(i8, i8)]| {
        points
            .windows(2)
            .any(|p| line(p[0].0 as _, p[0].1 as _, p[1].0 as _, p[1].1 as _))
    };
    let rect = |a: f32, b: f32, c: f32, d: f32, r: f32| {
        let q = (a + r - x).max(x - c + r);
        let v = (b + r - y).max(y - d + r);
        let dist = q.max(v).min(0.) + q.max(0.).hypot(v.max(0.)) - r;
        dist.abs() <= w
    };
    let ring = |a: f32, b: f32, r: f32| ((x - a).hypot(y - b) - r).abs() <= w;
    match name {
        "min" => line(4., 12., 20., 12.),
        "max" => rect(5., 5., 19., 19., 0.5),
        "lock" => rect(5., 10., 19., 21., 2.) || (y < 10. && ring(12., 9., 5.)),
        "person" => {
            (x - 12.).hypot(y - 7.) < 4.
                || ((13.0..=21.0).contains(&y) && ((x - 12.) / 1.18).hypot(y - 20.) < 7.4)
        }
        "chat" => rect(3., 4., 21., 18., 6.) || path(&[(7, 18), (5, 21), (12, 18)]),
        "spark" => path(&[
            (12, 2),
            (14, 10),
            (22, 12),
            (14, 14),
            (12, 22),
            (10, 14),
            (2, 12),
            (10, 10),
            (12, 2),
        ]),
        "mic" => {
            rect(9., 3., 15., 14., 3.)
                || (y > 10. && ring(12., 10., 7.))
                || line(12., 17., 12., 21.)
        }
        "send" => line(12., 20., 12., 5.) || path(&[(6, 11), (12, 5), (18, 11)]),
        "stop" => rect(6., 6., 18., 18., 2.),
        "inbox" => path(&[
            (2, 13),
            (6, 4),
            (18, 4),
            (22, 13),
            (22, 20),
            (2, 20),
            (2, 13),
            (8, 13),
            (10, 16),
            (14, 16),
            (16, 13),
            (22, 13),
        ]),
        "copy" => rect(8., 8., 21., 21., 2.) || path(&[(5, 16), (3, 16), (3, 3), (16, 3), (16, 5)]),
        "out" => {
            path(&[(14, 3), (21, 3), (21, 10)])
                || path(&[(10, 21), (3, 21), (3, 14)])
                || line(21., 3., 14., 10.)
                || line(3., 21., 10., 14.)
        }
        "pen" => {
            path(&[(4, 15), (16, 3), (20, 7), (8, 19), (3, 20), (4, 15)])
                || line(11., 21., 21., 21.)
        }
        "circle" => ring(12., 12., 9.5),
        "calendar" => {
            rect(3., 5., 21., 20., 1.)
                || line(3., 9., 21., 9.)
                || line(7., 3., 7., 6.)
                || line(17., 3., 17., 6.)
        }
        "search" => ring(10., 10., 7.) || line(15., 15., 21., 21.),
        "add" => line(4., 12., 20., 12.) || line(12., 4., 12., 20.),
        "more" => [5., 12., 19.].iter().any(|&cx| ring(cx, 12., 0.85)),
        "handle" => [9., 15.]
            .iter()
            .any(|&cx| [5., 12., 19.].iter().any(|&cy| ring(cx, cy, 0.72))),
        "star" => path(&[
            (12, 2),
            (15, 9),
            (22, 9),
            (17, 14),
            (18, 22),
            (12, 18),
            (6, 22),
            (7, 14),
            (2, 9),
            (9, 9),
            (12, 2),
        ]),
        "compose" => {
            path(&[(13, 4), (4, 4), (4, 20), (20, 20), (20, 12)])
                || path(&[(10, 11), (18, 3), (21, 6), (13, 14), (9, 15), (10, 11)])
        }
        "tray" => {
            rect(3., 3., 18., 18., 2.)
                || path(&[(7, 21), (21, 21), (21, 7)])
                || line(7., 8., 14., 8.)
                || line(7., 12., 12., 12.)
        }
        "book" => rect(4., 3., 20., 21., 2.) || line(8., 3., 8., 21.) || line(11., 8., 16., 8.),
        "trash" => {
            path(&[(5, 7), (6, 21), (18, 21), (19, 7)])
                || line(3., 6., 21., 6.)
                || path(&[(9, 5), (9, 3), (15, 3), (15, 5)])
                || line(10., 10., 10., 17.)
                || line(14., 10., 14., 17.)
        }
        "table" => {
            rect(2., 4., 22., 20., 2.)
                || line(2., 10., 22., 10.)
                || line(9., 4., 9., 20.)
                || line(2., 15., 22., 15.)
        }
        "board" => rect(3., 4., 21., 20., 2.) || line(9., 4., 9., 20.) || line(15., 4., 15., 20.),
        "audio" => [5., 9., 13., 17., 21.]
            .iter()
            .zip([3., 7., 10., 6., 3.])
            .any(|(&cx, a)| line(cx, 12. - a, cx, 12. + a)),
        "box" => rect(3., 3., 21., 21., 3.),
        "tick" => path(&[(5, 12), (10, 17), (19, 7)]),
        "fold" => path(&[(11, 6), (5, 12), (11, 18)]) || path(&[(19, 6), (13, 12), (19, 18)]),
        "dashboard" => path(&[
            (3, 10),
            (12, 3),
            (21, 10),
            (21, 20),
            (20, 21),
            (15, 21),
            (15, 14),
            (9, 14),
            (9, 21),
            (4, 21),
            (3, 20),
            (3, 10),
        ]),
        "home" => {
            rect(3., 5., 21., 21., 3.)
                || path(&[(7, 3), (7, 7)])
                || path(&[(17, 3), (17, 7)])
                || path(&[(3, 10), (21, 10)])
                || path(&[(7, 15), (11, 15)])
        }
        "rec" | "mute" => {
            rect(9., 2., 15., 15., 3.)
                || (y >= 12. && ring(12., 12., 7.))
                || path(&[(12, 19), (12, 22)])
                || (name == "mute" && path(&[(2, 2), (22, 22)]))
        }
        "edit" => {
            ring(6., 6., 3.)
                || ring(6., 18., 3.)
                || path(&[(8, 8), (21, 20)])
                || path(&[(8, 16), (21, 4)])
        }
        "tasks" => rect(3., 3., 21., 21., 4.) || path(&[(7, 12), (11, 16), (17, 9)]),
        "memory" => {
            path(&[
                (10, 4),
                (12, 10),
                (18, 13),
                (12, 15),
                (10, 21),
                (8, 15),
                (2, 13),
                (8, 10),
                (10, 4),
            ]) || line(19., 2., 19., 8.)
                || line(16., 5., 22., 5.)
        }
        "export" => {
            path(&[(3, 15), (3, 20), (4, 21), (20, 21), (21, 20), (21, 15)])
                || line(12., 3., 12., 15.)
                || path(&[(7, 10), (12, 15), (17, 10)])
        }
        "prefs" => {
            ring(8., 7., 3.)
                || ring(16., 17., 3.)
                || line(2., 7., 5., 7.)
                || line(11., 7., 22., 7.)
                || line(2., 17., 13., 17.)
                || line(19., 17., 22., 17.)
        }
        "mini" => rect(2., 4., 22., 20., 3.) || rect(11., 11., 19., 17., 1.),
        "open" => rect(3., 3., 21., 21., 3.) || line(3., 9., 21., 9.) || line(9., 9., 9., 21.),
        "exit" => line(5., 5., 19., 19.) || line(5., 19., 19., 5.),
        "up" => path(&[(5, 15), (12, 8), (19, 15)]),
        "down" => path(&[(5, 9), (12, 16), (19, 9)]),
        "speaker" | "silence" => {
            path(&[(3, 9), (7, 9), (12, 5), (12, 19), (7, 15), (3, 15), (3, 9)])
                || if name == "silence" {
                    line(16., 10., 21., 15.) || line(16., 15., 21., 10.)
                } else {
                    path(&[(16, 9), (17, 12), (16, 15)])
                        || path(&[(19, 6), (21, 9), (22, 12), (21, 15), (19, 18)])
                }
        }
        "pause" => line(8., 5., 8., 19.) || line(16., 5., 16., 19.),
        "play" => path(&[(6, 4), (19, 12), (6, 20), (6, 4)]),
        "clock" => ring(12., 12., 9.) || path(&[(12, 7), (12, 12), (16, 14)]),
        "file" => {
            path(&[(5, 2), (14, 2), (20, 8), (20, 22), (5, 22), (5, 2)])
                || path(&[(14, 2), (14, 8), (20, 8)])
                || line(9., 13., 16., 13.)
                || line(9., 17., 14., 17.)
        }
        "monitor" => {
            rect(2., 4., 22., 17., 2.) || line(12., 17., 12., 21.) || line(8., 21., 16., 21.)
        }
        "camera" => {
            path(&[
                (2, 8),
                (7, 8),
                (9, 5),
                (15, 5),
                (17, 8),
                (22, 8),
                (22, 20),
                (2, 20),
                (2, 8),
            ]) || ring(12., 13., 3.5)
        }
        "expand" => path(&[(9, 5), (16, 12), (9, 19)]),
        _ => path(&[(15, 5), (8, 12), (15, 19)]),
    }
}
fn raster(name: &str, d: i32) -> Vec<u8> {
    (0..d * d)
        .map(|i| {
            let mut coverage = 0;
            for row in 0..5 {
                for col in 0..5 {
                    let v =
                        |n: i32, sub: i32| (n as f32 + (sub as f32 + 0.5) / 5.) * 24. / d as f32;
                    coverage += u32::from(sample(name, v(i % d, col), v(i / d, row)));
                }
            }
            (coverage * 255 / 25) as u8
        })
        .collect()
}
impl Canvas {
    pub fn symbol(&mut self, name: &'static str, center: [i32; 2], size: i32, color: u32) {
        let c = theme::text(color, self.dark);
        let d = self.px(size);
        let x = self.px(center[0]) - d / 2;
        let y = self.px(center[1]) - d / 2;
        if x < 0 || y < self.clip.0 || x + d > self.sw || y + d > self.clip.1 {
            return;
        }
        if self.dirty {
            unsafe {
                GdiFlush();
            }
            self.dirty = false
        }
        ICONS.with_borrow_mut(|cache| {
            let pixels = cache.entry((name, d)).or_insert_with(|| raster(name, d));
            for (idx, &a) in pixels.iter().enumerate() {
                if a == 0 {
                    continue;
                }
                let i = idx as i32;
                // The icon bounds above lie inside the top-down bitmap.
                let p = unsafe { &mut *self.ptr.add(((y + i / d) * self.sw + x + i % d) as usize) };
                let a = u32::from(a);
                let mix =
                    |s: u32| ((((c >> s) & 255) * a + ((*p >> s) & 255) * (255 - a)) / 255) << s;
                *p = mix(0) | mix(8) | mix(16);
            }
        });
    }
}
