import { useGSAP } from '@gsap/react';
import gsap from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';
import { AnimatePresence, motion, useInView, useReducedMotion } from 'motion/react';
import { useEffect, useRef, useState, type MouseEvent, type ReactNode } from 'react';
import { CHAT, FEATURES, LANGS, ORDERS, STEPS, downloads, type Lang } from './data';
import { Icon, ORDER_ICON } from './icons';

gsap.registerPlugin(ScrollTrigger);
const ease = [0.2, 0.8, 0.2, 1] as const;

export function Reveal({ children, delay = 0, className }: { children: ReactNode; delay?: number; className?: string }) {
  return (
    <motion.div className={className} initial={{ opacity: 0, y: 24 }} whileInView={{ opacity: 1, y: 0 }}
      viewport={{ once: true, margin: '-10% 0px' }} transition={{ duration: 0.7, delay, ease }}>
      {children}
    </motion.div>
  );
}

function Heading({ eyebrow, title, text }: { eyebrow: string; title: ReactNode; text?: string }) {
  return (
    <Reveal className="heading">
      <span className="eyebrow">{eyebrow}</span>
      <h2>{title}</h2>
      {text && <p>{text}</p>}
    </Reveal>
  );
}

const FEATURE_ICON: Record<string, string> = { capture: 'mic', whisper: 'wave', langs: 'globe', brief: 'tasks', assistant: 'chat', private: 'lock' };

/** A card lit where the pointer is. */
function Spot({ children, className }: { children: ReactNode; className?: string }) {
  const move = (e: MouseEvent<HTMLElement>) => {
    const r = e.currentTarget.getBoundingClientRect();
    e.currentTarget.style.setProperty('--x', `${e.clientX - r.left}px`);
    e.currentTarget.style.setProperty('--y', `${e.clientY - r.top}px`);
  };
  return <article className={`spot ${className ?? ''}`} onMouseMove={move}>{children}</article>;
}

export function Features() {
  return (
    <section className="section" id="fonctions">
      <div className="wrap">
        <Heading eyebrow="Fonctions" title={<>Tout ce qu’une réunion laisse,<br />sans rien laisser filer.</>} />
        <div className="bento">
          {FEATURES.map((f, i) => (
            <Reveal key={f.k} delay={(i % 3) * 0.06} className={'wide' in f && f.wide ? 'span2' : ''}>
              <Spot className={`feat feat-${f.k}`}>
                <span className={`f-icon ${f.k === 'langs' || f.k === 'assistant' ? 'voice' : ''}`}><Icon name={FEATURE_ICON[f.k]} /></span>
                <h3>{f.title}</h3>
                <p>{f.text}</p>
                {f.k === 'capture' && <div className="mini-wave" aria-hidden="true">{Array.from({ length: 48 }, (_, j) => <i key={j} style={{ height: `${18 + Math.abs(Math.sin(j * 0.55)) * 62}%` }} />)}</div>}
                {f.k === 'brief' && (
                  <ul className="mini-todo">
                    <li><span className="box" />Envoyer le devis au client<em>Karim · vendredi</em></li>
                    <li><span className="box on"><Icon name="check" /></span>Valider le budget<em>Nadia · fait</em></li>
                  </ul>
                )}
              </Spot>
            </Reveal>
          ))}
        </div>
      </div>
    </section>
  );
}

