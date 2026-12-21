import { useGSAP } from '@gsap/react';
import gsap from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';
import { useReducedMotion } from 'motion/react';
import { useEffect, useRef, useState, type PointerEvent, type ReactNode } from 'react';
import { LANGS, type Lang, type Order } from './data';
import { Icon } from './icons';

gsap.registerPlugin(ScrollTrigger);

/** A card that leans toward the pointer in 3D; its inner layers float at different depths. */
export function Tilt({ children, className }: { children: ReactNode; className?: string }) {
  const ref = useRef<HTMLElement>(null);
  const move = (e: PointerEvent<HTMLElement>) => {
    if (e.pointerType !== 'mouse' || matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    const r = e.currentTarget.getBoundingClientRect();
    const x = (e.clientX - r.left) / r.width - 0.5;
    const y = (e.clientY - r.top) / r.height - 0.5;
    gsap.to(e.currentTarget, { rotateY: x * 9, rotateX: -y * 9, duration: 0.5, ease: 'power3.out', overwrite: 'auto' });
    e.currentTarget.style.setProperty('--x', `${(x + 0.5) * 100}%`);
    e.currentTarget.style.setProperty('--y', `${(y + 0.5) * 100}%`);
  };
  const leave = (e: PointerEvent<HTMLElement>) =>
    gsap.to(e.currentTarget, { rotateX: 0, rotateY: 0, duration: 0.8, ease: 'elastic.out(1, 0.6)', overwrite: 'auto' });
  return <article ref={ref} className={`tilt ${className ?? ''}`} onPointerMove={move} onPointerLeave={leave}>{children}</article>;
}

function useClock(start: number, run: boolean) {
  const [s, setS] = useState(start);
  useEffect(() => {
    if (!run) return;
    const t = setInterval(() => setS((v) => v + 1), 1000);
    return () => clearInterval(t);
  }, [run]);
  const mm = String(Math.floor(s / 60)).padStart(2, '0');
  return `${mm}:${String(s % 60).padStart(2, '0')}`;
}

const Level = ({ n = 8 }: { n?: number }) => (
  <span className="lvl" aria-hidden="true">{Array.from({ length: n }, (_, i) => <i key={i} style={{ animationDelay: `${i * -0.17}s` }} />)}</span>
);

function CaptureMock() {
  const calm = useReducedMotion();
  const time = useClock(12 * 60 + 48, !calm);
  return (
    <div className="m-cap layer">
      <div className="chips">
        <span className="chip on"><Icon name="mic" />Micro</span>
        <span className="chip on"><Icon name="sound" />Son du PC</span>
        <span className="chip"><Icon name="screen" />Écran</span>
      </div>
      <div className="black" aria-hidden="true">
        <div className="row">
          <span className="rec" />
          <div><div className="time">{time}</div><div className="sub">Réunion · micro et son du PC</div></div>
          <Level />
        </div>
        <div className="ctrl"><span><Icon name="pause" />Pause</span><span className="del"><Icon name="trash" />Supprimer</span><span className="stop"><Icon name="stop" />Arrêter</span></div>
      </div>
    </div>
  );
}

const DONE = { start: 'Réunion lancée · décompte 3‑2‑1', note: 'Nouvelle note ouverte', marker: 'Repère ajouté à 04:12', stop: 'Réunion arrêtée et enregistrée' } as const;
const SAYS: [Lang, keyof typeof DONE & Order][] = [['fr', 'start'], ['en', 'marker'], ['ma', 'stop'], ['ar', 'note']];

/** Spoken orders typed letter by letter, in the four languages. */
function AskMock() {
  const calm = useReducedMotion();
  const [k, setK] = useState(0);
  const [n, setN] = useState(calm ? 999 : 0);
  const [lang, order] = SAYS[k];
  const L = LANGS[lang];
  const text = `${L.wake}${L.dir === 'rtl' ? '،' : ','} ${L.cmds[order]}`;
  const typed = text.slice(0, n);
  const done = n >= text.length;
  useEffect(() => {
    if (calm) return;
    const t = done ? setTimeout(() => { setK((v) => (v + 1) % SAYS.length); setN(0); }, 2600) : setTimeout(() => setN((v) => v + 1), 55);
    return () => clearTimeout(t);
  }, [n, done, calm]);
  return (
    <div className="m-ask layer">
      <p className="label">Dis simplement</p>
      <div className="ask-box">
        <div className="said" dir={L.dir}>{typed}{!done && <span className="caret" />}</div>
        <div className="ask-foot"><span className="chip iris">{L.name}</span><span>Mot d’éveil : « NoteAI »</span><span className="send"><Icon name="mic" /></span></div>
      </div>
      <div className={`done ${done ? 'show' : ''}`}><Icon name="check" /><span>{DONE[order]}</span></div>
    </div>
  );
}

const DocMock = () => (
  <div className="m-doc layer" aria-hidden="true">
    <header><Icon name="note" />Compte rendu · prêt en 40 s</header>
    <div className="body"><h4>Lancement Atlas</h4><div className="meta">Aujourd’hui · 12 min 34 · 3 participants</div></div>
    <div className="sec"><small>Résumé</small><p>Maquettes validées. Il reste la page de tarifs. Démonstration client mardi, prochaine réunion jeudi à 10 h.</p></div>
    <div className="sec"><small>Tâches extraites</small>
      <div className="todo"><span className="box" />Envoyer le devis au client<span className="who">Karim · vendredi</span></div>
      <div className="todo"><span className="box" />Préparer la démonstration<span className="who">Sofia · mardi</span></div>
    </div>
    <div className="sec"><small>Transcription</small>
      <div className="line"><b>Nadia</b>On commence par le point sur le lancement.</div>
      <div className="line fade"><b>Karim</b>Les maquettes sont prêtes, il reste les tarifs.</div>
    </div>
  </div>
);

const DeskMock = () => (
  <div className="m-desk layer" aria-hidden="true">
    <div className="isl"><span className="rec" /><span className="time">04:12</span><Level /></div>
    <div className="toast"><Icon name="flag" />Repère « Décision budget »</div>
    <div className="win"><i /><i /><i /><i /></div>
  </div>
);

const TILES = [
  { cls: '', visual: <CaptureMock />, title: 'Capture', text: 'Voix seule, son du PC ou écran complet. Décompte 3‑2‑1, repères nommés, pause, arrêt automatique sur silence.' },
  { cls: '', visual: <AskMock />, title: 'Commandes vocales', text: 'Lance, mets en pause, arrête, enregistre ou annule une réunion à la voix. En français, anglais, arabe et darija.' },
  { cls: 'w7', visual: <DocMock />, title: 'Compte rendu et tâches', text: 'Transcription locale, résumé, décisions et tâches avec responsable et échéance. Rien ne quitte ton appareil.' },
  { cls: 'w5', visual: <DeskMock />, title: 'NoteAI Mini', text: 'Pendant que tu travailles, l’île reste en haut de l’écran : un geste pour la pause, le repère ou l’arrêt.' },
];

/** The four illustrated tiles of the first site, rising in 3D as they enter. */
export function Principales() {
  const root = useRef<HTMLElement>(null);
  useGSAP(() => {
    const mm = gsap.matchMedia();
    mm.add('(prefers-reduced-motion: no-preference)', () => {
      gsap.utils.toArray<HTMLElement>('.tile-in').forEach((el, i) => {
        gsap.fromTo(el, { rotateX: 22, y: 90, z: -120, opacity: 0 }, {
          rotateX: 0, y: 0, z: 0, opacity: 1, ease: 'power3.out', duration: 1.1, delay: (i % 2) * 0.12,
          scrollTrigger: { trigger: el, start: 'top 88%', toggleActions: 'play none none reverse' },
        });
      });
      gsap.from('.three > div', { y: 40, opacity: 0, stagger: 0.1, duration: 0.8, ease: 'power3.out', scrollTrigger: { trigger: '.three', start: 'top 85%' } });
    });
    return () => mm.revert();
  }, { scope: root });
  return (
    <section className="section" id="principales" ref={root}>
      <div className="wrap">
        <div className="heading">
          <span className="eyebrow">Fonctions</span>
          <h2>Capturer, comprendre, retrouver.</h2>
          <p>Une seule app pour tes réunions, du premier mot au compte rendu. La même sur ton PC et sur ton téléphone.</p>
        </div>
        <div className="tiles">
          {TILES.map((t) => (
            <div key={t.title} className={`tile-in ${t.cls}`}>
              <Tilt className="tile">
                <div className="visual">{t.visual}</div>
                <div className="text"><h3>{t.title}</h3><p>{t.text}</p></div>
              </Tilt>
            </div>
          ))}
        </div>
        <div className="three">
          <div><Icon name="lock" /><h3>Tout reste chez toi</h3><p>Notes, tâches et enregistrements dans une base locale. Transcription et résumé tournent sur l’appareil, sans compte ni nuage.</p></div>
          <div><Icon name="globe" /><h3>Pensé pour quatre langues</h3><p>Français, anglais, arabe et darija, pour la transcription comme pour les commandes vocales. Même quand on mélange les langues.</p></div>
          <div><Icon name="spark" /><h3>Hors ligne</h3><p>Transcription, résumé, assistant et commandes vocales fonctionnent sans Internet. Internet sert seulement à télécharger les modèles, une fois.</p></div>
        </div>
      </div>
    </section>
  );
}

/** Stars flying toward the viewer: a real perspective projection on a 2D canvas. */
function Starfield() {
  const ref = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const c = ref.current;
    const g = c?.getContext('2d');
    if (!c || !g) return;
    const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
    const colors = ['#ffffff', '#3e7bfa', '#7a5cfa', '#d95bd0', '#ff8a4c'];
    const stars = Array.from({ length: 420 }, () => ({ x: Math.random() * 2 - 1, y: Math.random() * 2 - 1, z: Math.random(), c: colors[Math.random() < 0.7 ? 0 : 1 + Math.floor(Math.random() * 4)] }));
    let w = 0, h = 0, raf = 0, visible = false;
    const size = () => {
      const r = devicePixelRatio || 1;
      w = c.clientWidth; h = c.clientHeight;
      c.width = w * r; c.height = h * r;
      g.setTransform(r, 0, 0, r, 0, 0);
    };
    const draw = (dt: number) => {
      g.clearRect(0, 0, w, h);
      for (const s of stars) {
        s.z -= dt * 0.06;
        if (s.z <= 0.02) { s.z = 1; s.x = Math.random() * 2 - 1; s.y = Math.random() * 2 - 1; }
        const k = 0.5 / s.z;
        const px = w / 2 + s.x * w * k * 0.6, py = h / 2 + s.y * h * k * 0.6;
        if (px < -10 || px > w + 10 || py < -10 || py > h + 10) continue;
        const a = Math.min(1, (1 - s.z) * 1.4);
        g.globalAlpha = a * 0.9;
        g.fillStyle = s.c;
        g.beginPath();
        g.arc(px, py, Math.max(0.4, (1 - s.z) * 2), 0, Math.PI * 2);
        g.fill();
      }
    };
    size();
    const ro = new ResizeObserver(size);
    ro.observe(c);
    let last = performance.now();
    const tick = (t: number) => {
      draw(Math.min(0.05, (t - last) / 1000));
      last = t;
      if (visible) raf = requestAnimationFrame(tick);
    };
    const io = new IntersectionObserver(([e]) => {
      visible = e.isIntersecting && !calm;
      cancelAnimationFrame(raf);
      if (visible) { last = performance.now(); raf = requestAnimationFrame(tick); }
    });
    io.observe(c);
    draw(0);
    return () => { cancelAnimationFrame(raf); io.disconnect(); ro.disconnect(); };
  }, []);
  return <canvas ref={ref} className="stars" aria-hidden="true" />;
}

