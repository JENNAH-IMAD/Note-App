import { useSyncExternalStore } from 'react';

// Site sounds, opt-in: nothing plays until the visitor turns them on (a page that
// makes noise unasked surprises people in an office or on a train, and browsers
// block it anyway). Turning them on plays the NoteAI intro, which confirms it.
// The interactive preview (same origin) reads the same key.
const KEY = 'noteai.site.sound';
let enabled = localStorage.getItem(KEY) === 'on';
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
  if (enabled || asked) void play('./noteai-intro.wav', 0.9, 'intro');
}

export function toggleSiteSound() {
  enabled = !enabled;
  localStorage.setItem(KEY, enabled ? 'on' : 'off');
  if (enabled) {
    CUES.forEach((n) => void load(cueUrl(n)));
    playIntro();
  } else {
    for (const v of ['cue', 'intro'] as const) { voices[v]?.stop(); voices[v] = undefined; }
  }
  listeners.forEach((listener) => listener());
}

/** A soft tick on every button and link, when the sounds are on. */
export function listenToSiteControls() {
  const onClick = (event: MouseEvent) => {
    if (!event.isTrusted || !enabled || !(event.target instanceof Element)) return;
    if (event.target.closest('[data-sound-custom]')) return;
    const button = event.target.closest('button, a[href], summary, [role="button"], input[type="checkbox"]');
    if (button && !button.closest('[aria-disabled="true"], :disabled')) playCue('01-bouton');
  };
  document.addEventListener('click', onClick, true);
  return () => document.removeEventListener('click', onClick, true);
}
