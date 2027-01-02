import { css, metal as at, type Scene } from "../scene.ts";

// A dial's face, turned on a lathe: every groove is a circle round the dial's middle. A groove throws light only across
// itself, never along, so each lamp shows as a ray from the middle through the point below the lamp; that is why the
// reflection runs round the dial when your hand moves. The tool shook a little, so neighbouring strokes lean a little
// differently and take the light one after another.
export const metal: Scene = {
  id: "metal",
  name: "Turned metal",
  about: "The dial's face, under your lamp",
  sharp: 1,
  options: [
    { key: "grain", name: "Grain", min: 0, max: 1.6, value: 1 },
    { key: "light", name: "Lamp", min: 0.3, max: 1.6, value: 1 },
  ],
  paint: `
vec3 scene(vec2 p) {
  vec2 d = p - dial.xy;
  float r = length(d), a = atan(d.x, -d.y), face = dial.z - dial.w;
  vec2 out_ = d / r, along = vec2(-out_.y, out_.x);

  // A ring of light running out from each press tilts the surface as it passes.
  vec2 wave = vec2(0.);
  float crest = 0.;
  for (int i = 0; i < 4; i++) {
    if (press[i].w <= 0.) continue;
    vec2 q = p - press[i].xy;
    float far = length(q) + .001, x = (far - press[i].z * 760.) / (34. + press[i].z * 90.), fade = press[i].w * exp(-press[i].z * 3.2);
    wave += q / far * -x * exp(-x * x) * fade;
    crest += exp(-x * x) * fade;
  }

  // Strokes: fine ones about a pixel wide, and broad ones from the same turning.
  float round_ = (a + turn) * face;
  vec2 cut = vec2(round_ / 1024., r / 900.);
  vec4 fine = texture(grain, cut * vec2(.9, 1.)), broad = texture(grain, cut * vec2(.17, .37) + .31);
  float lean = ((fine.r - .5) * 1.1 + (broad.r - .5) * .9) * opt.x, ground = 1. + ((fine.g - .5) * .62 + (broad.g - .5) * .5) * opt.x;
  // The grooves themselves, where the light lies flat enough to show them.
  float groove = (texture(grain, vec2(r / 1024. * 1.31, a * .6)).g - .5) * opt.x;

  // The room: a soft light up left, a strip light right, a far window. They stay when the dial turns.
  float at = a * 57.2958 + dot(wave, along) * 40. + lean * 1.6;
  float room = .29 * bell(at + 9., 5.5) + .1 * bell(at + 9., 13.) + .15 * bell(at - 16., 6.) + .07 * bell(at + 29., 5.);
  float below = (r - face + depth) / depth;
  float solid = below < .35 ? max(below, 0.) / .35 * .19 : below < .75 ? .19 + (below - .35) / .4 * .48 : .67 + (below - .75) / .25 * .33;

  // Your lamp, near the surface: a half vector for every point.
  vec3 l = vec3(lamp.xy - p, lamp.w);
  float near2 = dot(l.xy, l.xy);
  vec3 h = normalize(l / sqrt(near2 + lamp.w * lamp.w) + vec3(0., 0., 1.));
  float ht = dot(h.xy, along) + lean * .055 + dot(wave, along) * .8, hr = dot(h.xy, out_) + groove * .12 + dot(wave, out_) * .7;
  float ray = exp(-sq(ht / .085) - sq(hr / .62)) + .22 * exp(-sq(ht / .26) - sq(hr / .8));
  float hand = lamp.z * opt.y * ray / (1. + near2 / 260000.);

  float metal_ = smoothstep(face + max(.5, .5 / ratio), face - max(.5, .5 / ratio), r), floor_ = dark * mix(.76, 1.42, day);
  float fixed_ = pow(shine * room * ground, 2.2) + (.03 + .5 * room) * crest * ground;
  float base = pow(floor_ * mix(1., ground, .55), 2.2);
  vec3 c = mix(lin(bg), lin(tint) * (base + fixed_), solid);
  // The hand lamp reaches what the room's light doesn't.
  c += lin(tint) * hand * (.16 + .5 * shine) * ground * mix(.34, 1., solid) * smoothstep(-.35, .25, below) * mix(1., .55, day);
  c *= 1. - .5 * bell(r - face + 2., 2.) * (1. - day);

  // Outside the face the plate is blasted, not turned: no grain direction, hardly any light.
  float matte = (.8 + .4 * texture(grain, p / vec2(1024., 256.)).b) * lamp.z * opt.y * exp(-near2 / 52000.);
  vec3 plate = lin(bg) + lin(mix(tint, ink, .3)) * matte * mix(.011, .05, day) + lin(tint) * crest * .012;
  return min(mix(plate, c, metal_), vec3(1.));
}`,
  still(look) {
    const v = (x: number) => css(at(look, look.dark * 0.8 + look.shine * x));
    const ray = `conic-gradient(from -50deg at 50% 1456px, ${v(0)} 16deg, ${v(0.07)} 21deg, ${v(0.02)} 27deg, ${v(0.33)} 41deg, ${v(0.05)} 54deg, ${v(0.13)} 66deg, ${v(0)} 80deg)`;
    const { bg } = look, hide = (share: number) => css(bg).replace(")", ` / ${share})`);
    return `radial-gradient(circle at 50% 1456px, ${css(bg)} 486px, ${hide(0.8)} 710px, ${hide(0.3)} 966px, ${hide(0)} 1126px, ${css(bg)} 1126.5px), ${ray}`;
  },
};
