// The logo, as numbers: the two hands of a watch at ten past ten, meeting in one point. Both ends lie on one arc, drawn
// from the centre of the dial the point stands on. Everything that shows the logo is drawn from here: the pointer on
// every scale, the brand files (brand/make.mjs), the first launch film.

const RAD = Math.PI / 180;
/** Where the hands meet, in a square of 100. */
export const TIP = [50, 97] as const;
/** The arc both hands end on: how far below the point its centre lies, and its radius. */
export const BELOW = 170, ARC = BELOW + 93;

/** A hand, or one plane of it, between two angles in degrees from upright. */
export interface Hand {
  from: number;
  to: number;
}
export const BLADE: Hand = { from: -27.5, to: -9 };
export const NEEDLE: Hand = { from: 20, to: 26.5 };

/** How long a hand is at an angle: from the point to the arc. */
export const reach = (angle: number) => {
  const up = Math.cos(angle * RAD) * BELOW;
  return Math.sqrt(up * up - BELOW * BELOW + ARC * ARC) - up;
};
const at = (angle: number) => `${+(TIP[0] + Math.sin(angle * RAD) * reach(angle)).toFixed(2)} ${+(TIP[1] - Math.cos(angle * RAD) * reach(angle)).toFixed(2)}`;
export const outline = ({ from, to }: Hand) => `M${TIP.join(" ")}L${at(from)}A${ARC} ${ARC} 0 0 1 ${at(to)}Z`;

export const FLAT = outline(BLADE) + outline(NEEDLE);
/** From 16 to 48 pixels: a broader needle so it survives, and level ends so they sit on whole pixels. */
export const SMALL = { lit: "M2 4H20L50 97Z", shade: "M20 4H38L50 97Z", needle: "M80 4H98L50 97Z" };
export const FLAT_SMALL = "M2 4H38L50 97ZM80 4H98L50 97Z";

const step = (a: number, b: number, v: number) => {
  const t = Math.max(0, Math.min(1, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};

/** What a polished plane tilted by these degrees shows of the room it stands in: a large soft light up left, a narrow
 * strip light to the right, a dim floor, and black in between. The black is what makes metal look like metal. */
export function room(across: number, along: number): number {
  const big = step(-2, 5, 3 - along - across * 0.25) * (1 - 0.35 * step(6, 26, -along)) * step(40, 12, across);
  const strip = step(12, 18, across) * step(29, 23, across) * 0.95;
  return Math.min(1, 0.1 + 0.92 * big + strip + 0.13 * step(4, 22, along));
}

/** The mark's three planes. The blade is ground to a ridge. `tilt` and `crown` turn a plane across, `lean` and `bend` along. */
export interface Plane extends Hand {
  tilt: number;
  crown: number;
  lean: number;
  bend: number;
}
const RIDGE = (BLADE.from + BLADE.to) / 2;
export const PLANES: readonly Plane[] = [
  { ...BLADE, to: RIDGE, tilt: -9, crown: 8, lean: -8.5, bend: 12 },
  { ...BLADE, from: RIDGE, tilt: 13, crown: 7, lean: 2, bend: -16 },
  { ...NEEDLE, tilt: 13.5, crown: 16, lean: 1, bend: 12 },
];

/** Light on a plane. `u` runs across it, 0 to 1; `v` from its end to the point. */
export const light = (p: Plane, u: number, v: number) => room(p.tilt + p.crown * (u - 0.5), p.lean + p.bend * (v - 0.5) * 2);

/** Light as a colour: silver, a little cool in the middle tones. On light backgrounds the same room is dimmed. */
export function silver(l: number, onLight = false): string {
  if (onLight) l = l < 0.82 ? l * 0.5 : 0.41 + (l - 0.82) * 0.75;
  const c = Math.max(0, Math.min(1, l)) ** 0.8;
  const k = Math.sin(Math.PI * c);
  const part = (v: number) => Math.round(255 * Math.max(0.045, Math.min(1, v))).toString(16).padStart(2, "0");
  return `#${part(c * 0.975 - 0.006 * k)}${part(c * 0.98 + 0.002 * k)}${part(c * 0.992 + 0.03 * k)}`;
}

/** The fewest stops that keep a curve within `slack` of the truth. */
function simplify(values: number[], slack: number, from = 0, to = values.length - 1): number[] {
  const a = values[from]!, b = values[to]!;
  let worst = 0, where = 0;
  for (let i = from + 1; i < to; i++) {
    const off = Math.abs(values[i]! - (a + ((b - a) * (i - from)) / (to - from)));
    if (off > worst) [worst, where] = [off, i];
  }
  return worst <= slack ? [from, to] : [...simplify(values, slack, from, where), ...simplify(values, slack, where, to).slice(1)];
}

/** The metal mark as SVG. Every plane is a fan of strips, each with its own run of light; then the strokes of the stone. */
export function metalSvg(onLight = false, id = "m"): string {
  const STRIPS = 9, FINE = 48;
  let defs = "", body = "", n = 0, seed = 41;
  const random = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  for (const plane of PLANES) {
    const wide = plane.to - plane.from;
    for (let i = 0; i < STRIPS; i++) {
      const run = Array.from({ length: FINE + 1 }, (_, k) => light(plane, (i + 0.5) / STRIPS, k / FINE));
      const stops = simplify(run, 0.02).map((k) => `<stop offset="${+(k / FINE).toFixed(2)}" stop-color="${silver(run[k]!, onLight)}"/>`);
      const mid = plane.from + (wide * (i + 0.5)) / STRIPS;
      const [x, y] = at(mid).split(" ");
      defs += `<linearGradient id="${id}${n}" gradientUnits="userSpaceOnUse" x1="${x}" y1="${y}" x2="${TIP[0]}" y2="${TIP[1]}">${stops.join("")}</linearGradient>`;
      // Each strip runs under the next one, or the background would show through the seams.
      const end = Math.min(plane.to, plane.from + (wide * (i + 1.5)) / STRIPS);
      body += `<path fill="url(#${id}${n++})" d="${outline({ from: plane.from + (wide * i) / STRIPS, to: end })}"/>`;
    }
    for (const colour of ["#fff", "#000"]) {
      let strokes = "";
      for (let i = 0; i < wide * 1.6; i++) {
        const a = plane.from + random() * wide * 0.97;
        strokes += outline({ from: a, to: Math.min(plane.to, a + 0.05 + random() * 0.16) });
      }
      body += `<path fill="${colour}" opacity="${colour === "#fff" ? 0.14 : 0.1}" d="${strokes}"/>`;
    }
  }
  // The polished edges: the ridge, and the two ends where they face the lamp.
  const end = ({ from, to }: Hand) => `M${at(from)}A${ARC} ${ARC} 0 0 1 ${at(to)}`;
  body += `<path fill="${silver(1, onLight)}" d="${outline({ from: RIDGE - 0.2, to: RIDGE + 0.12 })}"/>`;
  // Cut off by the outline itself, so half of the line's width shows.
  body = `<clipPath id="${id}c"><path d="${FLAT}"/></clipPath>${body}<path clip-path="url(#${id}c)" fill="none" stroke="${silver(1, onLight)}" d="${end(BLADE)}${end(NEEDLE)}"/>`;
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><defs>${defs}</defs>${body}</svg>`;
}
