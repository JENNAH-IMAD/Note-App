import { useSyncExternalStore } from 'react';

// Site sounds, on by default: the NoteAI intro greets each visit. The nav button
// mutes them, and that choice is remembered. The interactive preview (same
// origin) reads the same key.
const KEY = 'noteai.site.sound';
let enabled = localStorage.getItem(KEY) !== 'off';
let introDone = false;
let probe: HTMLAudioElement | undefined;
let quietClick = false;
const listeners = new Set<() => void>();

let ctx: AudioContext | undefined;
let out: GainNode | undefined;
const buffers = new Map<string, Promise<AudioBuffer | undefined>>();
// Two voices: a tap cuts the previous tap, never the intro.
const voices: Record<'cue' | 'intro', AudioBufferSourceNode | undefined> = { cue: undefined, intro: undefined };

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
}

export function useSiteSound() {
  return useSyncExternalStore(subscribe, () => enabled);
}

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

const CUES = ['01-bouton', '02-interrupteur-actif', '03-interrupteur-inactif'];
const cueUrl = (name: string) => `./apercu/sounds/${name}.wav`;

export function playCue(name: string) {
  if (enabled) void play(cueUrl(name), name === '01-bouton' ? 0.7 : 0.9, 'cue');
}

/** `asked`: the visitor pressed the island, so the intro plays even with the sounds off. */
export function playIntro(asked = false) {
  if (!enabled && !asked) return;
  introDone = true;
  void play('./noteai-intro.wav', 0.9, 'intro');
}

const GESTURES = ['pointerdown', 'keydown', 'touchend'] as const;

/**
 * The intro as the page opens. Browsers refuse sound before the visitor has
 * interacted with the page (except on sites they visit often): then the intro
 * waits for the very first touch, click or key, anywhere on the page.
 */
export function startIntro() {
  if (!enabled || introDone) return;
  introDone = true;
  const first = () => {
    GESTURES.forEach((g) => removeEventListener(g, first, true));
    if (!enabled) return;
    quietClick = true; // the click that starts the intro does not also tick
    void play('./noteai-intro.wav', 0.9, 'intro');
  };
  probe = new Audio('./noteai-intro.wav');
  probe.volume = 0.9;
  probe.play().catch(() => GESTURES.forEach((g) => addEventListener(g, first, { capture: true, passive: true })));
}

export function toggleSiteSound() {
  enabled = !enabled;
  localStorage.setItem(KEY, enabled ? 'on' : 'off');
  if (enabled) {
    CUES.forEach((n) => void load(cueUrl(n)));
    playIntro();
  } else {
    for (const v of ['cue', 'intro'] as const) { voices[v]?.stop(); voices[v] = undefined; }
    probe?.pause();
  }
  listeners.forEach((listener) => listener());
}

/** A soft tick on every button and link, when the sounds are on. */
export function listenToSiteControls() {
  const onClick = (event: MouseEvent) => {
    if (!event.isTrusted || !enabled || !(event.target instanceof Element)) return;
    if (quietClick) { quietClick = false; return; }
    if (event.target.closest('[data-sound-custom]')) return;
    const button = event.target.closest('button, a[href], summary, [role="button"], input[type="checkbox"]');
    if (button && !button.closest('[aria-disabled="true"], :disabled')) playCue('01-bouton');
  };
  document.addEventListener('click', onClick, true);
  return () => document.removeEventListener('click', onClick, true);
}
