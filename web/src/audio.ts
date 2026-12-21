// Site sounds, always on: the NoteAI intro greets each visit, and buttons answer
// with a soft glass tick. There is no switch.
//
// The sounds come from scripts/sounds.mjs (the same pack as the PC and the phone):
// - noteai-intro.wav, 3 s, stereo: filtered air rising, a low swell, data grains
//   climbing the D major pentatonic scale, then the NoteAI chord (D, A, E, F#, D)
//   as glass bells, with a small room around it. Each ear gets its own grain
//   pattern, which gives width without phase tricks;
// - 01-bouton.wav: a 70 ms glass tick, kept low so it never tires;
// - 02 / 03: two grains rising (on) or falling (off), for switches.
//
// Autoplay: Chrome, Edge, Safari and Firefox refuse any sound before the visitor
// has interacted with the page, unless the site has earned it (Chrome's media
// engagement after several visits, or a site permission the visitor gave). No
// page can get round that. So the intro is tried as the page opens, and if it is
// refused it starts on the first touch, click or key anywhere on the page.
// Scrolling does not count: browsers never unlock sound on a scroll.
//
// On a touch screen the finger going down is not yet an "activation" for the
// browser; only the finger lifting is. Creating the audio context too early
// leaves it muted, so the intro waits until navigator.userActivation says yes.

let ctx: AudioContext | undefined;
let out: GainNode | undefined;
const bytes = new Map<string, Promise<ArrayBuffer | undefined>>();
const buffers = new Map<string, Promise<AudioBuffer | undefined>>();
// Two voices: a tap cuts the previous tap, never the intro.
const voices: Record<'cue' | 'intro', AudioBufferSourceNode | undefined> = { cue: undefined, intro: undefined };
let introDone = false;
let introAt = 0;
let probe: HTMLAudioElement | undefined;
let quietClick = false;

/** Created on a click (browsers allow audio only after one). */
function context() {
  if (!ctx) {
    ctx = new AudioContext({ latencyHint: 'interactive' });
    out = ctx.createGain();
    out.connect(ctx.destination);
  }
  if (ctx.state === 'suspended') void ctx.resume();
  return ctx;
}

/** Downloaded early (no audio context needed), so the first touch plays at once. */
function fetchBytes(url: string) {
  let b = bytes.get(url);
  if (!b) {
    b = fetch(url).then((r) => r.arrayBuffer()).catch(() => undefined);
    bytes.set(url, b);
  }
  return b;
}

/** Decoded once, then reused: taps sound instantly. */
function load(url: string) {
  let b = buffers.get(url);
  if (!b) {
    // A copy: decodeAudioData takes the buffer it is given.
    b = fetchBytes(url).then((data) => (data ? context().decodeAudioData(data.slice(0)) : undefined)).catch(() => undefined);
    buffers.set(url, b);
  }
  return b;
}

async function play(url: string, volume: number, voice: 'cue' | 'intro') {
  const c = context();
  const buffer = await load(url);
  if (!buffer || !out) return;
  voices[voice]?.stop();
  const source = c.createBufferSource();
  const gain = c.createGain();
  gain.gain.value = volume;
  source.buffer = buffer;
  source.connect(gain).connect(out);
  source.start();
  voices[voice] = source;
}

const INTRO = './noteai-intro.wav';
const cueUrl = (name: string) => `./apercu/sounds/${name}.wav`;

export function playCue(name: string) {
  void play(cueUrl(name), name === '01-bouton' ? 0.7 : 0.9, 'cue');
}

function intro() {
  introDone = true;
  introAt = performance.now();
  probe?.pause();
  void play(INTRO, 0.9, 'intro');
}

/** Replays the intro (the island in the hero); not when it has just started. */
export function playIntro() {
  if (performance.now() - introAt > 1500) intro();
}

// Every event that can carry a user activation. Which one does depends on the
// device (mouse: pointerdown; finger: pointerup / touchend; keyboard: keydown).
const GESTURES = ['pointerdown', 'mousedown', 'pointerup', 'touchend', 'click', 'keydown'] as const;

/** True when the browser allows sound now (older browsers: assume yes on these events). */
const activated = () => !('userActivation' in navigator) || navigator.userActivation.isActive;

/** The intro as the page opens, or at the first touch if the browser refuses. */
export function startIntro() {
  if (introDone) return;
  introDone = true;
  void fetchBytes(INTRO);
  const first = (event: Event) => {
    if (!activated()) return; // finger still down: wait for it to lift
    GESTURES.forEach((g) => removeEventListener(g, first, true));
    if (introAt) return; // the island already started it
    quietClick = event.type !== 'keydown' && event.type !== 'click'; // no tick over the intro
    intro();
  };
  probe = new Audio(INTRO);
  probe.volume = 0.9;
  probe.play().then(
    () => { introAt = performance.now(); },
    () => GESTURES.forEach((g) => addEventListener(g, first, { capture: true, passive: true })),
  );
}

/** A soft tick on every button and link. */
export function listenToSiteControls() {
  const onClick = (event: MouseEvent) => {
    if (!event.isTrusted || !(event.target instanceof Element)) return;
    if (quietClick) { quietClick = false; return; }
    if (event.target.closest('[data-sound-custom]')) return;
    const button = event.target.closest('button, a[href], summary, [role="button"], input[type="checkbox"]');
    if (button && !button.closest('[aria-disabled="true"], :disabled')) playCue('01-bouton');
  };
  document.addEventListener('click', onClick, true);
  return () => document.removeEventListener('click', onClick, true);
}
