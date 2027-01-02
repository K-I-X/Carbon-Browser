// The one frame loop. It runs while somebody has something to move, and stops by itself.

/** Gets the seconds since the last frame. Return true to be called again next frame. */
export type Step = (seconds: number, now: number) => boolean;
// Measuring comes before writing in every frame, or each write would make the next measurement lay the page out again.
const looking = new Set<Step>(), moving = new Set<Step>();
let frame = 0, last = 0, usual = 1 / 60;

function tick(now: number) {
  // The first frame of a movement already moves, by a usual frame's worth, so nothing starts a frame late.
  const seconds = last ? Math.min(0.1, Math.max(0.001, (now - last) / 1000)) : usual;
  if (last && seconds < 0.05) usual += (seconds - usual) * 0.1;
  last = now;
  for (const set of [looking, moving]) for (const step of [...set]) if (set.has(step) && !step(seconds, now)) set.delete(step);
  frame = looking.size + moving.size ? requestAnimationFrame(tick) : 0;
  if (!frame) last = 0;
}
/** Calls `step` every frame until it returns false. Asking twice is the same as asking once. */
export function run(step: Step, first = false) {
  (first ? looking : moving).add(step);
  frame ||= requestAnimationFrame(tick);
}
export function halt(step: Step) {
  looking.delete(step);
  moving.delete(step);
}
/** Is anything moving? For tests and the play page. */
export const busy = () => looking.size + moving.size;
