// Keeps text readable on any wallpaper: looks at the small copy of what lies behind it and answers with the least shade
// that is enough, as `--shade` on the element (see wallpaper.css).
import { contrast, mix } from "../look/theme.ts";
import type { Ground } from "./stage.ts";

/** The first part of `shade` over the brightest or darkest spots that lets `ink` be read at `ratio`. */
export function shadeFor(spots: readonly string[], ink: string, shade: string, ratio: number): number {
  const hardest = spots.reduce((a, b) => (contrast(ink, a) < contrast(ink, b) ? a : b), shade);
  for (let share = 0; share < 1; share += 0.04) if (contrast(ink, mix(hardest, shade, share)) >= ratio) return share;
  return 1;
}

const HEX = (r: number, g: number, b: number) => `#${((1 << 24) | (r << 16) | (g << 8) | b).toString(16).slice(1)}`;
/** The colours in a part of the picture. `x` to `h` in parts of its size. */
export function spots({ w, h, data }: Ground, box: { x: number; y: number; w: number; h: number }): string[] {
  const found = new Set<string>(), clamp = (v: number, most: number) => Math.max(0, Math.min(most - 1, v));
  for (let j = clamp(Math.floor(box.y * h), h); j <= clamp(Math.floor((box.y + box.h) * h), h); j++)
    for (let i = clamp(Math.floor(box.x * w), w); i <= clamp(Math.floor((box.x + box.w) * w), w); i++) {
      const at = (j * w + i) * 4;
      found.add(HEX(data[at]!, data[at + 1]!, data[at + 2]!));
    }
  return [...found];
}

/** A computed colour: `rgb(9, 9, 11)`, or as it was written. */
function hexOf(color: string) {
  const [, r, g, b] = /^rgba?\((\d+), (\d+), (\d+)/.exec(color) ?? [];
  return r ? HEX(+r, +g!, +b!) : /^#[0-9a-f]{6}$/i.test(color) ? color : null;
}

let ground: Ground | null = null, place: HTMLElement | null = null, least = 0;
const texts = new Set<HTMLElement>();
function judge(element: HTMLElement) {
  if (!ground || !place) return element.style.setProperty("--shade", "0");
  const own = element.getBoundingClientRect(), all = place.getBoundingClientRect(), style = getComputedStyle(element);
  if (!own.width || !all.width) return;
  const ink = hexOf(style.color), shade = hexOf(style.getPropertyValue("--page").trim());
  if (!ink || !shade) return;
  // Large figures need less, as in WCAG.
  const ratio = parseFloat(style.fontSize) >= 24 ? 3.2 : 4.7;
  const box = { x: (own.left - all.left) / all.width, y: (own.top - all.top) / all.height, w: own.width / all.width, h: own.height / all.height };
  element.style.setProperty("--shade", Math.max(least, shadeFor(spots(ground, box), ink, shade, ratio)).toFixed(2));
}
/** What the wallpaper looks like now, and the least shade words on it always get. */
export function behind(now: Ground | null, where: HTMLElement, busy = 0) {
  [ground, place, least] = [now, where, busy];
  texts.forEach(judge);
}
/** A ref for anything with text that lies directly on the wallpaper. Put `data-ground` on it too. */
export function onWallpaper(element: HTMLElement) {
  texts.add(element);
  const size = new ResizeObserver(() => judge(element));
  size.observe(element);
  return () => (size.disconnect(), void texts.delete(element));
}
