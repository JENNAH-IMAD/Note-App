use super::*;
use crate::media::player::Control;
impl Studio {
    pub(crate) fn update_deck(&mut self) {
        if self.main.is_null() || cfg!(test) {
            return;
        }
        let visible = self.page == Page::Home
            && self.tab == 1
            && !self.busy
            && unsafe { IsWindowVisible(self.main) != 0 };
        let meeting = self.store.meetings.get(self.index).filter(|_| visible);
        let fast = self.deck.state.playing && self.deck.state.video;
        let opened = self.deck.load(
            meeting.and_then(|m| m.media.as_deref()),
            meeting.map_or(0, |m| m.duration_ms),
            self.ff.as_deref(),
        );
        if self.deck.poll() || opened {
            host::redraw(self.main);
        }
        let now = self.deck.state.playing && self.deck.state.video;
        if now != fast || opened {
            unsafe {
                if now {
                    SetTimer(self.main, 2, 55, None);
                } else {
                    KillTimer(self.main, 2);
                }
            }
        }
    }
    pub(super) fn deck_command(&mut self, command: &str) -> Result<()> {
        self.update_deck();
        let state = &self.deck.state;
        ensure!(
            !state.error,
            "Lecture intégrée indisponible. Choisis Ouvrir pour utiliser le lecteur Windows."
        );
        let action = match command {
            "large" => {
                self.deck.large = !self.deck.large;
                self.deck.followed = None;
                return Ok(());
            }
            "toggle" | "screen" => Control::Toggle,
            "mute" => Control::Mute,
            "back" => Control::Seek(state.ms.saturating_sub(10000), state.playing),
            "forward" => Control::Seek(state.ms + 10000, state.playing),
            "seek" => {
                let r = self
                    .hits
                    .iter()
                    .find(|hit| hit.id == "deck:seek")
                    .context("Barre de lecture absente")?
                    .r;
                let ratio = ((self.seek_x - r[0]) as f64 / r[2].max(1) as f64).clamp(0., 1.);
                Control::Seek((state.duration as f64 * ratio) as u64, state.playing)
            }
            time => Control::Seek(time.parse()?, true),
        };
        self.deck.command(action);
        Ok(())
    }
}
