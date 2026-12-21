import { useGSAP } from '@gsap/react';
import gsap from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';
import { AnimatePresence, motion, useInView, useReducedMotion } from 'motion/react';
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { CHAT, DEVICES, LANGS, ORDERS, STEPS, downloads, type Lang } from './data';
import { DownloadStage, Tilt } from './Classic';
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

/** Four steps, each card turning in on its hinge as the line fills (GSAP ScrollTrigger, 3D). */
export function Steps() {
  const root = useRef<HTMLElement>(null);
  useGSAP(() => {
    const mm = gsap.matchMedia();
    mm.add('(prefers-reduced-motion: no-preference)', () => {
      gsap.fromTo('.steps-fill', { scaleX: 0 }, {
        scaleX: 1, ease: 'none',
        scrollTrigger: { trigger: '.steps', start: 'top 80%', end: 'bottom 50%', scrub: 0.6 },
      });
      gsap.fromTo('.step', { rotateY: -75, z: -160, opacity: 0, transformOrigin: '0% 50%' }, {
        rotateY: 0, z: 0, opacity: 1, ease: 'power3.out', duration: 1, stagger: 0.14,
        scrollTrigger: { trigger: '.steps', start: 'top 78%', toggleActions: 'play none none reverse' },
      });
      gsap.fromTo('.step .orb', { scale: 0.4, rotate: -90 }, {
        scale: 1, rotate: 0, ease: 'back.out(1.8)', duration: 0.9, stagger: 0.14, delay: 0.25,
        scrollTrigger: { trigger: '.steps', start: 'top 78%', toggleActions: 'play none none reverse' },
      });
    });
    return () => mm.revert();
  }, { scope: root });
  return (
    <section className="section" id="fonctionnement" ref={root}>
      <div className="wrap">
        <Heading eyebrow="Comment ça marche" title="De la voix au compte rendu, en quatre temps."
          text="Aucune configuration compliquée : installe, autorise le micro, parle." />
        <div className="steps">
          <div className="steps-line" aria-hidden="true"><div className="steps-fill" /></div>
          {STEPS.map(([t, icon, d], i) => (
            <div className="step" key={t}>
              <span className="n">0{i + 1}</span>
              <span className={`orb orb-${i}`}><Icon name={icon} /></span>
              <h3>{t}</h3>
              <p>{d}</p>
              {i < STEPS.length - 1 && <span className="chev" aria-hidden="true"><Icon name="chev" /></span>}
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
      <div className="wrap voice">
        <div>
          <Heading eyebrow="Commandes vocales" title={<>Ta voix pilote<br /><span className="aurora-text">NoteAI.</span></>}
            text="Commence par le mot d’éveil « NoteAI », puis dis ta commande, d’un seul souffle ou après le signal." />
          <Reveal delay={0.08}>
            <ol className="how">
              <li><b>1</b><p>Sur Windows : Réglages → Démarrage → <strong>Lancement à la voix</strong>. Sur le téléphone : touche le micro.</p></li>
              <li><b>2</b><p>Dis « NoteAI » : l’île répond « Je t’écoute ».</p></li>
              <li><b>3</b><p>Dis la commande. L’île confirme ce qu’elle a compris.</p></li>
            </ol>
            <p className="note">Sur le PC, le français et l’anglais sont reconnus tout de suite par Windows ; l’arabe et la darija passent par Whisper, en quelques secondes. « Annule » demande toujours une confirmation avant d’effacer.</p>
          </Reveal>
        </div>
        <Reveal delay={0.12} className="board">
          <div className="tabs" role="tablist" aria-label="Langue">
            {(Object.keys(LANGS) as Lang[]).map((k) => (
              <button key={k} role="tab" aria-selected={lang === k} onClick={() => setLang(k)}>
                {lang === k && <motion.span layoutId="tab" className="tab-on" transition={{ type: 'spring', stiffness: 420, damping: 34 }} />}
                <span>{LANGS[k].name}</span>
              </button>
            ))}
          </div>
          <p className="wake">Mot d’éveil : <b dir={L.dir}>{L.wake}</b> puis la commande</p>
          <AnimatePresence mode="wait">
            <motion.ul key={lang} className="orders" dir={L.dir} initial={{ opacity: 0, rotateX: -12, y: 10 }} animate={{ opacity: 1, rotateX: 0, y: 0 }} exit={{ opacity: 0, rotateX: 12, y: -10 }} transition={{ duration: 0.3 }}>
              {ORDERS.map(([k, what], i) => (
                <motion.li key={k} initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: i * 0.035 }}>
                  <span className="o-icon"><Icon name={ORDER_ICON[k]} /></span>
                  <span className="o-say"><b>{L.wake}{L.dir === 'rtl' ? '،' : ','}</b> {L.cmds[k]}{L.latin?.[k] && <small dir="ltr">{L.latin[k]}</small>}</span>
                  <span className="o-do" dir="ltr">{what}</span>
                </motion.li>
              ))}
            </motion.ul>
          </AnimatePresence>
          <p className="wake also" dir={/[\u0600-\u06ff]/.test(L.also) ? 'rtl' : 'ltr'}>{L.also}</p>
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
          <Heading eyebrow="Assistant IA" title={<>Parle-lui de tout,<br /><span className="aurora-text">comme à un chat.</span></>}
            text="Sur le PC comme sur le téléphone, écris ou parle à NoteAI : il répond à n’importe quelle question, résume la dernière réunion, lance une capture, crée notes et tâches avec leur échéance. Il répond à voix haute, en mains libres si tu veux." />
          <Reveal delay={0.1}>
            <ul className="ticks">
              <li><Icon name="check" />Gratuit et hors ligne : Qwen3 8B sur le PC, Gemma 4 sur le téléphone</li>
              <li><Icon name="check" />Whisper pour la voix : rien ne part sur Internet</li>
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
          <div className="composer"><span>Écris à NoteAI</span><span className="mic"><Icon name="mic" /></span></div>
        </div>
      </div>
    </section>
  );
}

/** What the PC and the phone each do: an honest table, since some features exist only on the PC. */
export function Devices() {
  return (
    <section className="section" id="appareils">
      <div className="wrap">
        <Heading eyebrow="PC ou téléphone" title="Deux appareils, chacun autonome."
          text="Le PC et le téléphone ne se synchronisent pas : chacun garde ses réunions et transcrit seul. Le PC, plus puissant, fait un peu plus." />
        <Reveal>
          <div className="devices" role="region" aria-label="Fonctions par appareil" tabIndex={0}>
            <table>
              <thead>
                <tr><th scope="col">Fonction</th><th scope="col"><Icon name="pc" />Windows</th><th scope="col"><Icon name="phone" />Téléphone</th></tr>
              </thead>
              <tbody>
                {DEVICES.map(([what, pc, phone]) => (
                  <tr key={what}>
                    <th scope="row">{what}</th>
                    {[pc, phone].map((v, i) => (
                      <td key={i} className={v === 'Non' ? 'no' : ''}>
                        {v === 'Oui' ? <><Icon name="check" /><span className="sr">Oui</span></> : v === 'Non' ? '—' : v}
                        {v === 'Non' && <span className="sr">Non</span>}
                      </td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </Reveal>
      </div>
    </section>
  );
}

export function Preview() {
  const [h, setH] = useState(900);
  const frame = useRef<HTMLIFrameElement>(null);
  useEffect(() => {
    const on = (e: MessageEvent) => {
      if (e.origin !== window.location.origin || e.source !== frame.current?.contentWindow) return;
      const v = (e.data as { apercu?: number } | null)?.apercu;
      if (typeof v === 'number' && Number.isFinite(v) && v > 0) setH(v);
    };
    addEventListener('message', on);
    return () => removeEventListener('message', on);
  }, []);
  return (
    <section className="section preview" id="apercu">
      <div className="wrap">
        <Heading eyebrow="Aperçu interactif" title="Essaie NoteAI avant de l’installer."
          text="Lance une capture, mets-la en pause, ouvre le compte rendu, simule une commande vocale. Ordinateur ou téléphone, clair ou sombre." />
        <Reveal>
          <div className="frame">
            <iframe ref={frame} title="Aperçu interactif de NoteAI" src="./apercu/index.html" style={{ height: h }} loading="lazy" />
          </div>
        </Reveal>
      </div>
    </section>
  );
}

/** How to install the unsigned iPhone file without a Mac. */
const IOS_GUIDE = 'https://github.com/JENNAH-IMAD/Note-App/blob/main/mobile/app/README.md#installer-sur-iphone-sans-mac';

export function Downloads() {
  const files = downloads();
  const link = (key: string) => {
    const f = files[key];
    return f ? (f.url ?? `./downloads/${f.file}`) : undefined;
  };
  const card = (key: string, icon: string, name: string, needs: string, label: string, extra?: ReactNode, soon = 'Pas encore publié') => {
    const f = files[key];
    const href = link(key);
    return (
      <Tilt key={key} className="dl-card">
        <div className="dl-top"><span className="f-icon"><Icon name={icon} /></span>{f ? <span className="badge-v">v{f.version}</span> : <span className="badge-v soon">En préparation</span>}</div>
        <h3>{name}</h3>
        <p>{needs}</p>
        {f && <p className="meta">{f.size} · SHA-256<br /><code title={f.sha256}>{f.sha256.slice(0, 24)}…</code></p>}
        <div className="dl-foot">
          {href && extra}
          {href
            ? <a className="btn primary" href={href} download><Icon name="download" />{label}</a>
            : <span className="btn ghost disabled" aria-disabled="true">{soon}</span>}
        </div>
      </Tilt>
    );
  };
  const win = link('windows'), zip = link('portable'), apk = link('android'), ipa = link('ios');
  const any = !!(win || apk || ipa);
  return (
    <section className="section downloads" id="telecharger">
      <div className="wrap">
        <DownloadStage ready={any} pills={any && <>
          {win && <a className="btn primary big" href={win} download><Icon name="pc" />Windows (x64)</a>}
          {apk && <a className={`btn ${win ? 'smoke' : 'primary'} big`} href={apk} download><Icon name="phone" />Android (APK)</a>}
          {ipa && <a className="btn smoke big" href={ipa} download><Icon name="phone" />iPhone (IPA)</a>}
        </>}>
          <div className="dl-grid">
            {card('windows', 'pc', 'Windows', 'Windows 10 ou 11, 64 bits. Moteurs de transcription installés depuis les Réglages.', 'Installer pour Windows',
              zip && <a className="dl-alt" href={zip} download title="NoteAI.exe, sans installation">Version portable (.zip, {files.portable.size})</a>)}
            {card('android', 'phone', 'Android', 'Android 11 ou plus récent, 64 bits. Autorise l’installation depuis cette source, puis ouvre l’APK.', 'Télécharger l’APK')}
            {card('ios', 'phone', 'iPhone', ipa
              ? 'iOS 15.6 ou plus récent. Pas encore sur l’App Store : installe le fichier avec Sideloadly ou AltStore et ton identifiant Apple.'
              : 'iOS 15.6 ou plus récent. Pas encore sur l’App Store : en attendant, l’app se compile sur un Mac avec Xcode.',
              'Télécharger pour iPhone',
              <a className="dl-alt" href={IOS_GUIDE}>Comment l’installer sans Mac</a>,
              'Pas encore sur l’App Store')}
          </div>
        </DownloadStage>
      </div>
    </section>
  );
}