/** Types its text once it comes into view, with a blinking caret. */
export function TypeTitle({ text }: { text: string }) {
  const ref = useRef<HTMLHeadingElement>(null);
  const calm = useReducedMotion();
  const [n, setN] = useState(calm ? text.length : 0);
  const [go, setGo] = useState(false);
  useEffect(() => {
    const io = new IntersectionObserver(([e]) => e.isIntersecting && setGo(true), { threshold: 0.6 });
    if (ref.current) io.observe(ref.current);
    return () => io.disconnect();
  }, []);
  useEffect(() => {
    if (!go || n >= text.length) return;
    const t = setTimeout(() => setN((v) => v + 1), 60);
    return () => clearTimeout(t);
  }, [go, n, text.length]);
  return (
    <h2 ref={ref} className="type-title" aria-label={text}>
      <span aria-hidden="true">{text.slice(0, n)}</span><span className="caret" aria-hidden="true" />
    </h2>
  );
}

export function DownloadStage({ children, pills, ready }: { children: ReactNode; pills: ReactNode; ready: boolean }) {
  return (
    <div className="dl-stage">
      <Starfield />
      <div className="dl-in">
        <TypeTitle text="Télécharger NoteAI" />
        <p className="lead2">{ready
          ? 'Gratuit, sans compte. Installe NoteAI sur ton PC et l’app sur ton téléphone : chacun fonctionne seul, hors ligne.'
          : 'Les installeurs ne sont pas encore publiés. En attendant, essaie l’aperçu ou compile NoteAI depuis le code source.'}</p>
        {ready ? <div className="pills">{pills}</div> : (
          <div className="pills">
            <a className="btn primary big" href="#apercu"><Icon name="play" />Essayer l’aperçu</a>
            <a className="btn smoke big" href="https://github.com/JENNAH-IMAD/Note-App">Code source sur GitHub</a>
          </div>
        )}
        {children}
      </div>
    </div>
  );
}

/** "NoteAI" in giant letters, standing up in 3D as the page ends. */
export function Wordmark() {
  const root = useRef<HTMLParagraphElement>(null);
  useGSAP(() => {
    const mm = gsap.matchMedia();
    mm.add('(prefers-reduced-motion: no-preference)', () => {
      gsap.fromTo('.word-l', { rotateX: -95, yPercent: 60, opacity: 0 }, {
        rotateX: 0, yPercent: 0, opacity: 1, stagger: 0.04, ease: 'none',
        scrollTrigger: { trigger: root.current, start: 'top bottom', end: 'bottom bottom', scrub: 0.8 },
      });
    });
    return () => mm.revert();
  }, { scope: root });
  const letters = (w: string, cls = '') => [...w].map((ch, i) => <span key={w + i} className={`word-l ${cls}`}>{ch}</span>);
  return (
    <p className="word" ref={root} aria-label="NoteAI">
      <span aria-hidden="true">{letters('Note')}</span>
      <span aria-hidden="true" className="word-s">{letters('AI', 'aurora-text')}</span>
    </p>
  );
}
