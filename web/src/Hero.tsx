import { useGSAP } from '@gsap/react';
import gsap from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';
import { AnimatePresence, motion, useReducedMotion } from 'motion/react';
import { Suspense, lazy, useEffect, useRef, useState } from 'react';
import { Icon } from './icons';
import { playIntro } from './audio';
import { hasDownloads } from './data';
const VoiceOrb = lazy(() => import('./VoiceOrb'));

const ease = [0.2, 0.8, 0.2, 1] as const;

/** The island replays a voice order: heard, 3-2-1, recording. */
const SCENES = ['idle', 'heard', 'count', 'rec'] as const;
type Scene = (typeof SCENES)[number];

function Bars({ n = 7, live = true }: { n?: number; live?: boolean }) {
  return (
    <span className="bars" aria-hidden="true">
      {Array.from({ length: n }, (_, i) => (
        <motion.i
          key={i}
          style={{ background: `var(--a${(i % 4) + 1})` }}
          animate={live ? { scaleY: [0.3, 1, 0.45, 0.85, 0.3] } : { scaleY: 0.3 }}
          transition={{ duration: 1.1 + (i % 3) * 0.2, repeat: Infinity, delay: i * 0.08, ease: 'easeInOut' }}
        />
      ))}
    </span>
  );
}

export function Island() {
  const calm = useReducedMotion();
  const [scene, setScene] = useState<Scene>(calm ? 'rec' : 'idle');
  const [count, setCount] = useState(3);
  const [secs, setSecs] = useState(0);

  useEffect(() => {
    if (calm) return;
    const timings: Record<Scene, number> = { idle: 1600, heard: 1900, count: 3000, rec: 5200 };
    const t = setTimeout(() => setScene(SCENES[(SCENES.indexOf(scene) + 1) % SCENES.length]), timings[scene]);
    return () => clearTimeout(t);
  }, [scene, calm]);

  useEffect(() => {
    if (scene === 'count') {
      setCount(3);
      const t = setInterval(() => setCount((c) => Math.max(1, c - 1)), 1000);
      return () => clearInterval(t);
    }
    if (scene === 'rec' && !calm) {
      setSecs(0);
      const t = setInterval(() => setSecs((s) => s + 1), 1000);
      return () => clearInterval(t);
    }
  }, [scene, calm]);

  const wide = scene === 'heard' || scene === 'rec';
  return (
    <div className="island-wrap">
      <motion.button type="button" className="island" aria-label="Écouter l’intro NoteAI" data-sound-custom onClick={() => playIntro(true)}
        layout transition={{ type: 'spring', stiffness: 380, damping: 32 }}
        style={{ borderRadius: 999 }} data-wide={wide}>
        <AnimatePresence mode="popLayout" initial={false}>
          {scene === 'idle' && (
            <motion.span key="idle" className="isl-row" initial={{ opacity: 0, filter: 'blur(6px)' }} animate={{ opacity: 1, filter: 'blur(0px)' }} exit={{ opacity: 0, filter: 'blur(6px)' }}>
              <span className="dot idle" /> À l’écoute
            </motion.span>
          )}
          {scene === 'heard' && (
            <motion.span key="heard" className="isl-row" initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: -8 }}>
              <span className="orb"><Icon name="mic" /></span>« NoteAI, lance une réunion »
            </motion.span>
          )}
          {scene === 'count' && (
            <motion.span key="count" className="isl-row count" initial={{ opacity: 0, scale: 0.6 }} animate={{ opacity: 1, scale: 1 }} exit={{ opacity: 0, scale: 1.4 }}>
              <AnimatePresence mode="popLayout">
                <motion.b key={count} initial={{ y: 14, opacity: 0 }} animate={{ y: 0, opacity: 1 }} exit={{ y: -14, opacity: 0 }}>{count}</motion.b>
              </AnimatePresence>
            </motion.span>
          )}
          {scene === 'rec' && (
            <motion.span key="rec" className="isl-row" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }}>
              <span className="dot rec" />
              <span className="tm">00:{String(secs).padStart(2, '0')}</span>
              <span className="lbl">Point hebdo</span>
              <Bars live={!calm} />
            </motion.span>
          )}
        </AnimatePresence>
      </motion.button>
    </div>
  );
}

gsap.registerPlugin(ScrollTrigger);

const words = ['Tes', 'réunions,', '|', 'à', 'la', 'voix.'];

