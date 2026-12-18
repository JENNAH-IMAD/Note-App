import { AnimatePresence, motion } from 'motion/react';
import { useState } from 'react';
import { Reveal } from './Sections';
import { Icon } from './icons';

const ease = [0.2, 0.8, 0.2, 1] as const;

/** Measured on the development PC: one public 3 s darija clip, model loading included. */
const ENGINES = [
  { name: 'fihrIA ASR 1.7B', where: 'Windows · optionnel', role: 'Retranscription darija et Mix Maroc', out: 'تلفون ديالي طاح وتهرس ليه l’écran', s: 19, best: true },
  { name: 'Whisper Large V3', where: 'Windows · par défaut', role: 'Direct et 99 langues', out: 'تليفون ديالي طاح وتهرس لي الإلكرون', s: 25 },
  { name: 'MoulSot v0.3', where: 'Windows · optionnel', role: 'Retranscription darija', out: 'تيليفون ديالي طاح وتهرس ليه ليكرون', s: 42 },
  { name: 'WhisperX', where: 'Windows · optionnel', role: 'Horodatage mot par mot', out: 'تليفون ديالي تاحو تحرسلي لك خو', s: 50 },
];

export function Engines() {
  const max = Math.max(...ENGINES.map((e) => e.s));
  return (
    <section className="section" id="moteurs">
      <div className="wrap">
        <Reveal className="heading">
          <span className="eyebrow">Moteurs de transcription</span>
          <h2>Le bon modèle pour chaque phrase.</h2>
          <p>Whisper comprend 99 langues. Pour la darija, deux modèles spécialisés prennent le relais sur le PC. Essai sur le même extrait public : « mon téléphone est tombé et son écran s’est cassé ».</p>
        </Reveal>
        <div className="eng-grid">
          {ENGINES.map((e, i) => (
            <Reveal key={e.name} delay={i * 0.06}>
              <article className={`eng ${e.best ? 'eng-best' : ''}`}>
                <header>
                  <h3>{e.name}</h3>
                  {e.best && <span className="eng-tag">Recommandé darija</span>}
                </header>
                <p className="eng-where">{e.where} · {e.role}</p>
                <p className="eng-out" dir="rtl" lang="ary">{e.out}</p>
                <div className="eng-bar" aria-label={`${e.s} secondes`}>
                  <motion.i initial={{ scaleX: 0 }} whileInView={{ scaleX: e.s / max }} viewport={{ once: true }}
                    transition={{ duration: 1, delay: 0.2 + i * 0.08, ease }} />
                  <span>{e.s} s</span>
                </div>
              </article>
            </Reveal>
          ))}
        </div>
        <p className="eng-note"><Icon name="phone" />Sur le téléphone : Whisper Base, Small ou Large V3 Turbo, au choix. Un seul extrait ne mesure pas un taux d’erreur : c’est une indication.</p>
      </div>
    </section>
  );
}

const FAQ = [
  ['Mes réunions sont-elles envoyées sur Internet ?', 'Non. La capture, la transcription, les comptes rendus et la recherche tournent sur l’appareil. Internet sert uniquement à télécharger les modèles, une seule fois.'],
  ['Le téléphone et le PC sont-ils synchronisés ?', 'Non, et c’est voulu. Chaque appareil garde sa propre bibliothèque et transcrit seul. Aucune donnée ne passe de l’un à l’autre.'],
  ['Quelles langues sont comprises ?', '99 langues avec Whisper, y compris les conversations qui mélangent darija, français et anglais (mode Mix Maroc). Sur le PC, fihrIA et MoulSot améliorent la darija.'],
  ['De quoi a besoin le PC ?', 'Windows 10 ou 11 en 64 bits et environ 20 Go pour les modèles. Une carte graphique NVIDIA accélère les moteurs darija ; sans elle, le processeur prend le relais, plus lentement.'],
  ['Est-ce gratuit ?', 'Oui. Pas de compte, pas d’abonnement, pas de clé API.'],
  ['Et sur iPhone ?', 'L’application se compile avec Xcode sur un Mac (iOS 15.6 ou plus récent). Elle n’est pas encore sur l’App Store, et iOS ne permet pas d’enregistrer l’écran depuis l’app.'],
  ['Faut-il prévenir les participants ?', 'Oui. Le Studio le rappelle avant chaque capture : obtiens l’accord de chaque personne avant d’enregistrer.'],
];

export function Faq() {
  const [open, setOpen] = useState(0);
  return (
    <section className="section" id="faq">
      <div className="wrap faq">
        <Reveal className="heading">
          <span className="eyebrow">Questions fréquentes</span>
          <h2>Ce qu’on nous demande.</h2>
        </Reveal>
        <ul className="faq-list">
          {FAQ.map(([q, a], i) => (
            <li key={q} className={open === i ? 'on' : ''}>
              <button aria-expanded={open === i} onClick={() => setOpen(open === i ? -1 : i)}>
                {q}
                <span className="faq-x" aria-hidden="true" />
              </button>
              <AnimatePresence initial={false}>
                {open === i && (
                  <motion.div initial={{ height: 0, opacity: 0 }} animate={{ height: 'auto', opacity: 1 }} exit={{ height: 0, opacity: 0 }}
                    transition={{ duration: 0.35, ease }} style={{ overflow: 'hidden' }}>
                    <p>{a}</p>
                  </motion.div>
                )}
              </AnimatePresence>
            </li>
          ))}
        </ul>
      </div>
    </section>
  );
}
