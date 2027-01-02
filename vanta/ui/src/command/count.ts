// How much a command, a setting or a Space counts because it was used.
const DAY = 86_400_000;
/** How often, where a use counts half after two weeks; and when last. */
export type Used = Record<string, [weight: number, last: number]>;

const faded = ([weight, last]: [number, number], now: number) => weight * 2 ** (-(now - last) / (14 * DAY));
export function count(used: Used, id: string, now: number): Used {
  const next: Used = { ...used, [id]: [(used[id] ? faded(used[id], now) : 0) + 1, now] };
  // What counts for nothing any more would stay for ever.
  for (const [key, value] of Object.entries(next)) if (faded(value, now) < 0.05) delete next[key];
  return next;
}
/** How much it is worth when two things fit equally well: up to 260 of the 2000 a perfect match has. */
export const worth = (used: Used, id: string, now: number) => (used[id] ? Math.min(260, 90 * Math.log2(1 + faded(used[id], now))) : 0);