/** The real apps, PC window and phone, rising out of the floor as the page scrolls. */
function Showcase() {
  const root = useRef<HTMLDivElement>(null);
  useGSAP(() => {
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    const at = { trigger: root.current, start: 'top 95%', end: 'top 25%', scrub: 0.6 };
    gsap.fromTo('.show-pc', { rotateX: 24, y: 60, scale: 0.92 }, { rotateX: 0, y: 0, scale: 1, ease: 'none', scrollTrigger: at });
    gsap.fromTo('.show-phone', { y: 160, rotate: 4 }, { y: 0, rotate: 0, ease: 'none', scrollTrigger: at });
  }, { scope: root });
  return (
    <div className="showcase" ref={root}>
      <div className="show-halo" aria-hidden="true" />
      <figure className="show-pc">
        <img src="./shots/desktop.png" width={930} height={610} alt="Accueil de NoteAI sur Windows, thème sombre, données fictives" />
      </figure>
      <figure className="show-phone">
        <img src="./shots/phone.png" width={390} height={844} alt="Accueil de NoteAI sur téléphone, thème sombre, données fictives" />
      </figure>
    </div>
  );
}

const LANGS = ['Darija', 'Français', 'English', 'العربية', 'Mix Maroc', 'Deutsch', 'Español', 'Русский', 'Українська', 'Shqip', 'Italiano', 'Português', 'Türkçe', 'Nederlands', '中文', '日本語', 'हिन्दी', 'Polski'];

/** 99 languages, scrolling by; the edges fade out. */
export function Marquee() {
  const row = [...LANGS, ...LANGS];
  return (
    <section className="marquee" aria-label="Langues comprises">
      <p className="marquee-t">Whisper comprend 99 langues, et la darija en premier</p>
      <div className="marquee-mask">
        <ul className="marquee-row">
          {row.map((l, i) => <li key={i} aria-hidden={i >= LANGS.length}>{l}</li>)}
        </ul>
      </div>
    </section>
  );
}

export function Hero() {
  const calm = useReducedMotion();
  return (
    <header className="hero" id="top">
      <div className="hero-glow" aria-hidden="true" />
      <div className="grid-floor" aria-hidden="true" />
      <Suspense fallback={null}><VoiceOrb /></Suspense>
      <div className="wrap hero-in">
        <motion.a href="#assistant" className="badge" initial={{ opacity: 0, y: 10 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.6, ease }}>
          <span className="badge-new">Nouveau</span> Assistant IA gratuit, sur ton appareil <Icon name="arrow" />
        </motion.a>
        <h1 className="display">
          {words.map((w, i) => w === '|' ? <br key={i} /> : (
            <motion.span key={w} className={`w ${i >= 3 ? 'aurora-text' : ''}`}
              initial={calm ? false : { opacity: 0, y: '0.5em', filter: 'blur(10px)' }}
              animate={{ opacity: 1, y: 0, filter: 'blur(0px)' }}
              transition={{ duration: 0.8, delay: 0.1 + i * 0.07, ease }}>
              {w}
            </motion.span>
          ))}
        </h1>
        <motion.p className="lead" initial={{ opacity: 0, y: 12 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.7, delay: 0.5, ease }}>
          Dis « NoteAI, lance une réunion ». NoteAI enregistre ta voix ou ton écran, la transcrit, darija comprise,
          et te rend les points clés et les tâches. Tout se passe sur ton PC ou ton téléphone, sans compte.
        </motion.p>
        <motion.div className="cta" initial={{ opacity: 0, y: 12 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.7, delay: 0.62, ease }}>
          {hasDownloads() ? <>
            <a className="btn primary" href="#telecharger"><Icon name="download" />Télécharger gratuitement</a>
            <a className="btn ghost" href="#apercu"><Icon name="play" />Essayer l’aperçu</a>
          </> : <>
            <a className="btn primary" href="#apercu"><Icon name="play" />Essayer l’aperçu</a>
            <a className="btn ghost" href="#telecharger"><Icon name="download" />Disponibilité</a>
          </>}
        </motion.div>
        <motion.div initial={{ opacity: 0, scale: 0.94 }} animate={{ opacity: 1, scale: 1 }} transition={{ duration: 0.9, delay: 0.75, ease }}>
          <Island />
        </motion.div>
        <ul className="trust">
          <li><Icon name="lock" />Sans compte, sans cloud</li>
          <li><Icon name="globe" />Darija, français, anglais, arabe</li>
          <li><Icon name="pc" />Windows 10 et 11</li>
          <li><Icon name="phone" />Android et iPhone</li>
        </ul>
        <Showcase />
      </div>
    </header>
  );
}
