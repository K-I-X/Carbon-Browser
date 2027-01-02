import { css, metal, type Scene } from "../scene.ts";

// A wall of smoked, ribbed glass. Each rib is a lens, so what shines behind it is cut into slices that slide one after
// another as the light moves. Your lamp is on the far side.
export const glass: Scene = {
  id: "glass",
  name: "Smoked glass",
  about: "Ribbed, with your light behind it",
  sharp: 1,
  options: [
    { key: "ribs", name: "Width of a rib", min: 14, max: 64, value: 34 },
    { key: "light", name: "Lamp", min: 0.3, max: 1.6, value: 1 },
  ],
  paint: `
// What stands behind the glass: a low soft light, a narrow one, and the lamp in your hand.
vec3 behind(vec2 p, float blur) {
  vec2 q = p / size;
  vec3 warm = lin(mix(tint, accent, .5)), cool = lin(tint);
  float low = exp(-sq((q.x - .2) / .2) - sq((q.y - 1.02) / .42)), tall_ = exp(-sq((q.x - .79) / .035) - sq((q.y - .5) / .5)), wide_ = exp(-sq((q.x - .72) / .2) - sq((q.y - .1) / .5));
  vec3 c = cool * low * .10 + warm * tall_ * .27 + cool * wide_ * .028;
  float d = length(p - lamp.xy);
  c += (warm * exp(-sq(d / 46.)) * .9 + mix(cool, warm, .4) * (exp(-d / 62.) * .34 + exp(-d / 190.) * .07)) * lamp.z * opt.y;
  for (int i = 0; i < 4; i++) {
    if (press[i].w <= 0.) continue;
    float x = (length(p - press[i].xy) - press[i].z * 640.) / (40. + press[i].z * 80.);
    c += cool * exp(-x * x) * press[i].w * exp(-press[i].z * 3.4) * .22;
  }
  return c;
}
vec3 scene(vec2 p) {
  float w = opt.x, rib = floor(p.x / w), f = (p.x / w - rib) * 2. - 1., lift = sqrt(1. - .93 * f * f);
  // A round rib bends more the nearer to its edge, and every rib was drawn a little differently.
  float odd = soft(vec2(rib * 7.1, 3.)) - .5, bend = f / (lift + .18) * w * 1.9;
  vec2 from = vec2((rib + .5) * w + bend + odd * w * .7, p.y + (soft(vec2(rib * 3.7, p.y / 190.)) - .5) * 26.);
  // Three looks through it: thick glass spreads light along its length.
  vec3 c = behind(from, 0.) * .5 + behind(from + vec2(w * .3, 24.), 0.) * .25 + behind(from - vec2(w * .3, 24.), 0.) * .25;
  float smoke = .5 + .8 * fog(vec2(p.x / 330. + odd * .4, p.y / 250.));
  c *= (.42 + 1.2 * shine) * smoke * (.5 + .5 * lift);
  // On this side the glass has a skin: a fine line down each rib where it faces the room, and a dark seam.
  float seam = smoothstep(1., .9, abs(f)), line = bell(f + .52, .05) * (.35 + .65 * smoothstep(1.05, .0, p.y / size.y));
  vec3 skin = lin(tint) * (line * .011 + .0035 * (1. - abs(f)));
  vec3 night = lin(bg) * (.55 + .45 * lift) + (c + skin) * mix(.25, 1., seam);
  vec3 light = lin(bg) * (.8 + .2 * lift) * mix(vec3(1.), lin(tint), .25) * mix(.86, 1., seam) + c * .5 + line * .1;
  return min(mix(night, light, day), vec3(1.));
}`,
  still(look) {
    const glow = (x: number) => css(look.bg, metal(look, 1), look.day ? x * 0.5 : x * look.shine * 0.8);
    const rib = look.day ? "rgb(0 0 0 / .05)" : "rgb(0 0 0 / .5)";
    return `repeating-linear-gradient(90deg, ${rib} 0, transparent 7px, rgb(255 255 255 / .03) 12px, transparent 26px, ${rib} 34px), radial-gradient(60% 70% at 18% 105%, ${glow(0.8)}, transparent), radial-gradient(7% 90% at 79% 50%, ${glow(0.7)}, transparent), ${css(look.bg)}`;
  },
};
