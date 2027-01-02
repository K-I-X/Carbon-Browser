// Keeps text readable on any wallpaper: looks at the small copy of what lies behind it and answers with the least shade
// that is enough, as `--shade` on the element (see wallpaper.css).
import { contrast, mix } from "../look/theme.ts";
import type { Ground, Stage, Words } from "./stage.ts";

/** The least part of `shade` over these spots that lets `ink` be read on all of them at `ratio`. */
export function shadeFor(spots: readonly string[], ink: string, shade: string, ratio: number): number {
  // Between the brightest and the darkest lie all the others, if both end up on the same side of the ink.
  const light = (c: string) => contrast(c, "#000000"), ends = [spots.reduce((a, b) => (light(a) > light(b) ? a : b), shade), spots.reduce((a, b) => (light(a) < light(b) ? a : b), shade)];
  for (let share = 0; share < 1; share += 0.04) {
    const [high, low] = ends.map((c) => mix(c, shade, share)) as [string, string];
    if (contrast(ink, high) >= ratio && contrast(ink, low) >= ratio && light(high) < light(ink) === light(low) < light(ink)) return share;
  }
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

/** How bright the ground may be at most behind light ink, or has to be at least behind dark ink, 0 to 1. */
export function limitFor(ink: string, ratio: number): { limit: number; light: boolean } {
  // WCAG's contrast against black is (L + 0.05) / 0.05, which gives the ink's own light back.
  const own = contrast(ink, "#000000") * 0.05, dark = own / ratio - 0.05, light = own * ratio - 0.05;
  return own > 0.3 ? { limit: Math.max(0.004, dark), light: true } : { limit: Math.min(0.97, light), light: false };
}

/** A picture that the browser won't let us look at: it may be white or black anywhere. */
export const ANY = "any";
let ground: Ground | typeof ANY | null = null, place: HTMLElement | null = null, stage: Stage | null = null;
/** In glass, with something to spare for the light on its own surface. */
const IN_GLASS = 5.2;
const texts = new Set<HTMLElement>();
/** Large figures need less, as in WCAG. */
const wanted = (style: CSSStyleDeclaration) => (parseFloat(style.fontSize) >= 24 ? 3.2 : 4.7);
/** Every ink in a group of words, with the contrast it needs: the hardest of them decides. */
const inks = (element: HTMLElement) =>
  [element, ...element.querySelectorAll<HTMLElement>("*")].flatMap((e) => {
    const style = getComputedStyle(e), ink = hexOf(style.color);
    return ink ? [{ ink, ratio: wanted(style) }] : [];
  });

/** Half of what is behind glass is the glass itself, so behind it there may be more light. */
function through(style: CSSStyleDeclaration) {
  const own = hexOf(style.getPropertyValue("--ink2").trim()) ?? "#97979f", well = hexOf(style.getPropertyValue("--well").trim()) ?? "#060608", { limit, light } = limitFor(own, IN_GLASS);
  const seen = 2 * limit ** (1 / 2.2) - ((contrast(well, "#000000") - 1) * 0.05) ** (1 / 2.2);
  return { light, limit: Math.max(0.004, Math.min(0.97, seen)) ** 2.2 };
}
/** A scene is told where the words are and holds its own light back there (see `held` in scene.ts): a beam that passes
 * behind a word grows dim and is a beam again after it, where a shade on top would cut it in two. */
let telling = 0;
function tell() {
  telling ||= requestAnimationFrame(() => {
    telling = 0;
    if (!stage || !place) return;
    const all = place.getBoundingClientRect(), words: Words[] = [];
    for (const element of texts) {
      const glass = element.dataset.glass !== undefined;
      const { left, top, width, height } = element.getBoundingClientRect();
      const limits = glass ? [through(getComputedStyle(element))] : inks(element).map(({ ink, ratio }) => limitFor(ink, ratio));
      if (width && limits.length) words.push({ x: left - all.left, y: top - all.top, w: width, h: height, limit: limits[0]!.light ? Math.min(...limits.map((l) => l.limit)) : Math.max(...limits.map((l) => l.limit)) });
    }
    stage.words(words);
  });
}
/** Glass and pictures can't hold back: there a shade is laid between, as much as the measured ground asks for. */
function shade(element: HTMLElement, all: DOMRect, own: DOMRect): number {
  const glass = element.dataset.glass !== undefined;
  if (!ground || !own.width || !all.width || (stage && !glass)) return 0;
  const style = getComputedStyle(element), faint = hexOf(style.getPropertyValue("--ink2").trim()), under = hexOf(style.getPropertyValue(glass ? "--well" : "--page").trim());
  if (!faint || !under) return 0;
  const seen = ground === ANY ? ["#000000", "#ffffff"] : spots(ground, { x: (own.left - all.left) / all.width, y: (own.top - all.top) / all.height, w: own.width / all.width, h: own.height / all.height });
  return Math.max(0, ...(glass ? [{ ink: faint, ratio: IN_GLASS }] : inks(element)).map(({ ink, ratio }) => shadeFor(seen, ink, under, ratio)));
}
/** Words in one row get one shade, or a row of labels would look blotched. */
function judge() {
  if (!place) return;
  const all = place.getBoundingClientRect(), rows = new Map<number, number>();
  const each = [...texts].map((element) => {
    const own = element.getBoundingClientRect(), row = element.dataset.glass === undefined ? Math.round(own.top) : -1 - rows.size, much = shade(element, all, own);
    rows.set(row, Math.max(rows.get(row) ?? 0, much));
    return [element, row] as const;
  });
  for (const [element, row] of each) element.style.setProperty("--shade", rows.get(row)!.toFixed(2));
}
/** What the wallpaper looks like now, and the stage when it is a scene. */
export function behind(now: Ground | typeof ANY | null, where: HTMLElement, by: Stage | null = null) {
  const other = by !== stage || where !== place;
  [ground, place, stage] = [now, where, by];
  judge();
  if (other) tell();
}
/** The theme changed, and with it the ink, or words have moved without changing their own size. */
export const again = () => (judge(), tell());
/** A ref for anything with text that lies directly on the wallpaper, and for glass. Put `data-ground` on the text too. */
export function onWallpaper(element: HTMLElement) {
  texts.add(element);
  const size = new ResizeObserver(again);
  size.observe(element);
  return () => (size.disconnect(), texts.delete(element), tell());
}
