// The arithmetic of a dragged row: which gap it is over, and how far the others step aside. No page needed.
import type { Box } from "./moves.ts";

export type Axis = "x" | "y" | "both";
export interface Slots {
  /** Where the card would lie if it were put before item k; the last one is after all items. */
  at: Box[];
  /** How far item i has to move when the card is put before item k. */
  aside(i: number, k: number): { x: number; y: number };
}

/** `boxes`: the other rows as they are laid out now. `held`: the lifted one. `home`: its index when it is from this list. */
export function slots(boxes: readonly Box[], held: Box, home: number | null, axis: Axis): Slots {
  if (axis === "both") {
    // A grid of equal places: everything between the old and the new place moves on by one.
    const cells = [...boxes];
    if (home !== null) cells.splice(home, 0, held);
    const last = cells.at(-1) ?? held, step = cells[1] && cells[0] ? { x: cells[1].x - cells[0].x, y: cells[1].y - cells[0].y } : { x: last.w, y: 0 };
    if (home === null) {
      const width = Math.max(...cells.map((c) => c.x + c.w)), next = last.x + step.x + last.w > width + 1 && cells.length > 1;
      cells.push(next ? { ...last, x: cells[0]!.x, y: last.y + last.h } : { ...last, x: last.x + step.x, y: last.y });
    }
    return {
      at: cells,
      aside(i, k) {
        const from = boxes[i]!, to = cells[i >= k ? i + 1 : i]!;
        return { x: to.x - from.x, y: to.y - from.y };
      },
    };
  }
  const start = axis, size = axis === "x" ? "w" : "h";
  const all = [...boxes];
  if (home !== null) all.splice(home, 0, held);
  // The gap between rows, from two neighbours that really lie next to each other.
  let gap = 0;
  for (let i = 1; i < all.length; i++) {
    const g = all[i]![start] - all[i - 1]![start] - all[i - 1]![size];
    if (g >= 0) { gap = g; break; }
  }
  const pitch = held[size] + gap;
  const closed = boxes.map((b, i) => b[start] - (home !== null && i >= home ? pitch : 0));
  const first = boxes[0] ?? held, end = boxes.length ? closed.at(-1)! + boxes.at(-1)![size] + gap : held[start];
  const at = [...closed, home === null && !boxes.length ? 0 : end].map((v) => ({ ...held, x: axis === "x" ? v : first.x, y: axis === "y" ? v : first.y }));
  return {
    at,
    aside(i, k) {
      const by = closed[i]! + (i >= k ? pitch : 0) - boxes[i]![start];
      return axis === "x" ? { x: by, y: 0 } : { x: 0, y: by };
    },
  };
}

/** The gap nearest to where the card is. `now` is kept until another one is clearly nearer, so it never flickers. */
export function nearest(at: readonly Box[], x: number, y: number, axis: Axis, now: number | null): number {
  const far = (b: Box) => (axis === "y" ? Math.abs(b.y + b.h / 2 - y) : axis === "x" ? Math.abs(b.x + b.w / 2 - x) : Math.hypot(b.x + b.w / 2 - x, b.y + b.h / 2 - y));
  let best = 0;
  for (let k = 1; k < at.length; k++) if (far(at[k]!) < far(at[best]!)) best = k;
  return now !== null && at[now] && far(at[now]!) < far(at[best]!) + 3 ? now : best;
}

/** Pixels a second a list scrolls by itself when the pointer is `from` and `to` its edges. Faster the nearer. */
export function edge(at: number, from: number, to: number, zone = 44): number {
  const reach = Math.min(zone, (to - from) / 3), before = from + reach - at, after = at - (to - reach);
  const push = (d: number) => Math.min(1.5, d / reach) ** 2 * 620;
  return before > 0 ? -push(before) : after > 0 ? push(after) : 0;
}
