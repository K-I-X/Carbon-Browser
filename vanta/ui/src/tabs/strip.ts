// How wide each tab along the top is: titles or nothing. The tabs used last keep their words, the rest step back to their
// icon rather than show three letters.

export interface Item {
  id: string;
  /** When it was used last. The one in front is the newest. */
  used: number;
  active?: boolean;
  /** Its own width and no other: a folder's name, a split. */
  fixed?: number;
  /** Besides its icon: a sound, say. */
  extra?: number;
}
export const BARE = 34, TITLED = 96, WIDE = 200, ACTIVE = 190, ACTIVE_LEAST = 120;

/** `room`: for all of them together, gaps taken off. When even the icons don't fit, the strip scrolls. */
export function widths(items: readonly Item[], room: number): Map<string, number> {
  const wide = new Map<string, number>(), bare = (i: Item) => i.fixed ?? BARE + (i.extra ?? 0);
  let left = room;
  for (const i of items) {
    wide.set(i.id, bare(i));
    left -= bare(i);
  }
  const loose = items.filter((i) => i.fixed === undefined).sort((a, b) => Number(!!b.active) - Number(!!a.active) || b.used - a.used);
  const front = loose[0]?.active ? loose.shift() : undefined;
  if (front) {
    const more = Math.max(ACTIVE_LEAST, Math.min(ACTIVE, left + bare(front))) - bare(front);
    wide.set(front.id, bare(front) + more);
    left -= more;
  }
  const titled: Item[] = [];
  for (const i of loose) {
    if (left < TITLED - BARE) break;
    titled.push(i);
    left -= TITLED - BARE;
  }
  // What is left is shared out, and no tab is wider than it needs to be.
  const each = Math.floor(Math.max(0, Math.min((WIDE - TITLED), titled.length ? left / titled.length : 0)));
  for (const i of titled) wide.set(i.id, TITLED + (i.extra ?? 0) + each);
  return wide;
}