/** Four steps; the line fills as the page scrolls (GSAP ScrollTrigger). */
export function Steps() {
  const root = useRef<HTMLElement>(null);
  useGSAP(() => {
    const mm = gsap.matchMedia();
    mm.add('(prefers-reduced-motion: no-preference)', () => {
      gsap.fromTo('.steps-fill', { scaleX: 0 }, {
        scaleX: 1, ease: 'none',
        scrollTrigger: { trigger: '.steps', start: 'top 75%', end: 'bottom 45%', scrub: 0.6 },
      });
      gsap.utils.toArray<HTMLElement>('.step').forEach((el, i) => {
        gsap.fromTo(el, { opacity: 0.25, y: 30 }, {
          opacity: 1, y: 0, ease: 'power2.out',
          scrollTrigger: { trigger: '.steps', start: `top+=${i * 60} 72%`, end: `top+=${i * 60 + 160} 55%`, scrub: 0.5 },
        });
      });
    });
    return () => mm.revert();
  }, { scope: root });
  return (
    <section className="section" id="fonctionnement" ref={root}>
      <div className="wrap">
        <Heading eyebrow="Comment ça marche" title="De la voix au compte rendu, en quatre temps." />
        <div className="steps">
          <div className="steps-line" aria-hidden="true"><div className="steps-fill" /></div>
          {STEPS.map(([t, d], i) => (
            <div className="step" key={t}>
              <span className="n">0{i + 1}</span>
              <h3>{t}</h3>
              <p>{d}</p>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}

export function Voice() {
  const [lang, setLang] = useState<Lang>('fr');
  const L = LANGS[lang];
  return (
    <section className="section" id="voix">
      <div className="wrap">
        <Heading eyebrow="Commandes vocales" title={<>Parle-lui <span className="aurora-text">comme tu parles.</span></>}
          text="Après « Appel Studio », le Studio comprend ces ordres. Sur le PC, le français et l’anglais répondent tout de suite ; l’arabe et la darija passent par Whisper en quelques secondes." />
        <Reveal>
          <div className="tabs" role="tablist" aria-label="Langue">
            {(Object.keys(LANGS) as Lang[]).map((k) => (
              <button key={k} role="tab" aria-selected={lang === k} onClick={() => setLang(k)}>
                {lang === k && <motion.span layoutId="tab" className="tab-on" transition={{ type: 'spring', stiffness: 420, damping: 34 }} />}
                <span>{LANGS[k].name}</span>
              </button>
            ))}
          </div>
          <AnimatePresence mode="wait">
            <motion.ul key={lang} className="orders" dir={L.dir} initial={{ opacity: 0, y: 10 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: -10 }} transition={{ duration: 0.3 }}>
              {ORDERS.map(([k, what], i) => (
                <motion.li key={k} initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: i * 0.035 }}>
                  <span className="o-icon"><Icon name={ORDER_ICON[k]} /></span>
                  <span className="o-say"><b>{L.wake}{L.dir === 'rtl' ? '،' : ','}</b> {L.cmds[k]}{L.latin?.[k] && <small dir="ltr">{L.latin[k]}</small>}</span>
                  <span className="o-do" dir="ltr">{what}</span>
                </motion.li>
              ))}
            </motion.ul>
          </AnimatePresence>
        </Reveal>
      </div>
    </section>
  );
}

/** The phone assistant: the lines arrive one by one when the section shows. */
export function Assistant() {
  const ref = useRef<HTMLDivElement>(null);
  const inView = useInView(ref, { once: true, margin: '-20% 0px' });
  const calm = useReducedMotion();
  const [shown, setShown] = useState(calm ? CHAT.length : 0);
  useEffect(() => {
    if (!inView || shown >= CHAT.length) return;
    const t = setTimeout(() => setShown((n) => n + 1), shown === 0 ? 200 : 900);
    return () => clearTimeout(t);
  }, [inView, shown]);
  return (
    <section className="section" id="assistant">
      <div className="wrap split">
        <div>
          <Heading eyebrow="Assistant" title={<>Il écoute, il comprend,<br /><span className="aurora-text">il agit.</span></>}
            text="Sur le téléphone, parle ou écris à Appel Studio : il lance la réunion, crée notes et tâches avec leur échéance, te dit ce qui reste à faire et résume la dernière réunion. Il répond à voix haute, en mains libres si tu veux." />
          <Reveal delay={0.1}>
            <ul className="ticks">
              <li><Icon name="check" />Whisper sur le téléphone : rien ne part sur Internet</li>
              <li><Icon name="check" />« demain », « vendredi », « غدا » deviennent une échéance</li>
              <li><Icon name="check" />Réponses dans la langue de la question</li>
            </ul>
          </Reveal>
        </div>
        <div className="phone" ref={ref}>
          <div className="phone-top"><span className="pill" /></div>
          <div className="chat">
            <AnimatePresence>
              {CHAT.slice(0, shown).map(([mine, text], i) => (
                <motion.p key={i} className={mine ? 'me' : 'it'} dir="auto"
                  initial={{ opacity: 0, y: 14, scale: 0.96 }} animate={{ opacity: 1, y: 0, scale: 1 }} transition={{ type: 'spring', stiffness: 360, damping: 28 }}>
                  {text}
                </motion.p>
              ))}
            </AnimatePresence>
          </div>
          <div className="composer"><span>Écris à Appel Studio</span><span className="mic"><Icon name="mic" /></span></div>
        </div>
      </div>
    </section>
  );
}

export function Preview() {
  const [h, setH] = useState(900);
  useEffect(() => {
    const on = (e: MessageEvent) => {
      const v = (e.data as { apercu?: number } | null)?.apercu;
      if (typeof v === 'number' && v > 200) setH(v);
    };
    addEventListener('message', on);
    return () => removeEventListener('message', on);
  }, []);
  return (
    <section className="section preview" id="apercu">
      <div className="wrap">
        <Heading eyebrow="Aperçu interactif" title="Essaie le Studio avant de l’installer."
          text="Lance une capture, mets-la en pause, ouvre le compte rendu, simule une commande vocale. Ordinateur ou téléphone, clair ou sombre." />
        <Reveal>
          <div className="frame">
            <iframe title="Aperçu interactif d’Appel Studio" src="./apercu/" style={{ height: h }} loading="lazy" />
          </div>
        </Reveal>
      </div>
    </section>
  );
}

export function Downloads() {
  const files = downloads();
  const card = (key: string, icon: string, name: string, needs: string, label: string) => {
    const f = files[key];
    const href = f ? (f.url ?? `./downloads/${f.file}`) : undefined;
    return (
      <Reveal key={key} className="dl">
        <div className="dl-card">
          <span className="f-icon"><Icon name={icon} /></span>
          <h3>{name}</h3>
          <p>{needs}</p>
          {f && <p className="meta">Version {f.version} · {f.size}<br /><code title="SHA-256">{f.sha256.slice(0, 16)}…</code></p>}
          {href
            ? <a className="btn primary" href={href} download><Icon name="download" />{label}</a>
            : <span className="btn ghost disabled">Bientôt disponible</span>}
        </div>
      </Reveal>
    );
  };
  return (
    <section className="section downloads" id="telecharger">
      <div className="wrap">
        <Heading eyebrow="Télécharger" title="Gratuit, sans compte. Chaque appareil fonctionne seul." />
        <div className="dl-grid">
          {card('windows', 'pc', 'Windows', 'Windows 10 ou 11, 64 bits. Moteurs de transcription installés depuis les Réglages.', 'Installer pour Windows')}
          {card('android', 'phone', 'Android', 'Android 8 ou plus récent. Autorise l’installation depuis cette source, puis ouvre l’APK.', 'Télécharger l’APK')}
          <Reveal className="dl">
            <div className="dl-card">
              <span className="f-icon"><Icon name="phone" /></span>
              <h3>iPhone</h3>
              <p>iOS 15.6 ou plus récent. L’app se compile sur un Mac (Xcode) et s’installe par TestFlight. Pas encore sur l’App Store.</p>
              <span className="btn ghost disabled">Bientôt sur l’App Store</span>
            </div>
          </Reveal>
        </div>
      </div>
    </section>
  );
}
