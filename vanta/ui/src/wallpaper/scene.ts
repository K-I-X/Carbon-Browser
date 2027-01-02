// What a scene is, and what every one of them is given. Distances are CSS pixels from the top left, angles are radians,
// light is linear until `finish`.

export type RGB = readonly [number, number, number];
/** A theme as scenes need it, 0 to 1. */
export interface Look {
  bg: RGB;
  ink: RGB;
  accent: RGB;
  tint: RGB;
  /** How bright the metal is away from the lamp, and under it. */
  dark: number;
  shine: number;
  /** 1 in a light theme. */
  day: number;
}
/** The day dial's circle. */
export interface Dial {
  x: number;
  top: number;
  radius: number;
  band: number;
  depth: number;
}
export interface Option {
  key: string;
  name: string;
  min: number;
  max: number;
  value: number;
}
export interface Scene {
  id: string;
  name: string;
  /** In a few words, for the picker. */
  about: string;
  /** GLSL: `vec3 scene(vec2 p)`, linear light at a place. Or `instances`. */
  paint: string;
  /** Pixels drawn per CSS pixel, where that can't be told from more. */
  sharp: number;
  /** Moves by itself, in Full. */
  runs?: boolean;
  /** Has a liquid surface that the pointer stirs: cells this large. */
  pool?: number;
  /** Many small things over `paint`: GLSL for the corner of one, and how many there are. */
  many?: { vertex: string; fragment: string; count(width: number, height: number): number };
  /** At most two, as `opt.x` and `opt.y`. */
  options: readonly Option[];
  /** A picture in plain CSS, until the first frame is there and where there is no WebGL. */
  still(look: Look): string;
}

/** Before every shader. */
export const HEAD = `#version 300 es
precision highp float;
uniform vec2 size;
uniform float ratio, time, day, dark, shine, turn;
uniform vec3 bg, ink, accent, tint;
uniform vec4 lamp;     // where, how bright, and how high it hangs
uniform vec2 trail;    // the lamp again, but slower
uniform vec4 dial;     // centre, radius of the face, width of the scale
uniform float depth;
uniform vec4 press[4]; // where, seconds ago, how hard
uniform vec2 opt;
uniform sampler2D grain, pool, words; // words: how near to one, and how bright it may be there
#define PI 3.14159265
float sq(float v) { return v * v; }
float bell(float x, float w) { return exp(-sq(x / w)); }
vec3 lin(vec3 c) { return pow(c, vec3(2.2)); }
float soft(vec2 p) { vec2 i = floor(p), f = p - i; f = f * f * (3. - 2. * f); return textureLod(grain, (i + f + .5) / vec2(1024., 256.), 0.).b; }
float fog(vec2 p) { return soft(p) * .55 + soft(p * 2.03 + 17.) * .29 + soft(p * 4.01 + 41.) * .16; }
`;

/** After them: one full-screen triangle's worth of `scene`, with noise finer than a step of the screen, so nothing bands. */
export const TAIL = `
out vec4 color;
// Behind words the light is held back to what their ink allows, softly: from six tenths of that on it only comes closer to it.
vec3 held(vec3 c, vec2 p) {
  vec2 w = texture(words, p / size).rg;
  if (w.r < .004) return c;
  float l = max(dot(c, vec3(.2126, .7152, .0722)), 1e-5), most = mix(w.g, 1. - w.g, day), from = mix(l, max(1. - l, 1e-5), day), easy = most * .6, over = max(from - easy, 0.), to = min(from, easy) + (most - easy) * (1. - exp(-over / (most - easy)));
  if (over <= 0.) return c;
  return mix(c, mix(c * to / l, min(c * (1. - to) / l, vec3(1.)), day), w.r);
}
vec3 finish(vec3 c) {
  c = pow(max(c, 0.), vec3(1. / 2.2));
  vec2 g = gl_FragCoord.xy;
  float a = fract(52.9829189 * fract(dot(g, vec2(.06711056, .00583715)))), b = fract(52.9829189 * fract(dot(g + 71.3, vec2(.06711056, .00583715))));
  return c + (a + b - 1.) / 255.;
}
void main() {
  vec2 p = vec2(gl_FragCoord.x, size.y * ratio - gl_FragCoord.y) / ratio;
  color = vec4(finish(held(scene(p), p)), 1.);
}`;

const mix = (a: RGB, b: RGB, share: number) => a.map((v, i) => v + (b[i]! - v) * share) as unknown as RGB;
/** `rgb()` of a colour laid over another. */
export const css = (a: RGB, b: RGB = a, share = 0) => `rgb(${mix(a, b, share).map((v) => Math.round(Math.min(1, v) * 255)).join(" ")})`;
/** The metal at a brightness. */
export const metal = (look: Look, v: number): RGB => look.tint.map((c) => Math.min(1, c * v)) as unknown as RGB;
