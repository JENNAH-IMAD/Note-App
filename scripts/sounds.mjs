// NoteAI sound pack: every interface sound of the PC, the phone and the site,
// synthesised from code so the pack can be regenerated and tuned.
//
//   node scripts/sounds.mjs
//
// Style: soft digital UI sounds (glass pings, data grains, filtered air), all in
// one key (D major pentatonic) so sounds that follow each other never clash.
// Writes 48 kHz 16-bit WAV files to mobile/sounds (embedded in the PC app),
// mobile/app/assets/sounds (Flutter), web/public/apercu/sounds (site preview)
// and web/public/noteai-intro.wav (the brand sting, in stereo).

import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const RATE = 48000;
const TAU = Math.PI * 2;

// ───────── notes (D major pentatonic, plus the ninth for colour)
const N = { D4: 293.66, A4: 440, D5: 587.33, E5: 659.25, Fs5: 739.99, A5: 880, B5: 987.77, D6: 1174.66, E6: 1318.51, Fs6: 1479.98, A6: 1760, B6: 1975.53, D7: 2349.32 };
const SCALE = [N.D5, N.E5, N.Fs5, N.A5, N.B5, N.D6, N.E6, N.Fs6, N.A6, N.B6];

// Seeded random numbers: the same files on every run.
let seed = 0x5eed;
const rnd = () => ((seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296);

const buffer = (sec) => new Float64Array(Math.round(sec * RATE));

/** Exponential decay envelope with a short attack (no click). */
const env = (t, attack, decay) => (t < attack ? t / attack : Math.exp(-(t - attack) / decay));

/** A glassy bell: sine partials slightly inharmonic, the high ones dying first. */
function bell(out, at, freq, gain, decay = 0.35, bright = 1) {
  const partials = [[1, 1, 1], [2.01, 0.32 * bright, 0.55], [3.98, 0.12 * bright, 0.3], [5.43, 0.05 * bright, 0.18]];
  const start = Math.round(at * RATE);
  const len = Math.min(out.length - start, Math.round(decay * 7 * RATE));
  for (let i = 0; i < len; i++) {
    const t = i / RATE;
    let v = 0;
    for (const [r, g, d] of partials) v += g * Math.sin(TAU * freq * r * t) * env(t, 0.002, decay * d);
    out[start + i] += v * gain;
  }
}

/** A soft FM tone, for synth pulses (alerts) and low bodies. */
function fm(out, at, freq, gain, dur, ratio = 2, index = 1.2, decay = dur / 3, glide = 1) {
  const start = Math.round(at * RATE);
  const len = Math.min(out.length - start, Math.round(dur * RATE));
  let phase = 0;
  for (let i = 0; i < len; i++) {
    const t = i / RATE;
    const f = freq * Math.pow(glide, t / dur);
    phase += TAU * f / RATE;
    const tail = Math.min(1, (len - i) / (0.012 * RATE));
    const mod = index * Math.exp(-t / (decay * 0.8)) * Math.sin(phase * ratio);
    out[start + i] += Math.sin(phase + mod) * env(t, 0.004, decay) * tail * gain;
  }
}

/** Filtered noise ("air"): a band-pass whose centre sweeps from f0 to f1. */
function air(out, at, dur, f0, f1, gain, q = 1.2, shape = 'swell') {
  const start = Math.round(at * RATE);
  const len = Math.min(out.length - start, Math.round(dur * RATE));
  let low = 0, band = 0;
  for (let i = 0; i < len; i++) {
    const x = i / len;
    const f = f0 * Math.pow(f1 / f0, x);
    const k = 2 * Math.sin(Math.PI * Math.min(f, RATE / 6) / RATE);
    const input = rnd() * 2 - 1;
    low += k * band;
    const high = input - low - band / q;
    band += k * high;
    const a = shape === 'swell' ? Math.sin(Math.PI * x) ** 2 : shape === 'rise' ? x * x * (1 - x) * 6.75 : (1 - x) ** 2;
    out[start + i] += band * a * gain;
  }
}

/** Data grains: tiny pings on the scale, spread in time (Data Load / UI Dissolve). */
function grains(out, at, dur, count, gain, { rising = 0, falling = 0, accel = 0, low = 0, high = SCALE.length - 1 } = {}) {
  for (let g = 0; g < count; g++) {
    let x = g / Math.max(1, count - 1);
    if (accel) x = 1 - Math.pow(1 - x, 1 + accel);
    let step = Math.round(low + rnd() * (high - low));
    if (rising) step = Math.round(low + (high - low) * x * rising + rnd() * 2);
    if (falling) step = Math.round(high - (high - low) * x * falling - rnd() * 2);
    step = Math.max(0, Math.min(SCALE.length - 1, step));
    const jitter = (rnd() - 0.5) * 0.012;
    bell(out, at + x * dur + jitter, SCALE[step] * 2, gain * (0.6 + rnd() * 0.4), 0.035 + rnd() * 0.03, 0.4);
  }
}

/** A short transient (the "tick" of a tap). */
function tick(out, at, gain, freq = 3400) {
  const start = Math.round(at * RATE);
  for (let i = 0; i < 0.03 * RATE && start + i < out.length; i++) {
    const t = i / RATE;
    out[start + i] += (Math.sin(TAU * freq * t) * 0.7 + (rnd() * 2 - 1) * 0.3) * Math.exp(-t / 0.0045) * gain;
  }
}

/** Small room (Schroeder): four combs, two all-passes. Returns a wet copy. */
function room(dry, size = 0.6, damp = 0.35) {
  const combs = [1557, 1617, 1491, 1422].map((d) => ({ buf: new Float64Array(Math.round(d * RATE / 44100)), i: 0, low: 0 }));
  const passes = [556, 441].map((d) => ({ buf: new Float64Array(Math.round(d * RATE / 44100)), i: 0 }));
  const wet = new Float64Array(dry.length);
  const fb = 0.7 + size * 0.26;
  for (let n = 0; n < dry.length; n++) {
    let s = 0;
    for (const c of combs) {
      const y = c.buf[c.i];
      c.low = y * (1 - damp) + c.low * damp;
      c.buf[c.i] = dry[n] * 0.12 + c.low * fb;
      c.i = (c.i + 1) % c.buf.length;
      s += y;
    }
    for (const p of passes) {
      const y = p.buf[p.i];
      p.buf[p.i] = s + y * 0.5;
      p.i = (p.i + 1) % p.buf.length;
      s = y - s * 0.5;
    }
    wet[n] = s;
  }
  return wet;
}

/** Gentle high-pass (removes rumble and DC). */
function highpass(x, freq = 120) {
  const a = 1 / (1 + TAU * freq / RATE);
  let px = 0, py = 0;
  for (let i = 0; i < x.length; i++) { const y = a * (py + x[i] - px); px = x[i]; py = y; x[i] = y; }
}

/** Mixes the room in, removes rumble, fades the ends and sets the peak level. */
function finish(source, { peakDb, wet = 0.18, size = 0.55, ring = 0.35 }) {
  // Room for the tail to ring out; the silence is trimmed again below.
  const dry = new Float64Array(source.length + Math.round(ring * RATE));
  dry.set(source);
  const out = Float64Array.from(dry);
  if (wet > 0) { const w = room(dry, size); for (let i = 0; i < out.length; i++) out[i] += w[i] * wet; }
  highpass(out);
  let peak = 0;
  for (const v of out) peak = Math.max(peak, Math.abs(v));
  const g = Math.pow(10, peakDb / 20) / (peak || 1);
  for (let i = 0; i < out.length; i++) out[i] *= g;
  // End where the sound drops below -60 dBFS, with a gentle fade: never a cut-off tail.
  let end = out.length;
  while (end > 0 && Math.abs(out[end - 1]) < 0.001) end--;
  const trimmed = out.slice(0, Math.min(out.length, end + Math.round(0.01 * RATE)));
  const fadeIn = Math.round(0.0015 * RATE), fadeOut = Math.min(trimmed.length >> 2, Math.round(0.08 * RATE));
  for (let i = 0; i < fadeIn; i++) trimmed[i] *= i / fadeIn;
  for (let i = 0; i < fadeOut; i++) trimmed[trimmed.length - 1 - i] *= (i / fadeOut) ** 2;
  return trimmed;
}

function wav(channels) {
  const frames = channels[0].length, ch = channels.length;
  const b = Buffer.alloc(44 + frames * ch * 2);
  b.write('RIFF', 0); b.writeUInt32LE(36 + frames * ch * 2, 4); b.write('WAVE', 8);
  b.write('fmt ', 12); b.writeUInt32LE(16, 16); b.writeUInt16LE(1, 20); b.writeUInt16LE(ch, 22);
  b.writeUInt32LE(RATE, 24); b.writeUInt32LE(RATE * ch * 2, 28); b.writeUInt16LE(ch * 2, 32); b.writeUInt16LE(16, 34);
  b.write('data', 36); b.writeUInt32LE(frames * ch * 2, 40);
  for (let i = 0; i < frames; i++)
    for (let c = 0; c < ch; c++) b.writeInt16LE(Math.max(-32767, Math.min(32767, Math.round(channels[c][i] * 32767))), 44 + (i * ch + c) * 2);
  return b;
}

// ───────── the pack: one sound per kind of action
// Levels: taps sit low (-14 dBFS peak), actions in the middle (-7), what must be
// heard from across the room (alert, reminder, error) a little higher (-5).
const TAP = -14, ACTION = -7, LOUD = -5;

const PACK = {
  // Tap: a glass tick, almost subliminal.
  '01-bouton': () => { const o = buffer(0.06); tick(o, 0, 0.6, 3600); bell(o, 0, N.A6, 0.35, 0.02, 0.3); return finish(o, { peakDb: TAP, wet: 0 }); },
  // Switch on: two rising grains. Switch off: the same, falling and duller.
  '02-interrupteur-actif': () => { const o = buffer(0.14); tick(o, 0, 0.3); bell(o, 0.0, N.A5 * 2, 0.6, 0.03, 0.5); bell(o, 0.045, N.D6 * 2, 0.7, 0.04, 0.5); return finish(o, { peakDb: TAP + 1, wet: 0.08 }); },
  '03-interrupteur-inactif': () => { const o = buffer(0.14); tick(o, 0, 0.25, 2600); bell(o, 0.0, N.D6 * 2, 0.6, 0.03, 0.3); bell(o, 0.045, N.A5 * 2, 0.55, 0.035, 0.2); return finish(o, { peakDb: TAP + 0.5, wet: 0.06 }); },
  // Start (Data Load): air rising, grains climbing, landing on a clear bell.
  '04-reunion-demarrer': () => { const o = buffer(0.75); air(o, 0, 0.34, 900, 6500, 0.5, 1.4, 'rise'); grains(o, 0.02, 0.26, 7, 0.22, { rising: 1, low: 1, high: 8, accel: 0.6 }); bell(o, 0.3, N.D6, 0.9, 0.22); bell(o, 0.3, N.A6, 0.35, 0.18); fm(o, 0.3, N.D4, 0.25, 0.25, 1, 0.4, 0.07); return finish(o, { peakDb: ACTION, ring: 0.12 }); },
  // Stop: the bell first, then the grains falling and dissolving into air.
  '05-reunion-arreter': () => { const o = buffer(0.75); bell(o, 0, N.A5, 0.85, 0.16); bell(o, 0.09, N.D5, 0.9, 0.24); grains(o, 0.12, 0.3, 6, 0.14, { falling: 1, low: 0, high: 7 }); air(o, 0.1, 0.45, 5200, 700, 0.3, 1.1, 'fade'); return finish(o, { peakDb: ACTION }); },
  // Pause: two soft notes stepping down, held by a breath of air.
  '06-reunion-pause': () => { const o = buffer(0.34); bell(o, 0, N.Fs6 / 2 * 1, 0.7, 0.07, 0.4); bell(o, 0.07, N.D5, 0.8, 0.1, 0.4); air(o, 0, 0.22, 3000, 1200, 0.12, 0.9, 'fade'); return finish(o, { peakDb: ACTION - 2, wet: 0.12 }); },
  // Resume: the same two notes, stepping up.
  '07-reunion-reprendre': () => { const o = buffer(0.34); bell(o, 0, N.D5, 0.75, 0.07, 0.5); bell(o, 0.07, N.A5, 0.85, 0.11, 0.6); air(o, 0, 0.18, 1400, 4200, 0.12, 0.9, 'rise'); return finish(o, { peakDb: ACTION - 2, wet: 0.12 }); },
  // Marker: one crystal ping with a short shimmer.
  '08-reunion-repere': () => { const o = buffer(0.36); bell(o, 0, N.E6, 1, 0.09, 1.2); grains(o, 0.03, 0.12, 3, 0.12, { low: 6, high: 9 }); return finish(o, { peakDb: ACTION - 1, wet: 0.16 }); },
  // Note added: a bubble that rises and pops, with two sparks.
  '09-note-ajouter': () => { const o = buffer(0.34); fm(o, 0, N.A5, 0.6, 0.09, 1, 0.8, 0.04, 1.6); bell(o, 0.07, N.D6, 0.8, 0.08); grains(o, 0.1, 0.08, 2, 0.15, { low: 7, high: 9 }); return finish(o, { peakDb: ACTION - 1.5, wet: 0.12 }); },
  // Note edited: a double tick, a little warmer than a tap.
  '10-note-modifier': () => { const o = buffer(0.16); tick(o, 0, 0.4, 3000); bell(o, 0, N.B5 * 2, 0.4, 0.02, 0.3); tick(o, 0.055, 0.35, 3300); bell(o, 0.055, N.D6 * 2, 0.4, 0.025, 0.3); return finish(o, { peakDb: TAP + 2, wet: 0.05 }); },
  // Deleted (UI Dissolve): the note breaks into falling grains and blows away.
  '11-note-supprimer': () => { const o = buffer(0.55); fm(o, 0, N.Fs5, 0.45, 0.12, 1.5, 0.9, 0.05, 0.7); grains(o, 0.03, 0.32, 10, 0.16, { falling: 1, low: 0, high: 8, accel: 0.4 }); air(o, 0.02, 0.42, 6500, 600, 0.35, 1, 'fade'); return finish(o, { peakDb: ACTION - 1 }); },
  // Restored: the dissolve played backwards, grains gathering into a note.
  '12-note-restaurer': () => { const o = buffer(0.55); air(o, 0, 0.34, 600, 6000, 0.3, 1, 'rise'); grains(o, 0, 0.3, 9, 0.15, { rising: 1, low: 0, high: 8, accel: 0.5 }); bell(o, 0.32, N.Fs6 / 2, 0.85, 0.12); return finish(o, { peakDb: ACTION - 1 }); },
  // Task done: a bright major chord, the third and fifth arriving just after.
  '13-tache-terminee': () => { const o = buffer(0.75); bell(o, 0, N.D6, 0.8, 0.2); bell(o, 0.06, N.Fs6, 0.6, 0.2); bell(o, 0.12, N.A6, 0.55, 0.24); grains(o, 0.12, 0.16, 3, 0.1, { low: 8, high: 9 }); return finish(o, { peakDb: ACTION }); },
  // Transcript ready (Data Load, complete): data blips speeding up, then the chord.
  '14-transcription-prete': () => { const o = buffer(1.0); grains(o, 0, 0.42, 12, 0.2, { accel: 1.2, low: 2, high: 9 }); air(o, 0, 0.45, 1500, 5000, 0.12, 1.5, 'rise'); bell(o, 0.44, N.D6, 0.85, 0.24); bell(o, 0.44, N.A6, 0.45, 0.22); bell(o, 0.5, N.Fs6, 0.4, 0.22); return finish(o, { peakDb: ACTION }); },
  // Notification: a two-note glass chime, soft enough to hear twice a day.
  '15-notification': () => { const o = buffer(0.8); bell(o, 0, N.B5, 0.85, 0.2); bell(o, 0.13, N.Fs6, 0.8, 0.28); grains(o, 0.15, 0.1, 2, 0.08, { low: 8, high: 9 }); return finish(o, { peakDb: ACTION + 0.5, wet: 0.22 }); },
  // System Alert: two synth pulses, a fourth apart, clear without being harsh.
  '16-alerte': () => { const o = buffer(0.7); for (const at of [0, 0.2]) { fm(o, at, N.A5, 0.75, 0.16, 2, 1.6, 0.08); fm(o, at, N.D6 * 1.003, 0.35, 0.16, 3, 0.8, 0.06); } air(o, 0, 0.16, 2500, 2500, 0.06, 3); return finish(o, { peakDb: LOUD, wet: 0.12 }); },
  // Error: a low two-step fall with a little grit, short.
  '17-erreur': () => { const o = buffer(0.42); fm(o, 0, N.A4, 0.8, 0.14, 1, 2.2, 0.08); fm(o, 0.12, N.Fs5 / 2, 0.85, 0.22, 1, 2.4, 0.1, 0.94); return finish(o, { peakDb: LOUD - 1, wet: 0.08 }); },
  // Reminder: a three-note figure played twice, the second time softer.
  '18-rappel': () => { const o = buffer(1.25); for (const [at, g] of [[0, 1], [0.5, 0.6]]) { bell(o, at, N.D6, 0.75 * g, 0.16); bell(o, at + 0.11, N.Fs6, 0.7 * g, 0.16); bell(o, at + 0.22, N.A6, 0.8 * g, 0.24); } return finish(o, { peakDb: LOUD, wet: 0.2 }); },
  // Microphone muted: a note that sinks and closes, as if covered by a hand.
  '19-micro-coupe': () => { const o = buffer(0.3); fm(o, 0, N.A5, 0.7, 0.16, 1, 0.5, 0.06, 0.62); bell(o, 0.05, N.D5, 0.45, 0.06, 0.15); air(o, 0, 0.12, 2200, 500, 0.1, 0.8, 'fade'); return finish(o, { peakDb: ACTION - 2, wet: 0.06 }); },
  // Microphone back on: the note opens and rises, a breath of air with it.
  '20-micro-actif': () => { const o = buffer(0.3); fm(o, 0, N.D5, 0.6, 0.12, 1, 0.4, 0.05, 1.5); bell(o, 0.06, N.A5, 0.75, 0.08, 0.8); air(o, 0, 0.14, 700, 3800, 0.1, 0.8, 'rise'); return finish(o, { peakDb: ACTION - 2, wet: 0.08 }); },
  // Screenshot: a glass shutter (open, close) with a flash of grains.
  '21-capture-ecran': () => { const o = buffer(0.4); tick(o, 0, 0.8, 4200); air(o, 0, 0.07, 6000, 3500, 0.5, 2.5, 'fade'); tick(o, 0.055, 0.65, 3000); air(o, 0.055, 0.06, 4500, 2500, 0.35, 2.5, 'fade'); grains(o, 0.09, 0.12, 4, 0.12, { low: 6, high: 9 }); return finish(o, { peakDb: ACTION + 1.5, wet: 0.1 }); },
  // Recording deleted: a longer, lower dissolve than a note, so it is never mistaken for one.
  '22-capture-supprimee': () => { const o = buffer(0.8); fm(o, 0, N.D5, 0.55, 0.22, 1.5, 1, 0.08, 0.6); grains(o, 0.04, 0.5, 14, 0.15, { falling: 1, low: 0, high: 7, accel: 0.3 }); air(o, 0.02, 0.62, 5200, 350, 0.4, 0.9, 'fade'); return finish(o, { peakDb: ACTION - 1 }); },
};

/** The brand sting: air swelling, data grains climbing, then the NoteAI chord, in stereo. */
function intro() {
  const sides = [0, 1].map(() => buffer(2.6));
  seed = 0x1a7e0;
  for (const [c, o] of sides.entries()) {
    seed = 0x1a7e0 + c * 977; // a different grain pattern per ear: width without phase tricks
    air(o, 0, 1.0, 400, 7000, 0.35, 1.3, 'rise');
    fm(o, 0.05, N.D4 / 2 * 1, 0.35, 1.0, 1, 0.3, 0.6, 2);
    grains(o, 0.12, 0.8, 16, 0.16, { rising: 1, low: 0, high: 9, accel: 0.8 });
    const at = 0.92;
    fm(o, at, N.D4, 0.45, 1.4, 1, 0.5, 0.45);
    bell(o, at, N.D5, 0.7, 0.5);
    bell(o, at + 0.02 + c * 0.01, N.A5, 0.55, 0.5);
    bell(o, at + 0.05, N.E6, 0.4, 0.45);
    bell(o, at + 0.08 + (1 - c) * 0.012, N.Fs6, 0.45, 0.5);
    bell(o, at + 0.14, N.D7, 0.18, 0.35);
    grains(o, at + 0.05, 0.6, 8, 0.07, { low: 6, high: 9 });
  }
  const done = sides.map((o) => finish(o, { peakDb: -3, wet: 0.3, size: 0.8, ring: 0.9 }));
  // Both ears the same length (each was trimmed on its own).
  const len = Math.max(...done.map((o) => o.length));
  return done.map((o) => { const x = new Float64Array(len); x.set(o); return x; });
}

const TARGETS = ['mobile/sounds', 'mobile/app/assets/sounds', 'web/public/apercu/sounds'];
for (const dir of TARGETS) mkdirSync(join(ROOT, dir), { recursive: true });
for (const [id, make] of Object.entries(PACK)) {
  seed = [...id].reduce((h, ch) => (h * 31 + ch.charCodeAt(0)) >>> 0, 7);
  const file = wav([make()]);
  for (const dir of TARGETS) writeFileSync(join(ROOT, dir, `${id}.wav`), file);
}
writeFileSync(join(ROOT, 'web/public/noteai-intro.wav'), wav(intro()));
console.log(`${Object.keys(PACK).length} sons et l’intro écrits dans ${TARGETS.join(', ')} et web/public.`);
