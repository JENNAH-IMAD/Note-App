//! The Assistant page: a conversation, like a chat app, with the local model.
use super::*;

/// Ideas shown on an empty conversation, in the four languages of the Studio.
pub(crate) const SUGGESTIONS: [&str; 4] = [
    "Résume ma dernière réunion et dis-moi ce qui reste à faire",
    "Ajoute une tâche : envoyer le devis à Karim vendredi",
    "Aide-moi à préparer l’ordre du jour de la réunion de lundi",
    "شنو هوما المهام ديالي اللي باقيين؟",
];

/// Height of the message bar at the bottom of the page.
pub(crate) const COMPOSER: i32 = 96;

impl Studio {
    pub(super) fn chat(&mut self, c: &mut Canvas, x: i32, mut y: i32, size: i32) -> i32 {
        let width = size.min(820);
        let x = x + (size - width) / 2;
        if self.talk.turns.is_empty() && !self.talk.busy {
            return self.chat_welcome(c, x, y, width);
        }
        let turns = self.talk.turns.clone();
        let last = turns.len().saturating_sub(1);
        for (i, turn) in turns.iter().enumerate() {
            if turn.role == "user" {
                y = user_bubble(c, x, y, width, &turn.text) + 18;
            } else {
                y = self.answer_block(c, x, y, width, &turn.text, (i == last).then_some(i)) + 22;
            }
        }
        if self.talk.busy {
            let live = crate::services::chat::visible(&self.talk.live);
            let text = if live.is_empty() {
                "Je réfléchis…".to_owned()
            } else {
                format!("{live} ▍")
            };
            y = self.answer_block(c, x, y, width, &text, None) + 22;
        }
        if !self.talk.error.is_empty() {
            c.round(x, y, width, 4, 2, 0xffddd6);
            y += 12;
            y += c.wrap(x, y, width, &self.talk.error, 14, RED) + 16;
        }
        y
    }

    fn chat_welcome(&mut self, c: &mut Canvas, x: i32, mut y: i32, width: i32) -> i32 {
        y += 18;
        let cx = x + width / 2;
        c.glow([x, y - 40, width, 240], cx, y + 40, 220, 0.35, PAPER);
        c.aurora_round(cx - 32, y, 64, 64, 32);
        c.symbol("spark", [cx, y + 32], 28, WHITE);
        y += 88;
        c.mid(
            [x, y, width, 40],
            "Comment puis-je t’aider ?",
            28,
            true,
            INK,
        );
        y += 44;
        c.mid(
            [x, y, width, 24],
            "Pose une question, demande un texte, ou dis ce qu’il faut faire. Écris ou parle, en darija, français, anglais ou arabe.",
            14,
            false,
            DIM,
        );
        y += 46;
        let gap = 12;
        let card = (width - gap) / 2;
        for (i, idea) in SUGGESTIONS.iter().enumerate() {
            let cx = x + (i as i32 % 2) * (card + gap);
            let cy = y + (i as i32 / 2) * 78;
            let hot = c.hit(&format!("chat-suggest:{i}"), [cx, cy, card, 66]);
            c.round(cx, cy, card, 66, 16, if hot { FAINT } else { SOFT });
            c.symbol(
                if i == 1 {
                    "tasks"
                } else if i == 2 {
                    "pen"
                } else {
                    "spark"
                },
                [cx + 26, cy + 33],
                18,
                PINE,
            );
            c.wrap(cx + 48, cy + 12, card - 62, idea, 14, INK);
        }
        y += 2 * 78 + 18;
        c.mid(
            [x, y, width, 22],
            "Modèle qwen3:8b sur ce PC · gratuit, hors ligne, rien ne quitte ton ordinateur",
            12,
            false,
            DIM,
        );
        y + 30
    }

