import { css, metal, type Scene } from "../scene.ts";

// A deep bath of liquid metal. It has no colour of its own: all you see is the room, bent by its surface. The pointer
// presses into it, and the rings it leaves run to the edges and back (see pool.ts).
export const silver: Scene = {
  id: "silver",
  name: "Liquid silver",
  about: "Gives way under your hand",
  sharp: 0.75,
  pool: 9,
  options: [
    { key: "depth", name: "Folds", min: 0.2, max: 1.6, value: 1 },
    { key: "light", name: "Lamp", min: 0.3, max: 1.6, value: 1 },
  ],
  paint: `
// The slow folds of the bath at rest, as a height.
float folds(vec2 p) {
  p = p / 340.;
  p += .55 * vec2(sin(p.y * 1.3 + .6), cos(p.x * 1.1 - .4));
  p += .22 * vec2(sin(p.y * 2.9 - .7), cos(p.x * 2.3 + 1.1));
  return sin(p.x * 1.15 + p.y * .75) * .5 + sin(p.y * 1.7 - p.x * .6 + 1.9 * sin(p.x * .7 + .8)) * .30;
}
// A light with one hard edge and one that fades, as a flag in front of a soft box makes it.
float box(float y, float hard, float gone) {
  float blur = fwidth(y) + .004, s = sign(gone - hard);
  return smoothstep(-blur, blur, (y - hard) * s) * sq(clamp(1. - (y - hard) / (gone - hard), 0., 1.));
}
// A dark studio: a large soft box ahead, a strip behind, a far door, and a floor that gives a little back.
float room(vec2 n) {
  float y = n.y + n.x * .34, x = n.x - n.y * .3;
  return .003 + .62 * box(y, .13, .34) * (.3 + .7 * smoothstep(.5, -.35, x)) + .34 * box(y, -.17, -.25) + .16 * box(y, -.44, -.34) + .10 * box(x, .36, .60) + .018 * smoothstep(0., -.6, y) + .5 * box(y, .62, .55);
}
vec3 scene(vec2 p) {
  vec2 e = vec2(2., 0.);
  float h = folds(p);
  vec2 slope = vec2(folds(p + e.xy) - h, folds(p + e.yx) - h) / e.x * 150. * opt.x;
  slope += texture(pool, p / size).rg;
  vec3 n = normalize(vec3(-slope, 1.));
  vec3 l = vec3(lamp.xy - p, lamp.w);
  float near2 = dot(l.xy, l.xy);
  vec3 half_ = normalize(l / sqrt(near2 + lamp.w * lamp.w) + vec3(0., 0., 1.));
  float hit = max(dot(n, half_), 0.);
  float hand = lamp.z * opt.y * (pow(hit, 900.) * 1.3 + pow(hit, 60.) * .11) / (1. + near2 / 300000.);
  float v = room(n.xy) * (.25 + 1.05 * shine);
  v = mix(v, .52 + .62 * v + .34 * n.y, day);
  // Towards the edges the bath lies in its own shadow.
  vec2 q = p / size - .5;
  v *= 1. - mix(.75, .12, day) * smoothstep(.16, .62, dot(q, q) * 1.6);
  vec3 c = lin(mix(tint, vec3(1.), .35 * day)) * (v + hand * mix(1., .5, day));
  return min(mix(lin(bg) * .6, vec3(0.), day) + c, vec3(1.));
}`,
  still(look) {
    const v = (x: number) => css(metal(look, look.day ? 0.62 + 0.38 * x : 0.03 + 0.62 * x));
    return `linear-gradient(168deg, ${v(0.02)}, ${v(0.1)} 12%, ${v(0.75)} 19%, ${v(0.12)} 25%, ${v(0)} 43%, ${v(0.3)} 51%, ${v(0.9)} 54%, ${v(0.05)} 59%, ${v(0)} 78%, ${v(0.4)} 90%, ${v(0.05)})`;
  },
};
