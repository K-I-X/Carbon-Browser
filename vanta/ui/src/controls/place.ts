// Where a menu, popover or tooltip goes. Only arithmetic, so it is tested without a window.
import type { Rect } from "../api/gen/Rect";

export type Side = "below" | "above" | "right" | "left";
export type Align = "start" | "center" | "end";
export interface Spot {
  x: number;
  y: number;
  side: Side;
  /** It scrolls when it is taller than this. */
  height: number;
}

const EDGE = 6;
const other = { below: "above", above: "below", right: "left", left: "right" } as const;

/** Beside `anchor`, on the other side when it doesn't fit there, and never outside the window. */
export function place(anchor: Rect, size: { w: number; h: number }, room: { w: number; h: number }, side: Side, align: Align, gap: number): Spot {
  const space = { below: room.h - anchor.y - anchor.h, above: anchor.y, right: room.w - anchor.x - anchor.w, left: anchor.x };
  const upright = side === "below" || side === "above";
  const needs = (upright ? size.h : size.w) + gap + EDGE;
  if (space[side] < needs && space[other[side]] > space[side]) side = other[side];
  const height = Math.max(80, upright ? space[side] - gap - EDGE : room.h - 2 * EDGE);
  const h = Math.min(size.h, height);

  // Along the anchor: a menu that would leave the window lines up with the anchor's other end, and only then slides.
  const along = (from: number, length: number, own: number, most: number) => {
    const at = { start: from, center: from + (length - own) / 2, end: from + length - own };
    const fits = (x: number) => x >= EDGE && x + own <= most - EDGE;
    const turned = align === "start" ? at.end : at.start;
    return fits(at[align]) ? at[align] : align !== "center" && fits(turned) ? turned : Math.max(EDGE, Math.min(at[align], most - own - EDGE));
  };
  const beside = { below: anchor.y + anchor.h + gap, above: anchor.y - gap - h, right: anchor.x + anchor.w + gap, left: anchor.x - gap - size.w }[side];
  const spot = upright
    ? { x: along(anchor.x, anchor.w, size.w, room.w), y: beside }
    : { x: Math.max(EDGE, Math.min(beside, room.w - size.w - EDGE)), y: along(anchor.y, anchor.h, h, room.h) };
  return { ...spot, side, height };
}

/** Is the mouse on its way from `from` to the open submenu? Then the lines it crosses don't take over. */
export function heading(from: { x: number; y: number }, to: { x: number; y: number }, menu: Rect): boolean {
  const near = menu.x >= from.x ? menu.x : menu.x + menu.w;
  if (near === from.x) return true;
  const share = (to.x - from.x) / (near - from.x);
  // Inside the triangle between where it was and the submenu's near edge, and really moving towards it.
  return share > 0 && share <= 1 && to.y >= from.y + (menu.y - from.y) * share - 4 && to.y <= from.y + (menu.y + menu.h - from.y) * share + 4;
}
