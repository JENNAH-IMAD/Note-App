import Lenis from 'lenis';
import gsap from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';
import { AnimatePresence, motion, useScroll, useSpring } from 'motion/react';
import { useEffect, useState } from 'react';
import { Hero, Marquee } from './Hero';
import { Icon, Mark } from './icons';
import { Assistant, Downloads, Features, Preview, Steps, Voice } from './Sections';

const LINKS = [['#fonctions', 'Fonctions'], ['#fonctionnement', 'Comment ça marche'], ['#voix', 'Voix'], ['#assistant', 'Assistant'], ['#apercu', 'Aperçu']];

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
        <Features />
        <Steps />
        <Voice />
        <Assistant />
        <Preview />
        <Downloads />
      </main>
      <footer className="foot">
        <div className="wrap foot-in">
          <span className="brand"><Mark size={22} />Appel Studio 1.2.1</span>
          <span>Fait pour les réunions en darija, français, anglais et 96 autres langues. Tout reste sur tes appareils.</span>
        </div>
      </footer>
    </>
  );
}
