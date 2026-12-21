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

let ctx: AudioContext | undefined;
let out: GainNode | undefined;
const buffers = new Map<string, Promise<AudioBuffer | undefined>>();
// Two voices: a tap cuts the previous tap, never the intro.
const voices: Record<'cue' | 'intro', AudioBufferSourceNode | undefined> = { cue: undefined, intro: undefined };
let introDone = false;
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

/** Fetched and decoded once, then reused: taps sound instantly. */
function load(url: string) {
  let b = buffers.get(url);
  if (!b) {
    b = fetch(url).then((r) => r.arrayBuffer()).then((data) => context().decodeAudioData(data)).catch(() => undefined);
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

/** Replays the intro (the island in the hero). */
export function playIntro() {
  introDone = true;
  void play(INTRO, 0.9, 'intro');
}

const GESTURES = ['pointerdown', 'keydown', 'touchend'] as const;

/** The intro as the page opens, or at the first touch if the browser refuses. */
export function startIntro() {
  if (introDone) return;
  introDone = true;
  const first = () => {
    GESTURES.forEach((g) => removeEventListener(g, first, true));
    quietClick = true; // the click that starts the intro does not also tick
    void play(INTRO, 0.9, 'intro');
  };
  const probe = new Audio(INTRO);
  probe.volume = 0.9;
  probe.play().catch(() => GESTURES.forEach((g) => addEventListener(g, first, { capture: true, passive: true })));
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
