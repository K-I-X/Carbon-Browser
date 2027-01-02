// The shapes a split can have: where its pages are, where the lines between them, and what dropping a tab on the page area
// makes. All places are parts of the area, 0 to 1. Only arithmetic, so it is tested without a window.
import type { Split } from "../api/gen/Split";
import type { SplitShape } from "../api/gen/SplitShape";

export interface Part {
  x: number;
  y: number;
  w: number;
  h: number;
}
type Cut = Pick<Split, "shape" | "at">;
export const WHOLE: Part = { x: 0, y: 0, w: 1, h: 1 };

const along = (shape: "columns" | "rows", from: number, to: number): Part => (shape === "columns" ? { x: from, y: 0, w: to - from, h: 1 } : { x: 0, y: from, w: 1, h: to - from });
/** The place of each page, in the order of the split's tabs. */
export function parts({ shape, at }: Cut, count: number): Part[] {
  if (count < 2) return [WHOLE];
  const [a = 0.5, b = 0.5] = at;
  if (shape === "columns" || shape === "rows") {
    const cuts = [0, ...at.slice(0, count - 1), 1];
    return Array.from({ length: count }, (_, i) => along(shape, cuts[i]!, cuts[i + 1]!));
  }
  if (shape === "mainLeft") return [{ x: 0, y: 0, w: a, h: 1 }, { x: a, y: 0, w: 1 - a, h: b }, { x: a, y: b, w: 1 - a, h: 1 - b }];
  return [{ x: 0, y: 0, w: a, h: b }, { x: a, y: 0, w: 1 - a, h: b }, { x: 0, y: b, w: a, h: 1 - b }, { x: a, y: b, w: 1 - a, h: 1 - b }];
}

/** A line that can be dragged. `i` is its number in `at`; it crosses the area along `axis`, from `from` to `to`. */
export interface Line {
  i: number;
  /** The way it is dragged. */
  axis: "x" | "y";
  at: number;
  from: number;
  to: number;
}
export function lines({ shape, at }: Cut, count: number): Line[] {
  const [a = 0.5, b = 0.5] = at;
  if (count < 2) return [];
  if (shape === "columns" || shape === "rows") return at.slice(0, count - 1).map((v, i) => ({ i, axis: shape === "columns" ? "x" : "y", at: v, from: 0, to: 1 }));
  return [{ i: 0, axis: "x", at: a, from: 0, to: 1 }, { i: 1, axis: "y", at: b, from: shape === "mainLeft" ? a : 0, to: 1 }];
}
export const even = (shape: SplitShape, count: number) => (count === 3 && (shape === "columns" || shape === "rows") ? [1 / 3, 2 / 3] : count === 2 ? [0.5] : [0.5, 0.5]);
/** Where a line goes when it is dragged to `to`: it keeps away from its neighbours and catches in the even places. */
export function drag(split: Cut, count: number, i: number, to: number, snap = true): number[] {
  const row = split.shape === "columns" || split.shape === "rows", own = [...split.at], least = 0.15;
  const from = row && i > 0 ? own[i - 1]! : 0, end = row && i < count - 2 ? own[i + 1]! : 1;
  const catches = snap ? [...even(split.shape, count), 0.5, 1 / 3, 2 / 3, (from + end) / 2] : [];
  const wanted = catches.find((c) => Math.abs(c - to) < 0.014) ?? to;
  own[i] = Math.max(from + least, Math.min(end - least, wanted));
  return own;
}

/** What letting go of `tab` at x, y (parts of the area) makes of what is shown. Nothing: it simply opens there. */
export interface Plan {
  tabs: string[];
  shape: SplitShape;
  at: number[];
}
export function plan(shown: readonly string[], now: Cut | undefined, tab: string, x: number, y: number): Plan | null {
  // A tab that is already in the split is taken out first, so it can change its place.
  const rest = shown.filter((t) => t !== tab), was = shown.indexOf(tab);
  if (!rest.length) return null;
  const near = { left: x, right: 1 - x, top: y * 1.25, bottom: (1 - y) * 1.25 };
  const [edge, far] = (Object.entries(near) as [keyof typeof near, number][]).sort(([, a], [, b]) => a - b)[0]!;
  const make = (tabs: string[], shape: SplitShape): Plan => ({ tabs, shape, at: even(shape, tabs.length) });
  const first = edge === "left" || edge === "top";
  if (rest.length === 1) return far > 0.32 ? null : make(first ? [tab, rest[0]!] : [rest[0]!, tab], edge === "left" || edge === "right" ? "columns" : "rows");
  const shape = now?.shape ?? "columns";
  if (rest.length === 2) {
    const [a, b] = rest as [string, string], upright = shape === "rows";
    // Right at an edge it becomes a third in the row. Over the right page's upper or lower part that page is shared.
    const p = upright ? y : x, q = upright ? x : y;
    if (!upright && x > 0.5 && x < 0.9 && (q < 0.35 || q > 0.65)) return make(q < 0.35 ? [a, tab, b] : [a, b, tab], "mainLeft");
    const k = p < 0.28 ? 0 : p > 0.72 ? 2 : Math.abs(p - 0.5) < 0.14 ? 1 : -1;
    return k < 0 ? null : make(rest.toSpliced(k, 0, tab), upright ? "rows" : "columns");
  }
  const corner = (y > 0.5 ? 2 : 0) + (x > 0.5 ? 1 : 0);
  if (rest.length === 3) {
    if (was >= 0) return make(shown.with(was, shown[corner]!).with(corner, tab), "grid");
    return make(rest.toSpliced(corner, 0, tab), "grid");
  }
  return make(rest.with(corner, tab), "grid");
}
