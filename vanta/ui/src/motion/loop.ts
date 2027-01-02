// The one frame loop. It runs while somebody has something to move, and stops by itself.

/** Gets the seconds since the last frame. Return true to be called again next frame. */
export type Step = (seconds: number, now: number) => boolean;
// Measuring comes before writing in every frame, or each write would make the next measurement lay the page out again.
// Canvases come last, so they show this frame's light and not the last one's.
const phases = { measure: new Set<Step>(), move: new Set<Step>(), draw: new Set<Step>() };
const all = Object.values(phases);
let frame = 0, last = 0, usual = 1 / 60;

function tick(now: number) {
  // The first frame of a movement already moves, by a usual frame's worth, so nothing starts a frame late.
  const seconds = last ? Math.min(0.1, Math.max(0.001, (now - last) / 1000)) : usual;
  if (last && seconds < 0.05) usual += (seconds - usual) * 0.1;
  last = now;
  for (const set of all) for (const step of [...set]) if (set.has(step) && !step(seconds, now)) set.delete(step);
  frame = busy() ? requestAnimationFrame(tick) : 0;
  if (!frame) last = 0;
}
/** Calls `step` every frame until it returns false. Asking twice is the same as asking once. */
export function run(step: Step, phase: keyof typeof phases = "move") {
  phases[phase].add(step);
  frame ||= requestAnimationFrame(tick);
}
export function halt(step: Step) {
  for (const set of all) set.delete(step);
}
/** Is anything moving? For tests and the play page. */
export const busy = () => all.reduce((sum, set) => sum + set.size, 0);
