import { css, type RGB, type Scene } from "../scene.ts";

// Northern lights over black water, in the theme's own colour. Curtains hang in folds and drift; the one near your hand
// leans to it. The water shows the sky again, broken by the rings you leave in it.
export const aurora: Scene = {
  id: "aurora",
  name: "Aurora",
  about: "Northern lights over black water",
  sharp: 0.5,
  runs: true,
  pool: 10,
  options: [
    { key: "height", name: "Height", min: 0.4, max: 1.8, value: 1 },
    { key: "speed", name: "Speed", min: 0, max: 2, value: 1 },
  ],
  paint: `
// The sky has its own green where the theme's metal has no colour.
vec3 hue() { float most = max(tint.r, max(tint.g, tint.b)), least = min(tint.r, min(tint.g, tint.b)); return mix(vec3(.30, .92, .62), tint / most, smoothstep(.08, .3, (most - least) / most)); }
// One curtain: a bright lower hem, rays standing on it, folded like cloth.
vec2 curtain(vec2 q, float seed, float base, float tilt, float t) {
  float x = q.x, pull = bell(x - lamp.x / size.y, .16) * lamp.z;
  float fold = soft(vec2(x * 1.9 + seed * 9. + t * .06, seed * 5.)) - .5, small = soft(vec2(x * 6.5 - t * .11 + seed * 40., 9.)) - .5;
  float hem = base + (x - .8) * tilt + fold * .22 + small * .035;
  hem += (clamp(lamp.y / size.y, .12, .58) - hem) * pull * .5;
  float up = hem - q.y;
  // Rays follow the cloth, so they crowd where it turns away from you.
  float cloth = x * 16. + fold * 22. + small * 7. + seed * 50.;
  float rays = soft(vec2(cloth, t * .25)) * .5 + soft(vec2(cloth * 3.1, t * .4 + 7.)) * .35 + soft(vec2(cloth * 7.7, 15.)) * .15;
  rays = .12 + 1.5 * rays * rays;
  float tall_ = (.05 + .16 * soft(vec2(cloth * .23 - t * .05, 20.))) * opt.x * (1. + pull * .6);
  float body = smoothstep(-.006, .010, up) * (.75 * exp(-max(up, 0.) / (tall_ * .22)) + .55 * exp(-max(up, 0.) / tall_));
  float here = smoothstep(.34, .72, soft(vec2(x * 1.05 + seed * 7. + t * .03, 30.)) + pull * .35);
  return vec2(body * rays * here * (1. + pull * .6), clamp(up / tall_ * .45, 0., 1.));
}
vec3 sky(vec2 q, float line) {
  float t = time * opt.y;
  vec2 a = curtain(q, .13, .42, -.07, t), b = curtain(q, .71, .27, .09, t * .8), c = curtain(q, .47, .52, .03, t * 1.2);
  vec3 base = hue(), low = lin(base), high = lin(mix(base.brg, vec3(.62, .40, .95), .6)) * .75;
  vec3 light = mix(low, high, a.y) * a.x + mix(low, high, b.y) * b.x * .55 + mix(low, high, c.y) * c.x * .35;
  // The air glows a little round them, and lightens towards the horizon.
  vec3 night = lin(bg) * (.45 + .6 * smoothstep(.1, line, q.y)) + low * (.0012 + .0035 * bell(q.y - .36, .2) + .007 * sq(smoothstep(.3, line, q.y)));
  float cover = clamp((a.x + b.x * .7 + c.x * .6) * 1.1, 0., 1.);
  // By day it is the hour before sunrise: a warm edge at the horizon, and the lights as thin dye in a pale sky.
  vec3 dawn = lin(bg) * mix(mix(vec3(.80, .90, 1.), vec3(1.), smoothstep(-.1, .5, q.y)), vec3(1.06, .82, .66), .8 * sq(smoothstep(.22, line, q.y)));
  vec3 dye = mix(vec3(1.), mix(low, high, clamp(a.y * 1.2, 0., 1.)) * .9 + .12, clamp(cover * 1.5, 0., .86));
  return mix(night + light * (.32 + .42 * shine), dawn * dye, day);
}
vec3 scene(vec2 p) {
  vec2 q = p / size.y;
  float line = .70, x = q.x;
  // Far hills, one ridge behind another.
  float ridge = line - .012 - .055 * soft(vec2(x * 2.3 + 4., 50.)) * smoothstep(.1, .9, soft(vec2(x * 1.1, 61.))) - .008 * soft(vec2(x * 19., 52.));
  if (q.y < line) {
    vec3 c = sky(q, line);
    vec2 s = floor(p / 3.), at = fract(p / 3.);
    float star = step(.9965, fract(sin(dot(s, vec2(12.9898, 78.233))) * 43758.5453)) * smoothstep(.5, .0, length(at - .5));
    c += ink * star * .3 * (1. - day) * smoothstep(line, .2, q.y);
    float hill = smoothstep(ridge - .0015, ridge + .0015, q.y);
    // By day mist lies at the foot of the hills.
    return min(mix(c, mix(lin(bg) * .25, mix(lin(mix(bg, ink, .34)), c, smoothstep(ridge, line, q.y) * .8), day), hill), vec3(1.));
  }
  // The water: nearer waves are larger. It mirrors less the steeper you look down.
  float near = (q.y - line) / (1. - line), t = time * opt.y;
  vec2 rough = texture(pool, p / size).rg * (.25 + .75 * near);
  float away = 1. / (near + .05);
  float small = (soft(vec2(x * 9. * away * .5 + t * .15, away * 5. - t * .5)) - .5) * .05 * (.3 + near);
  vec2 m = vec2(x + rough.x * .10 + small * .5, line - (q.y - line) * 1.05 - rough.y * .16 - small * 1.4);
  m.y = min(m.y, line - .002);
  vec3 c = sky(m, line) * mix(.72, .30, near);
  c = mix(c, lin(bg) * .2, smoothstep(ridge - .002, ridge + .004, m.y) * .7 * (1. - day));
  float glint = pow(max(1. - length(vec2((x - lamp.x / size.y + rough.x * .2) * 3., 0.)), 0.), 6.) * lamp.z;
  c += lin(hue()) * (glint * .010 + max(-rough.y, 0.) * .03 * (.3 + lamp.z));
  return min(mix(c, sky(m, line) * mix(.97, .74, near) * (1. + small * 1.6 + max(-rough.y, 0.) * .9) + glint * .03, day), vec3(1.));
}`,
  still(look) {
    // The same colour as `hue` above.
    const most = Math.max(...look.tint), own = (most - Math.min(...look.tint)) / most > 0.2, green = (own ? look.tint.map((c) => c / most) : [0.3, 0.92, 0.62]) as unknown as RGB;
    const glow = (x: number) => css(look.bg, green, x * (look.day ? 0.7 : 1));
    const night = css(look.bg).replace(")", " / "), hem = (at: string, x: number) => `radial-gradient(${at}, transparent 69.8%, ${glow(x)} 70.3%, ${glow(x * 0.55)} 76%, ${glow(x * 0.2)} 88%, transparent 106%)`;
    return `linear-gradient(transparent 69.8%, ${css(look.bg, [0, 0, 0], look.day ? 0.12 : 0.5)} 70%, ${css(look.bg, green, 0.05)} 72%, ${css(look.bg, green, 0.12)} 86%, ${css(look.bg)}), repeating-linear-gradient(90deg, transparent 0, ${night}.5) 9px, transparent 17px, ${night}.3) 31px, transparent 38px, ${night}.62) 57px, transparent 73px), ${hem("46% 62% at 22% 92%", 0.62)}, ${hem("58% 74% at 74% 92%", 0.4)}, ${css(look.bg)}`;
  },
};
