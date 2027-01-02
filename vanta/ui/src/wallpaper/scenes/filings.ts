import { css, type Scene } from "../scene.ts";

// Iron filings on a plate. Two poles below the window hold them in arches; the lamp in your hand is a magnet, and every
// filing near it turns to it, each in its own time. Where the magnet stands they rise on end, as they really do.
export const filings: Scene = {
  id: "filings",
  name: "Iron filings",
  about: "Your cursor is the magnet",
  sharp: 0,
  options: [
    { key: "size", name: "Length", min: 8, max: 24, value: 14 },
    { key: "pull", name: "Magnet", min: 0.3, max: 2, value: 1 },
  ],
  paint: `
vec3 scene(vec2 p) {
  float d = length(p - lamp.xy);
  vec3 plate = lin(bg) * (.9 + .2 * texture(grain, p / vec2(1024., 256.)).b);
  return min(plate + lin(tint) * (exp(-sq(d / 240.)) * .01 * lamp.z * mix(1., 4., day)), vec3(1.));
}`,
  many: {
    count: (width, height) => Math.min(26000, Math.ceil(width / 10) * Math.ceil(height / 10)),
    vertex: `
out vec2 side;
out float lit;
flat out vec2 half_;
flat out float faint;
float chance(float n) { return fract(sin(n * 12.9898) * 43758.5453); }
// The pull at a place: two fixed poles, and the one in the hand.
vec2 pull(vec2 p, vec2 hand) {
  vec2 a = p - vec2(size.x * .1, size.y * 1.12), b = p - vec2(size.x * .9, size.y * 1.12), h = p - hand;
  float s = size.y * size.y;
  return s * (a / dot(a, a) - b / dot(b, b)) / size.y + lamp.z * opt.y * h / (dot(h, h) + 900.) * 1150.;
}
void main() {
  float n = float(gl_InstanceID), cols = ceil(size.x / 10.);
  vec2 cell = vec2(mod(n, cols), floor(n / cols)), at = (cell + vec2(chance(n), chance(n + 71.7)) * 1.5 - .25) * 10.;
  // Each has its own friction: some follow the hand, some the memory of it.
  vec2 hand = mix(lamp.xy, trail, chance(n + 9.1));
  vec2 f = pull(at, hand);
  float strong = length(f), turn_ = atan(f.y, f.x) + (chance(n + 3.3) - .5) * .5 / (1. + strong * .5), up = exp(-sq(length(at - hand) / 64.)) * lamp.z;
  float jump = 0.;
  for (int i = 0; i < 4; i++) {
    if (press[i].w <= 0.) continue;
    float x = (length(at - press[i].xy) - press[i].z * 700.) / 90.;
    jump += exp(-x * x) * press[i].w * exp(-press[i].z * 2.6);
  }
  turn_ += jump * (chance(n + 5.) - .3) * 4.2;
  float long_ = opt.x * (.55 + .75 * chance(n + 1.7)) * (1. - .8 * up) * (1. - .45 * min(jump, 1.)), thick = .75 + .5 * chance(n + 2.9) + up * .7;
  half_ = vec2(long_ * .5, thick * .5);
  vec2 dir = vec2(cos(turn_), sin(turn_));
  side = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2. - 1.;
  side *= half_ + .8;
  vec2 to = at + dir * side.x + vec2(-dir.y, dir.x) * side.y;
  // A thin rod is bright when it lies across the light. The room's lamp is up left.
  float room = exp(-sq(dot(dir, normalize(vec2(.35, 1.))) / .42)), d = length(at - lamp.xy);
  vec2 l = (lamp.xy - at) / (d + 1.);
  float hand_ = exp(-d / 150.) * lamp.z;
  lit = (.07 + .42 * room * (.25 + .75 * exp(-sq((at.y / size.y - .55) / .5)))) * (.5 + chance(n + 8.)) * (.4 + 1.5 * shine) + hand_ * (.5 + .8 * chance(n + 4.)) + jump * .8;
  // They are swept aside where there are words.
  float swept = texture(words, at / size).r;
  lit *= 1. - .92 * swept;
  faint = swept * .6;
  half_.y *= 1. - .5 * swept * day;
  gl_Position = vec4(to / size * vec2(2., -2.) + vec2(-1., 1.), 0., 1.);
}`,
    fragment: `
in vec2 side;
in float lit;
flat in vec2 half_;
flat in float faint;
out vec4 color;
void main() {
  vec2 q = abs(side) - half_ * vec2(1., 1. - .45 * abs(side.x) / half_.x);
  float in_ = clamp(.5 - max(q.x, q.y) * ratio, 0., 1.);
  vec3 iron = mix(pow(lin(tint) * min(lit, 1.), vec3(1. / 2.2)), mix(ink, bg, clamp(.62 - lit * .5 + .9 * faint, .08, .94)), day);
  color = vec4(iron, 1.) * in_;
}`,
  },
  still(look) {
    const dot = css(look.bg, look.day ? look.ink : look.tint, look.day ? 0.35 : 0.24);
    return `radial-gradient(circle at 50% 130%, transparent 30%, ${css(look.bg)} 95%), repeating-radial-gradient(circle at 50% 118%, ${dot} 0 1px, transparent 2px 9px), ${css(look.bg)}`;
  },
};
