// The film's sound, made here and now: metal drawn past from left to right, filings ringing as they gather, a low stroke and
// a bell when the point lands, and a quiet fifth under the name. Only for people who have sound on.
import { CUE } from "./film";

/** Plays from a moment in the film on. Returns how to stop. */
export function play(from: number): () => void {
  const audio = new AudioContext(), zero = audio.currentTime + 0.03 - from;
  const at = (seconds: number) => Math.max(audio.currentTime, zero + seconds);
  const out = new GainNode(audio, { gain: 0.75 });
  out.connect(new DynamicsCompressorNode(audio, { threshold: -14, ratio: 6 })).connect(audio.destination);

  // The room: two seconds of noise dying away.
  const noise = (seconds: number, shape: (x: number) => number) => {
    const buffer = audio.createBuffer(2, audio.sampleRate * seconds, audio.sampleRate);
    for (const side of [0, 1]) buffer.getChannelData(side).forEach((_, i, all) => (all[i] = (Math.random() * 2 - 1) * shape(i / all.length)));
    return buffer;
  };
  const hall = new ConvolverNode(audio, { buffer: noise(2.2, (x) => (1 - x) ** 4) }), wet = new GainNode(audio, { gain: 0.5 });
  hall.connect(wet).connect(out);

  /** A tone that is struck and rings out. Times already past are left out. */
  const ring = (when: number, pitch: number, loud: number, length: number, side = 0) => {
    if (when < from) return;
    const tone = new OscillatorNode(audio, { frequency: pitch }), level = new GainNode(audio, { gain: 0 }), pan = new StereoPannerNode(audio, { pan: side });
    level.gain.setValueAtTime(0, at(when));
    level.gain.linearRampToValueAtTime(loud, at(when) + 0.004);
    level.gain.exponentialRampToValueAtTime(0.0001, at(when) + length);
    tone.connect(level).connect(pan);
    pan.connect(out);
    pan.connect(hall);
    tone.start(at(when));
    tone.stop(at(when) + length);
  };

  const gone = CUE.streak + CUE.across + 0.3;
  if (from < gone) {
    const air = new AudioBufferSourceNode(audio, { buffer: noise(2, () => 1), loop: true });
    const band = new BiquadFilterNode(audio, { type: "bandpass", Q: 5, frequency: 300 }), level = new GainNode(audio, { gain: 0 }), pan = new StereoPannerNode(audio, { pan: -0.9 });
    const middle = (CUE.streak + gone) / 2;
    level.gain.setValueAtTime(0.0001, at(CUE.streak - 0.2));
    level.gain.exponentialRampToValueAtTime(1.7, at(middle));
    level.gain.exponentialRampToValueAtTime(0.0001, at(gone));
    band.frequency.setValueAtTime(260, at(CUE.streak));
    band.frequency.exponentialRampToValueAtTime(2400, at(middle));
    band.frequency.exponentialRampToValueAtTime(700, at(gone));
    pan.pan.setValueAtTime(-0.9, at(CUE.streak));
    pan.pan.linearRampToValueAtTime(0.9, at(gone));
    air.connect(band).connect(level).connect(pan);
    pan.connect(out);
    pan.connect(hall);
    air.start(at(CUE.streak - 0.2));
    air.stop(at(gone));
  }
  // More and more filings, each a tiny bar of steel.
  for (let i = 0; i < 130; i++) {
    const x = Math.random() ** 0.55;
    ring(0.7 + x * (CUE.whole - 0.75), 2100 + Math.random() * 5200, 0.012 + 0.03 * x * Math.random(), 0.05 + Math.random() * 0.22, (Math.random() * 2 - 1) * (1 - x * 0.8));
  }
  ring(CUE.land, 55, 0.5, 1.6);
  ring(CUE.land, 110, 0.12, 0.7);
  // A bar's own overtones, which are not whole multiples: that is what makes it metal.
  for (const [part, loud, length] of [[1, 0.16, 3], [2.76, 0.07, 2.1], [5.4, 0.035, 1.2], [8.93, 0.014, 0.6]] as const) ring(CUE.whole, 392 * part, loud, length);
  for (const [i, pitch] of [98, 147, 196, 293.7].entries()) ring(CUE.name + i * 0.06, pitch, 0.07, 3.2, (i - 1.5) / 3);

  return () => {
    out.gain.setTargetAtTime(0, audio.currentTime, 0.08);
    setTimeout(() => void audio.close(), 500);
  };
}
