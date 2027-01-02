// A theme is a few colours; every other colour in VANTA is worked out from them here, so that whatever a person picks,
// text stays readable. Nothing in this file touches the page: it is tested as it is.

export type Hex = `#${string}`;

/** The polished metal of the dials: its colour at full light, and how bright it is away from and under the lamp, 0 to 1. */
export interface Metal {
  tint: [number, number, number];
  dark: number;
  lamp: number;
}

/** Plain data, so a theme can be saved, sent and read back as JSON. */
export interface Theme {
  id: string;
  name: string;
  /** What it looks like, in a few words. */
  about: string;
  /** Behind everything. Its lightness decides whether the theme is a light or a dark one. */
  window: Hex;
  /** Menus, dialogs and other things lying on top. */
  raised: Hex;
  ink: Hex;
  /** Descriptions and the like. Worked out when missing. */
  ink2?: Hex;
  /** The plate behind anything that is switched on, chosen or current. */
  accent: Hex;
  metal?: Metal;
  /** How much more see-through than other themes, 1 to 3. */
  glass?: number;
}

type RGB = [number, number, number];
const clamp = (n: number, low = 0, high = 1) => Math.min(high, Math.max(low, n));
export const rgb = (hex: string): RGB => [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16)) as RGB;
const hex = (c: readonly number[]): Hex => `#${c.map((v) => Math.round(clamp(v, 0, 255)).toString(16).padStart(2, "0")).join("")}`;
const linear = (v: number) => ((v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
const curved = (v: number) => 255 * (v <= 0.0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - 0.055);

/** `share` of `b` laid over `a`. */
export const mix = (a: string, b: string, share: number): Hex => {
  const over = rgb(b);
  return hex(rgb(a).map((v, i) => v + (over[i]! - v) * share));
};
const clear = (color: string, alpha: number): Hex => `${color}${Math.round(alpha * 255).toString(16).padStart(2, "0")}` as Hex;

function luminance(color: string) {
  const [r, g, b] = rgb(color).map(linear) as RGB;
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}
/** WCAG's contrast, 1 to 21. */
export function contrast(a: string, b: string) {
  const [x, y] = [luminance(a), luminance(b)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}
const least = (color: string, grounds: readonly string[]) => Math.min(...grounds.map((ground) => contrast(color, ground)));

/** Lighter or darker by `by` (-1 to 1) in OKLab, which keeps the hue where mixing with white or black would wash it out. */
export function shift(color: string, by: number): Hex {
  const [r, g, b] = rgb(color).map(linear) as RGB;
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  const L = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
  // Close to black and white there is no room for colour, so it fades on the way there.
  const to = clamp(L + by), keep = clamp(by > 0 ? (1 - to) / (1 - L || 1) : to / (L || 1)) ** 0.5;
  const A = keep * (1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s);
  const B = keep * (0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s);
  const [x, y, z] = [to + 0.3963377774 * A + 0.2158037573 * B, to - 0.1055613458 * A - 0.0638541728 * B, to - 0.0894841775 * A - 1.291485548 * B].map((v) => v ** 3) as RGB;
  return hex([4.0767416621 * x - 3.3077115913 * y + 0.2309699292 * z, -1.2684380046 * x + 2.6097574011 * y - 0.3413193965 * z, -0.0041960863 * x - 0.7034186147 * y + 1.707614701 * z].map(curved));
}

/** The nearest colour to this one that stands out from every ground. */
export function legible(color: string, grounds: readonly string[], ratio: number): Hex {
  for (let by = 0; by <= 1; by += 0.01) for (const way of [by, -by]) if (least(shift(color, way), grounds) >= ratio) return shift(color, way);
  return contrast("#ffffff", grounds[0]!) > contrast("#000000", grounds[0]!) ? "#ffffff" : "#000000";
}

/** The first colour on the way from `from` to `to`, at `start` or later, that stands out from every ground. */
function reach(from: string, to: string, grounds: readonly string[], ratio: number, start = 0): Hex {
  for (let share = start; share < 1; share += 0.01) if (least(mix(from, to, share), grounds) >= ratio) return mix(from, to, share);
  return to as Hex;
}

/** The plate, its two other states and the ink on it. The accent gives way a little where no ink could be read on it. */
function plate(accent: string, grounds: readonly string[], inks: readonly Hex[]) {
  for (let by = 0; by <= 1; by += 0.01)
    for (const way of [by, -by])
      for (const ink of inks) {
        const base = shift(accent, way);
        // Pointing at a plate moves it away from its ink, whichever side that is.
        const dark = luminance(ink) < 0.2;
        const [top, low, hiTop, hiLow, down] = (dark ? [0.04, -0.04, 0.1, 0.02, -0.12] : [0.015, -0.025, -0.02, -0.06, -0.11]).map((d) => shift(base, d)) as [Hex, Hex, Hex, Hex, Hex];
        const faces = [top, low, hiTop, hiLow, down];
        if (least(ink, faces) >= 4.6 && Math.min(least(low, grounds), least(top, grounds)) >= 3)
          return { plate: base, plateTop: top, plateLow: low, plateHiTop: hiTop, plateHiLow: hiLow, plateDown: down, onPlate: ink, onPlate2: reach(low, ink, faces, 4.5, 0.72) };
      }
  // Only a ground of middling grey gets here, and no text can be read on that either, so `problem` refuses it.
  const [ink] = inks as [Hex];
  return { plate: ink, plateTop: ink, plateLow: ink, plateHiTop: ink, plateHiLow: ink, plateDown: ink, onPlate: grounds[0] as Hex, onPlate2: grounds[0] as Hex };
}

export interface Wish {
  /** The person's own accent instead of the theme's. */
  accent?: Hex;
  /** More contrast than usual. */
  strong?: boolean;
  /** How much of Windows' material shows through, 0 to 1. */
  glass?: number;
}

export const isDark = (theme: Theme) => contrast(theme.window, "#ffffff") > contrast(theme.window, "#000000");

/** Every colour of the interface. Each becomes a CSS variable: `plateTop` is `--plate-top`. */
export function colours(theme: Theme, { accent = theme.accent, strong = false, glass = 0 }: Wish = {}) {
  const dark = isDark(theme);
  const { window: bg, raised: up } = theme;
  const ink = strong ? (dark ? "#ffffff" : "#000000") : theme.ink;
  const bg2 = mix(bg, up, 0.5);
  const well = mix(bg, dark ? "#000000" : "#ffffff", dark ? 0.35 : 0.55);
  const grounds = [bg, bg2, up, well];
  const ink2 = reach(strong ? mix(bg, ink, 0.75) : (theme.ink2 ?? mix(bg, ink, dark ? 0.62 : 0.68)), ink, grounds, strong ? 7 : 4.6);
  const seen = (color: string) => legible(color, grounds, 4.6);
  const folder = (color: string) => legible(color, grounds, 3.1);

  // Windows' material is never lighter than this in a dark window, or darker in a light one; the text has to survive it.
  const worst = dark ? "#383838" : "#d6d6d6";
  let most = 0;
  while (most < 0.8 && contrast(ink2, mix(bg, worst, most + 0.01)) >= 4.5) most += 0.01;
  const through = strong ? 0 : Math.min(1, glass * (theme.glass ?? 1)) * most;

  return {
    // grounds
    bg, bg2, up, well,
    page: mix(bg, bg2, 0.25),
    window: clear(bg, 1 - through),
    key: dark ? mix(up, ink2, 0.07) : up,
    keyHi: mix(up, ink2, dark ? 0.15 : 0.08),
    down: mix(up, ink2, 0.21),
    // laid over any ground
    hover: clear(ink, dark ? 0.106 : 0.075),
    press: clear(ink, dark ? 0.18 : 0.15),
    hair: clear(ink, strong ? 0.5 : dark ? 0.08 : 0.11),
    // lines
    line: mix(bg, ink2, strong ? 0.6 : dark ? 0.15 : 0.22),
    rim: mix(up, ink2, strong ? 0.7 : dark ? 0.145 : 0.2),
    edge: reach(bg, ink2, grounds, strong ? 4.5 : 3.2),
    edgeHi: strong ? (ink as Hex) : ink2,
    // text and icons
    ink: ink as Hex, ink2,
    soft: strong ? (ink as Hex) : mix(ink2, ink, 0.53),
    off: mix(bg, ink2, 0.6),
    // marks on a scale
    mark: mix(bg, ink, 0.92),
    markOff: reach(bg, ink2, [bg, up], 3.05),
    point: legible(shift(accent, dark ? 0.05 : -0.03), grounds, 4.5),
    ...plate(accent, grounds, dark ? [bg, "#ffffff"] : ["#ffffff", ink as Hex]),
    // a meaning of their own, never decoration
    warn: seen("#e3a857"), bad: seen("#ee7b6c"), good: seen("#73bf98"),
    f1: folder("#d9a45b"), f2: folder("#6fa8dc"), f3: folder("#7dbf93"), f4: folder("#c88bb5"), f5: folder("#a99be0"), f6: folder("#e27d72"), f7: folder("#5fbcc0"),
  } satisfies Record<string, Hex>;
}
export type Colours = ReturnType<typeof colours>;

/** What has to be readable on what, and how well: text 4.5 to 1, lines and icons with a meaning 3 to 1. */
export function pairs(c: Colours): [what: string, front: Hex, behind: Hex, least: number][] {
  const on = (names: (keyof Colours)[], behind: (keyof Colours)[], ratio: number) =>
    names.flatMap((name) => behind.map((ground): [string, Hex, Hex, number] => [`${name} on ${ground}`, c[name], c[ground], ratio]));
  // A hover is see-through, so it is judged as it looks on each ground.
  const over = (name: "hover" | "press", ground: "bg" | "up") => mix(c[ground], c[name].slice(0, 7), parseInt(c[name].slice(7), 16) / 255);
  return [
    ...on(["ink", "soft", "warn", "bad", "good"], ["bg", "bg2", "up", "well", "page"], 4.5),
    ...on(["ink"], ["key", "keyHi", "down"], 4.5),
    ...on(["ink2"], ["bg", "bg2", "up", "well", "page"], 4.5),
    ...on(["onPlate", "onPlate2"], ["plateTop", "plateLow", "plateHiTop", "plateHiLow", "plateDown"], 4.5),
    ...on(["edge", "edgeHi", "point", "plateTop", "plateLow", "f1", "f2", "f3", "f4", "f5", "f6", "f7"], ["bg", "up", "well"], 3),
    ...on(["markOff", "mark"], ["bg", "up"], 3),
    ...(["hover", "press"] as const).flatMap((name) => (["bg", "up"] as const).map((ground): [string, Hex, Hex, number] => [`ink on ${name} over ${ground}`, c.ink, over(name, ground), 4.5])),
  ];
}

const COLOUR = /^#[0-9a-f]{6}$/i;
const words = (value: unknown, most: number) => typeof value === "string" && value.trim() !== "" && value.length <= most && !/\p{Cc}/u.test(value);
const share = (value: unknown, low = 0, high = 1) => typeof value === "number" && value >= low && value <= high;

/** A theme from outside (a file, a setting, Sync), cleaned; or a sentence that says why it can't be used. */
export function readTheme(from: unknown): Theme | string {
  if (typeof from !== "object" || from === null) return "This isn't a theme.";
  const t = from as Record<string, unknown>;
  if (typeof t.id !== "string" || !/^[a-z0-9-]{1,40}$/.test(t.id) || !words(t.name, 40)) return "This theme has no name.";
  for (const [key, what] of [["window", "window"], ["raised", "raised"], ["ink", "text"], ["accent", "accent"]] as const)
    if (typeof t[key] !== "string" || !COLOUR.test(t[key])) return `The ${what} colour of this theme is missing. A colour looks like #c0c4cc.`;
  if (t.ink2 !== undefined && (typeof t.ink2 !== "string" || !COLOUR.test(t.ink2))) return "The second text colour of this theme isn't a colour. A colour looks like #c0c4cc.";
  if (t.glass !== undefined && !share(t.glass, 1, 3)) return "How see-through this theme is has to be a number from 1 to 3.";
  const metal = t.metal as Metal | undefined;
  if (metal !== undefined && !(Array.isArray(metal?.tint) && metal.tint.length === 3 && metal.tint.every((v) => share(v)) && share(metal.dark) && share(metal.lamp)))
    return "The metal of this theme has to be numbers from 0 to 1.";
  const low = (key: string) => (t[key] as string).toLowerCase() as Hex;
  const theme: Theme = {
    id: t.id, name: (t.name as string).trim(), about: words(t.about, 80) ? (t.about as string) : "",
    window: low("window"), raised: low("raised"), ink: low("ink"), accent: low("accent"),
    ...(t.ink2 !== undefined && { ink2: low("ink2") }),
    ...(metal && { metal: { tint: [...metal.tint], dark: metal.dark, lamp: metal.lamp } }),
    ...(t.glass !== undefined && { glass: t.glass as number }),
  };
  return problem(theme) ?? theme;
}

/** Why this theme can't be worn, as a sentence. */
export function problem(theme: Theme): string | undefined {
  const text = least(theme.ink, [theme.window, theme.raised]);
  if (text < 4.5) return `The text can't be read: it has a contrast of ${text.toFixed(1)} to 1 and needs 4.5. Make it ${isDark(theme) ? "lighter" : "darker"}, or the window and raised colours more alike.`;
  const bad = pairs(colours(theme)).find(([, front, behind, ratio]) => contrast(front, behind) < ratio);
  return bad && "Parts of the window couldn't be read in these colours. Make the window and raised colours darker, or both lighter.";
}

/** The metal of a theme that doesn't say: its accent, ground to a shine. */
export function metalOf(theme: Theme): Metal {
  if (theme.metal) return theme.metal;
  const c = rgb(theme.accent), most = Math.max(...c, 1);
  return { tint: c.map((v) => Math.round((v / most) * 100) / 100) as RGB, dark: isDark(theme) ? 0.09 : 0.5, lamp: 0.5 };
}