    /// The assistant's text, its mark, and tools under the last answer.
    fn answer_block(
        &mut self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        width: i32,
        text: &str,
        tools: Option<usize>,
    ) -> i32 {
        c.aurora_round(x, y + 2, 26, 26, 13);
        c.symbol("spark", [x + 13, y + 15], 14, WHITE);
        let h = c.wrap(x + 40, y + 4, width - 40, text, 15, INK);
        let mut bottom = y + 4 + h;
        if let Some(i) = tools {
            bottom += 6;
            c.tool(&format!("chat-copy:{i}"), "copy", x + 34, bottom, DIM);
            c.tool(&format!("chat-say:{i}"), "speaker", x + 66, bottom, DIM);
            bottom += 30;
        }
        bottom.max(y + 30)
    }

    /// The bar to write or speak, fixed under the conversation.
    pub(super) fn chat_composer(&mut self, c: &mut Canvas, x: i32, y: i32, size: i32) {
        let width = size.min(820);
        let x = x + (size - width) / 2;
        let listening = self.talk.mic.is_some();
        let top = y + 6;
        c.round(x - 1, top - 1, width + 2, 58, 29, FAINT);
        c.round(x, top, width, 56, 28, WHITE);
        if listening {
            c.aurora_round(x + 20, top + 26, width - 160, 4, 2);
            c.txt(
                x + 24,
                top + 4,
                width - 170,
                "Je t’écoute… parle, puis fais une pause",
                15,
                false,
                DIM,
            );
        } else if self.talk.hearing {
            c.txt(
                x + 24,
                top + 16,
                width - 170,
                "Whisper lit ce que tu as dit…",
                15,
                false,
                DIM,
            );
        } else {
            let draft = self.talk.draft.clone();
            let empty = draft.is_empty();
            c.txt(
                x + 24,
                top + 16,
                width - 170,
                if empty {
                    "Écris à Appel Studio…"
                } else {
                    &draft
                },
                16,
                false,
                if empty { DIM } else { INK },
            );
            c.hit("chat", [x + 20, top + 10, width - 160, 36]);
        }
        // Microphone, then send (or stop while the model writes).
        let mic = [x + width - 108, top + 8, 40, 40];
        let hot = c.hit("chat-mic", mic);
        c.round(
            mic[0],
            mic[1],
            40,
            40,
            20,
            if listening {
                RED
            } else if hot {
                FAINT
            } else {
                SOFT
            },
        );
        c.symbol(
            if listening { "stop" } else { "mic" },
            [mic[0] + 20, mic[1] + 20],
            18,
            if listening { WHITE } else { INK },
        );
        let send = [x + width - 60, top + 8, 40, 40];
        let (id, icon) = if self.talk.busy {
            ("chat-stop", "stop")
        } else {
            ("chat-send", "send")
        };
        let hot = c.hit(id, send);
        let ready = self.talk.busy || !self.talk.draft.trim().is_empty();
        c.round(
            send[0],
            send[1],
            40,
            40,
            20,
            if ready {
                if hot {
                    0x3a3a3c
                } else {
                    INK
                }
            } else {
                FAINT
            },
        );
        c.symbol(icon, [send[0] + 20, send[1] + 20], 18, WHITE);
        // Under the bar: reading aloud and a new conversation.
        let line = top + 62;
        let spoken = self.talk.speak;
        c.tool(
            "chat-speak",
            "speaker",
            x + 8,
            line,
            if spoken { PINE } else { DIM },
        );
        c.txt(
            x + 42,
            line + 4,
            220,
            if spoken {
                "Réponses lues à voix haute"
            } else {
                "Lecture à voix haute coupée"
            },
            12,
            false,
            DIM,
        );
        if !self.talk.turns.is_empty() {
            c.button(
                "chat-new",
                [x + width - 190, line, 190, 28],
                "Nouvelle conversation",
                2,
            );
        }
    }
}

fn user_bubble(c: &mut Canvas, x: i32, y: i32, width: i32, text: &str) -> i32 {
    let max = width * 3 / 4;
    let one = c.width_of(text, 15, false);
    let inner = (one + 2).min(max - 32);
    let h = c.measure(inner, text, 15);
    let w = inner + 32;
    let left = x + width - w;
    c.round(left, y, w, h + 22, 20, SOFT);
    c.wrap(left + 16, y + 11, inner, text, 15, INK);
    y + h + 22
}
