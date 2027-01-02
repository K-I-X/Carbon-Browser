// Brushed metal, worked out pixel by pixel. A canvas gradient with thousands of stops takes 100 ms on the processor and is
// cut to 256 stops on a graphics card, which turns the brush strokes to fog. Two small tables do it in a few milliseconds.
import type { Metal } from "../look/theme";

const bell = (x: number, middle: number, wide: number) => Math.exp(-(((x - middle) / wide) ** 2));
const randomFrom = (seed: number) => () => (seed = (seed * 16807) % 2147483647) / 2147483647;
/** One byte per channel, packed the way a little-endian canvas stores it. */
const pack = ({ tint }: Metal, v: number) => {
  const part = (i: 0 | 1 | 2) => Math.min(255, Math.round(v * 255 * tint[i]!));
  return part(0) | (part(1) << 8) | (part(2) << 16);
};

/** What the lamp, up left, does to a large face: degrees from the top, clockwise. It stays when the dial turns. */
export const lamp = (d: number) => 0.25 * bell(d, -9, 5.5) + 0.1 * bell(d, -9, 13) + 0.13 * bell(d, 16, 6) + 0.07 * bell(d, -29, 5);
/** Past these degrees a large face is dark, so nothing is drawn there. */
export const FAN = 41;

/** The top of a large face, fading away below. All in device pixels: the face's radius, and how deep the light reaches. */
export function fan(radius: number, depth: number, metal: Metal, seed = 77) {
  const width = Math.ceil(Math.sin((FAN * Math.PI) / 180) * radius) * 2, height = Math.ceil(depth);
  const data = new Uint32Array(width * height);
  // Strokes run from the centre, so a stroke is a fixed ratio of x to y: one table over that ratio holds all of them.
  const most = Math.tan((FAN * Math.PI) / 180) * 1.02, strokes = Math.ceil(most * radius * 2), colour = new Uint32Array(strokes);
  const random = randomFrom(seed), fade = new Float32Array(strokes);
  // A face this large shows a wider piece of the room than a swatch does, so it is darker away from the lamp and brighter under it.
  const light = metal.dark > 0.3, floor = light ? 0.72 : metal.dark * 0.8, glow = light ? 0.9 : metal.lamp * 3.4;
  let drift = 0;
  for (let i = 0; i < strokes; i++) {
    const d = (Math.atan((i / strokes) * 2 * most - most) * 180) / Math.PI;
    drift = drift * 0.6 + (random() - 0.5) * 0.4;
    const lit = lamp(d);
    colour[i] = pack(metal, floor + glow * lit * (1 + (random() - 0.5) * 0.3 + drift * 0.5));
    fade[i] = 1 - Math.max(0, Math.min(1, (Math.abs(d) - 30) / 10));
  }
  // The other table is how solid the metal is at a distance from the centre, by the distance squared: no square roots.
  const inner = radius - depth, low = inner * inner, span = radius * radius - low, STEPS = 8192, solid = new Float32Array(STEPS + 1);
  for (let i = 0; i <= STEPS; i++) {
    const r = Math.sqrt(low + (span * i) / STEPS), t = (r - inner) / depth;
    const deep = t < 0.35 ? (t / 0.35) * 0.19 : t < 0.75 ? 0.19 + ((t - 0.35) / 0.4) * 0.48 : 0.67 + ((t - 0.75) / 0.25) * 0.33;
    solid[i] = deep * Math.min(1, radius - r);
  }
  for (let y = 0, at = 0; y < height; y++) {
    const down = radius - y - 0.5, perPixel = strokes / (2 * most * down), perSquare = STEPS / span;
    // At the sides of a large face the metal reaches below the picture, so the last third of the rows fades as well.
    const rows = 255 * Math.min(1, (1 - y / height) * 3);
    for (let x = 0; x < width; x++, at++) {
      const across = x + 0.5 - width / 2, k = (across * across + down * down - low) * perSquare;
      if (k < 0 || k >= STEPS) continue;
      const stroke = (strokes / 2 + across * perPixel) | 0;
      if (stroke < 0 || stroke >= strokes) continue;
      data[at] = colour[stroke]! | (((solid[k | 0]! * fade[stroke]! * rows + ((x * 7 + y * 11) % 16) / 16) | 0) << 24);
    }
  }
  return { width, height, data: new Uint8ClampedArray(data.buffer) };
}

/** A small turned disc, lit from two sides. `size` in device pixels. */
export function disc(size: number, metal: Metal, seed = 5) {
  const data = new Uint32Array(size * size), STROKES = 720, colour = new Uint32Array(STROKES), random = randomFrom(seed);
  for (let i = 0; i < STROKES; i++) {
    const near = (middle: number, wide: number) => bell((((i / STROKES - middle) % 1) + 1.5) % 1, 0.5, wide);
    const lit = near(-0.1, 0.045) + 0.75 * near(0.4, 0.055) + 0.28 * near(0.12, 0.05) + 0.28 * near(0.62, 0.05);
    colour[i] = pack(metal, (metal.dark + metal.lamp * lit) * (1 + (random() - 0.5) * 0.22 * (1 - metal.dark * 1.3)));
  }
  const c = size / 2;
  for (let y = 0, at = 0; y < size; y++)
    for (let x = 0; x < size; x++, at++) {
      const dx = x + 0.5 - c, dy = y + 0.5 - c, edge = c - Math.hypot(dx, dy);
      if (edge <= 0) continue;
      const turn = Math.atan2(dx, -dy) / (2 * Math.PI) + 1;
      data[at] = colour[Math.floor(turn * STROKES) % STROKES]! | (Math.round(Math.min(1, edge) * 255) << 24);
    }
  return { width: size, height: size, data: new Uint8ClampedArray(data.buffer) };
}
