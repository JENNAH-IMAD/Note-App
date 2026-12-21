import { AnimatePresence, motion, useScroll, useSpring } from 'motion/react';
import { useEffect, useState } from 'react';
import { Principales, Wordmark } from './Classic';
import { Hero, Marquee } from './Hero';
import { Icon, Mark } from './icons';
import { Engines, Faq } from './More';
import { Assistant, Devices, Downloads, Preview, Steps, Voice } from './Sections';
import { listenToSiteControls, startIntro, toggleSiteSound, useSiteSound } from './audio';
import { hasDownloads } from './data';

const LINKS = [['#principales', 'Fonctions'], ['#voix', 'Voix'], ['#assistant', 'Assistant'], ['#appareils', 'PC ou téléphone'], ['#apercu', 'Aperçu'], ['#faq', 'FAQ']];
const REPO = 'https://github.com/JENNAH-IMAD/Note-App';

function Nav() {
  const [scrolled, setScrolled] = useState(false);
  const [open, setOpen] = useState(false);
  const soundOn = useSiteSound();
  useEffect(() => {
    const on = () => setScrolled(scrollY > 12);
    addEventListener('scroll', on, { passive: true });
    on();
    return () => removeEventListener('scroll', on);
  }, []);
  return (
    <nav className={`nav ${scrolled ? 'scrolled' : ''}`} aria-label="Navigation">
      <div className="wrap nav-in">
        <a href="#top" className="brand"><Mark size={28} />NoteAI</a>
        <ul className="links">{LINKS.map(([h, l]) => <li key={h}><a href={h}>{l}</a></li>)}</ul>
        <button type="button" className="sound-btn" aria-pressed={soundOn} data-sound-custom onClick={toggleSiteSound}
          aria-label={soundOn ? 'Couper les sons du site' : 'Activer les sons du site'} title={soundOn ? 'Couper les sons' : 'Activer les sons'}>
          <Icon name={soundOn ? 'sound' : 'mute'} />
        </button>
        {hasDownloads()
          ? <a className="btn primary sm" href="#telecharger"><Icon name="download" />Télécharger</a>
          : <a className="btn primary sm" href="#apercu"><Icon name="play" />Essayer</a>}
        <button className="burger" aria-expanded={open} aria-label="Menu" onClick={() => setOpen(!open)}><Icon name={open ? 'close' : 'menu'} /></button>
      </div>
      <AnimatePresence>
        {open && (
          <motion.ul className="drawer" initial={{ opacity: 0, y: -8 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: -8 }}>
            {[...LINKS, ['#telecharger', 'Télécharger']].map(([h, l]) => <li key={h}><a href={h} onClick={() => setOpen(false)}>{l}</a></li>)}
          </motion.ul>
        )}
      </AnimatePresence>
    </nav>
  );
}

export default function App() {
  useEffect(listenToSiteControls, []);
  useEffect(startIntro, []);
  const soundOn = useSiteSound();
  const { scrollYProgress } = useScroll();
  const progress = useSpring(scrollYProgress, { stiffness: 200, damping: 30 });

  return (
    <>
      <motion.div className="progress" style={{ scaleX: progress }} aria-hidden="true" />
      <Nav />
      <main>
        <Hero />
        <Marquee />
        <Principales />
        <Steps />
        <Voice />
        <Engines />
        <Assistant />
        <Devices />
        <Preview />
        <Downloads />
        <Faq />
      </main>
      <footer className="foot">
        <div className="wrap foot-hero">
          <h2>Ta voix <span className="aurora-text">lance tout.</span></h2>
          {hasDownloads()
            ? <a className="btn primary" href="#telecharger"><Icon name="download" />Télécharger gratuitement</a>
            : <a className="btn primary" href="#apercu"><Icon name="play" />Essayer l’aperçu</a>}
        </div>
        <div className="wrap foot-grid">
          <div className="foot-brand">
            <span className="brand"><Mark size={26} />NoteAI</span>
            <p>Tes réunions, à la voix. Enregistrement, transcription et tâches, sur ton PC et ton téléphone, sans cloud.</p>
          </div>
          <nav aria-label="Produit">
            <h4>Produit</h4>
            <a href="#principales">Fonctions</a>
            <a href="#fonctionnement">Comment ça marche</a>
            <a href="#voix">Commandes vocales</a>
            <a href="#moteurs">Moteurs de transcription</a>
            <a href="#appareils">PC ou téléphone</a>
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
          <span>NoteAI 1.2.1</span>
          <span>Darija · Français · English · العربية · et 95 autres langues</span>
          <span>Aucun cookie, aucun traceur sur ce site.</span>
          <button type="button" className="btn ghost sm" aria-pressed={soundOn}
            data-sound-custom onClick={toggleSiteSound}><Icon name="sound" />{soundOn ? 'Sons du site activés' : 'Activer les sons du site'}</button>
        </div>
      </footer>
    </>
  );
}
