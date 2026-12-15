use super::*;
pub(super) fn observe(
    ctrl: &capture::Control,
    p: &Prefs,
    path: &Path,
    tx: &Sender<Event>,
    stop: &AtomicBool,
) {
    let mut last = 0;
    let mut previous = None;
    let mut window = 0;
    while !stop.load(Relaxed) && !ctrl.stop.load(Relaxed) {
        thread::sleep(std::time::Duration::from_millis(160));
        let time = ctrl.position.load(Relaxed);
        if time == 0 || ctrl.paused.load(Relaxed) || stop.load(Relaxed) || ctrl.stop.load(Relaxed) {
            continue;
        }
        let manual = ctrl.photo.swap(false, Relaxed);
        let current = unsafe { GetForegroundWindow() } as usize;
        let auto = match p.snapshots {
            1 => time >= last + p.interval * 1000,
            2 => time >= last + 3000,
            3 => current != window && time >= last + 2000,
            _ => false,
        };
        if !manual && !auto {
            continue;
        }
        last = time;
        window = current;
        let file = path.with_extension(format!("{time}.png"));
        match capture::observe(
            &file,
            if manual { None } else { previous },
            if p.snapshots == 2 { p.distance } else { 0 },
            &p.exclusions,
        ) {
            Ok(Some(image)) => {
                let key = image.key;
                previous = Some(key);
                let _ = tx.send(Event::Image(Evidence {
                    id: uid(),
                    start: time,
                    kind: "capture".into(),
                    caption: if manual { "Manuelle" } else { "Automatique" }.into(),
                    text: image.text,
                    thumbnail: image.pixels,
                    fingerprint: format!("{key:x}"),
                    file: Some(file),
                    ..Default::default()
                }));
            }
            Ok(None) if manual => note(tx, "Capture ignorée · fenêtre exclue"),
            Err(_) => note(tx, "Capture PNG indisponible"),
            _ => {}
        }
    }
}
