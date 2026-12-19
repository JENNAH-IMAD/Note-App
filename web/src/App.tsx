import Lenis from 'lenis';
import gsap from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';
import { AnimatePresence, motion, useScroll, useSpring } from 'motion/react';
import { useEffect, useState } from 'react';
import { Principales, Wordmark } from './Classic';
import { Hero, Marquee } from './Hero';
import { Icon, Mark } from './icons';
import { Engines, Faq } from './More';
import { Assistant, Downloads, Features, Preview, Steps, Voice } from './Sections';

const LINKS = [['#principales', 'Fonctions'], ['#fonctionnement', 'Étapes'], ['#voix', 'Voix'], ['#moteurs', 'Moteurs'], ['#apercu', 'Aperçu'], ['#faq', 'FAQ']];
const REPO = 'https://github.com/JENNAH-IMAD/Note-App';

function Nav() {
  const [scrolled, setScrolled] = useState(false);
  const [open, setOpen] = useState(false);
  useEffect(() => {
    const on = () => setScrolled(scrollY > 12);
    addEventListener('scroll', on, { passive: true });
    on();
    return () => removeEventListener('scroll', on);
  }, []);
  return (
    <nav className={`nav ${scrolled ? 'scrolled' : ''}`} aria-label="Navigation">
      <div className="wrap nav-in">
        <a href="#top" className="brand"><Mark size={28} />Appel Studio</a>
        <ul className="links">{LINKS.map(([h, l]) => <li key={h}><a href={h}>{l}</a></li>)}</ul>
        <a className="btn primary sm" href="#telecharger"><Icon name="download" />Télécharger</a>
        <button className="burger" aria-expanded={open} aria-label="Menu" onClick={() => setOpen(!open)}><Icon name={open ? 'close' : 'menu'} /></button>
      </div>
      <AnimatePresence>
        {open && (
          <motion.ul className="drawer" initial={{ opacity: 0, y: -8 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: -8 }}>
            {LINKS.map(([h, l]) => <li key={h}><a href={h} onClick={() => setOpen(false)}>{l}</a></li>)}
          </motion.ul>
        )}
      </AnimatePresence>
    </nav>
  );
}

export default function App() {
  const { scrollYProgress } = useScroll();
  const progress = useSpring(scrollYProgress, { stiffness: 200, damping: 30 });

  // Smooth scrolling, kept in step with GSAP's ScrollTrigger; off for reduced motion.
  useEffect(() => {
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    const lenis = new Lenis({ lerp: 0.12, anchors: { offset: -72 } });
    lenis.on('scroll', ScrollTrigger.update);
    const tick = (t: number) => lenis.raf(t * 1000);
    gsap.ticker.add(tick);
    gsap.ticker.lagSmoothing(0);
    return () => {
      gsap.ticker.remove(tick);
      lenis.destroy();
    };
  }, []);

  return (
    <>
      <motion.div className="progress" style={{ scaleX: progress }} aria-hidden="true" />
      <Nav />
      <main>
        <Hero />
        <Marquee />
        <Principales />
        <Features />
        <Steps />
        <Voice />
        <Engines />
        <Assistant />
        <Preview />
        <Downloads />
        <Faq />
      </main>
      <footer className="foot">
        <div className="wrap foot-hero">
          <h2>Ta voix <span className="aurora-text">lance tout.</span></h2>
          <a className="btn primary" href="#telecharger"><Icon name="download" />Télécharger gratuitement</a>
        </div>
        <div className="wrap foot-grid">
          <div className="foot-brand">
            <span className="brand"><Mark size={26} />Appel Studio</span>
            <p>Tes réunions, à la voix. Enregistrement, transcription et tâches, sur ton PC et ton téléphone, sans cloud.</p>
          </div>
          <nav aria-label="Produit">
            <h4>Produit</h4>
            <a href="#principales">Fonctionnalités</a>
            <a href="#fonctionnement">Comment ça marche</a>
            <a href="#voix">Commandes vocales</a>
            <a href="#moteurs">Moteurs</a>
            <a href="#apercu">Aperçu interactif</a>
            <a href="#telecharger">Télécharger</a>
          </nav>
          <nav aria-label="Ressources">
            <h4>Ressources</h4>
            <a href={REPO}>Code source</a>
            <a href={`${REPO}/blob/main/docs/GUIDE.md`}>Guide d’utilisation</a>
            <a href={`${REPO}/blob/main/docs/STT.md`}>Transcription</a>
            <a href={`${REPO}/blob/main/CHANGELOG.md`}>Nouveautés</a>
          </nav>
          <div className="foot-privacy">
            <h4>Confidentialité</h4>
            <p><Icon name="lock" />Aucun compte, aucun serveur. Tes enregistrements restent sur tes appareils.</p>
          </div>
        </div>
        <div className="wrap"><Wordmark /></div>
        <div className="wrap foot-base">
          <span>Appel Studio 1.2.1</span>
          <span>Darija · Français · English · العربية · et 95 autres langues</span>
          <span>Aucun cookie, aucun traceur sur ce site.</span>
        </div>
      </footer>
    </>
  );
}
