// Where the assistant's circle is in each of its sizes, and where it goes when it is thrown. Pixels of the window.

/** In the bar, floating with its actions round it, waiting at an edge, a panel, the whole window under the bar. */
export type Size = "bar" | "ring" | "parked" | "panel" | "window";
/** What is moved from one size to the next. `ox`, `oy`, `os`: the dial's middle and size inside. `keys`, `words`: how much of
 * these is there, 0 to 1. */
export const PARTS = ["x", "y", "w", "h", "r", "ox", "oy", "os", "keys", "words"] as const;
export type Shape = Record<(typeof PARTS)[number], number>;
export interface Room {
  width: number;
  height: number;
  /** Where the bar ends. */
  top: number;
}
/** Where the person has put it. */
export interface Put {
  /** The ring's middle. */
  ring?: [x: number, y: number];
  edge: "left" | "right";
  /** The panel's upper left corner. */
  panel?: [x: number, y: number];
}

export const RING = 244, KEY = 42, REACH = 94, PARKED = 66;
/** The dial and the words don't move further apart than in a window this wide. dial.css counts with it too. */
const WIDE = 1640;
const GAP = 8, between = (v: number, least: number, most: number) => Math.max(least, Math.min(Math.max(least, most), v));
const round = (x: number, y: number, size: number, dial: number, keys: number): Shape => ({ x: x - size / 2, y: y - size / 2, w: size, h: size, r: size / 2, ox: size / 2, oy: size / 2, os: dial, keys, words: 0 });

/** `home`: the middle of its key in the bar. Without one it goes out of sight upwards. */
export function shapeOf(size: Size, { width, height, top }: Room, put: Put, home: readonly [number, number] | null): Shape {
  const [x, y] = put.ring ?? [width - RING / 2 - 30, height * 0.36];
  if (size === "bar") return round(...(home ?? [width - 40, -40]), 28, 20, 0);
  if (size === "ring") return round(between(x, RING / 2 + GAP, width - RING / 2 - GAP), between(y, RING / 2 + GAP, height - RING / 2 - GAP), RING, 124, 1);
  if (size === "parked") return round(put.edge === "left" ? PARKED / 2 + 10 : width - PARKED / 2 - 10, between(y, top + PARKED / 2 + GAP, height - PARKED / 2 - 20), PARKED, 56, 0);
  if (size === "panel") {
    const w = Math.min(392, width - 2 * GAP), h = Math.min(680, height - top - 2 * GAP), [left, from] = put.panel ?? [width - w - 14, top + GAP];
    return { x: between(left, GAP, width - w - GAP), y: between(from, GAP, height - h - GAP), w, h, r: 14, ox: 66, oy: 66, os: 92, keys: 0, words: 1 };
  }
  const w = width - 12, h = height - top - 6, wide = isWide(width);
  return { x: 6, y: top, w, h, r: 10, ox: wide ? Math.round(w / 2 - Math.min(w, WIDE) * 0.23) : w / 2, oy: wide ? Math.round(h * 0.44) : 104, os: wide ? Math.round(Math.min(340, h * 0.48, w * 0.36)) : 150, keys: 0, words: 1 };
}
/** Room for the dial and the words side by side. */
export const isWide = (width: number) => width > 772;

/** Let go at this speed it flies on for a fifth of a second, and an edge holds it. */
export function thrown(now: Size, at: Pick<Shape, "x" | "y" | "w" | "h">, speed: readonly [number, number], width: number, put: Put): { size: Size; put: Put } {
  const x = at.x + speed[0] * 0.2, y = at.y + speed[1] * 0.2;
  if (now === "panel") return { size: now, put: { ...put, panel: [x < 60 ? 14 : x + at.w > width - 60 ? width - at.w - 14 : x, y] } };
  const middle = x + at.w / 2, edge = middle < 84 ? "left" : middle > width - 84 ? "right" : null, ring: [number, number] = [middle, y + at.h / 2];
  return edge ? { size: "parked", put: { ...put, ring, edge } } : { size: "ring", put: { ...put, ring } };
}
/** Where the nth of its actions stands, as a direction from the middle. An even number leaves the top free, and an odd one too. */
export const direction = (i: number, of: number) => ((i - 0.5) / of) * 2 * Math.PI;
/** The same direction, by the shorter way from where it points now. */
export const nearest = (to: number, from: number) => from + Math.atan2(Math.sin(to - from), Math.cos(to - from));
