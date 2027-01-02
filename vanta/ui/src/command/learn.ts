// What a person uses, so that Ctrl+K puts it first. Only commands, settings and Spaces are remembered, never an address or a
// title, and nothing at all in a Ghost window. It stays in the interface's own storage on this computer.
import { win } from "../state/store";

const KEY = "vanta.used", DAY = 86_400_000;
/** How often, where a use counts half after two weeks; and when last. */
type Used = Record<string, [weight: number, last: number]>;

const faded = ([weight, last]: [number, number], now: number) => weight * 2 ** (-(now - last) / (14 * DAY));
export function count(used: Used, id: string, now: number): Used {
  const next: Used = { ...used, [id]: [(used[id] ? faded(used[id], now) : 0) + 1, now] };
  // What counts for nothing any more would stay for ever.
  for (const [key, value] of Object.entries(next)) if (faded(value, now) < 0.05) delete next[key];
  return next;
}
/** How much it is worth when two things fit equally well: up to 260 of the 2000 a perfect match has. */
export const worth = (used: Used, id: string, now: number) => (used[id] ? Math.min(260, 90 * Math.log2(1 + faded(used[id], now))) : 0);

function read(): Used {
  try {
    const kept: unknown = JSON.parse(localStorage.getItem(KEY) ?? "{}");
    return Object.fromEntries(Object.entries(kept as Used).filter(([, v]) => Array.isArray(v) && v.length === 2 && v.every(Number.isFinite)));
  } catch {
    return {};
  }
}
let now: Used | undefined;
export const used = () => (now ??= typeof localStorage === "undefined" ? {} : read());
export function learn(id: string) {
  if (win.value?.ghost) return;
  // Read again: another window may have learnt something meanwhile.
  now = count(read(), id, Date.now());
  try {
    localStorage.setItem(KEY, JSON.stringify(now));
  } catch {
    // Full or not allowed: then it is known only until the window closes.
  }
}
/** For "forget what Ctrl+K learnt". */
export function forget() {
  now = {};
  localStorage.removeItem(KEY);
}
