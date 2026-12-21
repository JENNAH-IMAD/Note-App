use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

pub const CLIPS: &[(&str, &[u8])] = &[
    (
        "01-bouton",
        include_bytes!("../../mobile/sounds/01-bouton.wav"),
    ),
    (
        "02-interrupteur-actif",
        include_bytes!("../../mobile/sounds/02-interrupteur-actif.wav"),
    ),
    (
        "03-interrupteur-inactif",
        include_bytes!("../../mobile/sounds/03-interrupteur-inactif.wav"),
    ),
    (
        "04-reunion-demarrer",
        include_bytes!("../../mobile/sounds/04-reunion-demarrer.wav"),
    ),
    (
        "05-reunion-arreter",
        include_bytes!("../../mobile/sounds/05-reunion-arreter.wav"),
    ),
    (
        "06-reunion-pause",
        include_bytes!("../../mobile/sounds/06-reunion-pause.wav"),
    ),
    (
        "07-reunion-reprendre",
        include_bytes!("../../mobile/sounds/07-reunion-reprendre.wav"),
    ),
    (
        "08-reunion-repere",
        include_bytes!("../../mobile/sounds/08-reunion-repere.wav"),
    ),
    (
        "09-note-ajouter",
        include_bytes!("../../mobile/sounds/09-note-ajouter.wav"),
    ),
    (
        "10-note-modifier",
        include_bytes!("../../mobile/sounds/10-note-modifier.wav"),
    ),
    (
        "11-note-supprimer",
        include_bytes!("../../mobile/sounds/11-note-supprimer.wav"),
    ),
    (
        "12-note-restaurer",
        include_bytes!("../../mobile/sounds/12-note-restaurer.wav"),
    ),
    (
        "13-tache-terminee",
        include_bytes!("../../mobile/sounds/13-tache-terminee.wav"),
    ),
    (
        "14-transcription-prete",
        include_bytes!("../../mobile/sounds/14-transcription-prete.wav"),
    ),
    (
        "15-notification",
        include_bytes!("../../mobile/sounds/15-notification.wav"),
    ),
    (
        "16-alerte",
        include_bytes!("../../mobile/sounds/16-alerte.wav"),
    ),
    (
        "17-erreur",
        include_bytes!("../../mobile/sounds/17-erreur.wav"),
    ),
    (
        "18-rappel",
        include_bytes!("../../mobile/sounds/18-rappel.wav"),
    ),
    (
        "19-micro-coupe",
        include_bytes!("../../mobile/sounds/19-micro-coupe.wav"),
    ),
    (
        "20-micro-actif",
        include_bytes!("../../mobile/sounds/20-micro-actif.wav"),
    ),
    (
        "21-capture-ecran",
        include_bytes!("../../mobile/sounds/21-capture-ecran.wav"),
    ),
    (
        "22-capture-supprimee",
        include_bytes!("../../mobile/sounds/22-capture-supprimee.wav"),
    ),
];

pub fn play(id: &str, wait: bool) {
    if cfg!(test) {
        return;
    }
    if let Some((_, bytes)) = CLIPS.iter().find(|(name, _)| *name == id) {
        // The bytes are embedded and stay alive across asynchronous playback.
        unsafe {
            PlaySoundW(
                bytes.as_ptr().cast(),
                std::ptr::null_mut(),
                SND_MEMORY | SND_NODEFAULT | if wait { 0 } else { SND_ASYNC },
            );
        }
    }
}
