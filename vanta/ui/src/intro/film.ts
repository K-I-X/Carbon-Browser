// The first launch film, drawn by the graphics card. Every frame is worked out from the time alone, so the film can be
// stopped, looked at and skipped anywhere. In one line: a streak of liquid metal draws the dial's arc, breaks into filings,
// the filings gather into the V from its point upwards, and where the point lands the scale appears.
import { ARC, BELOW, BLADE, NEEDLE, PLANES, reach } from "../dial/mark";

/** Seconds. The lettering and the sound follow the same times. */
export const CUE = { streak: 0.3, across: 1.5, land: 2.2, whole: 3.05, glint: 3.1, name: 3.35, slogan: 3.95, end: 5.1 };
const FILINGS = 15000;

const f = (n: number) => (Number.isInteger(n) ? `${n}.` : String(n));
const SHARED = `#version 300 es
precision highp float;
uniform vec2 size; uniform float ratio, s, t; uniform vec2 tip;
const float RAD = .0174532925, R0 = 1180.;
float hash(float n) { return fract(sin(n * 127.1) * 43758.5453); }
float noise(float x) { float i = floor(x), k = fract(x); k = k * k * (3. - 2. * k); return mix(hash(i), hash(i + 1.), k); }
float ease(float a, float b) { return smoothstep(a, b, t); }
float bell(float x, float w) { x /= w; return exp(-x * x); }
// Half the arc that is in the window, and where the head of the streak is on it: quick in, slow past the middle, quick out.
float wide() { return asin(min(1., (size.x * .5 + 30. * s) / (R0 * s))); }
float head(float time) { float k = (time - ${f(CUE.streak)}) / ${f(CUE.across)} * 2. - 1.; return wide() * (.4 * k + .6 * k * k * k); }
vec2 centre() { return tip + vec2(0., (R0 + 3.) * s); }
`;

/** What lies behind: the dark, the brushed face that answers the light, the streak itself, and the marks of the scale. */
const SCENE = `${SHARED}
out vec4 colour;
void main() {
  vec2 p = vec2(gl_FragCoord.x, size.y * ratio - gl_FragCoord.y) / ratio, q = p - centre();
  float R = R0 * s, r = length(q), a = atan(q.x, -q.y), ah = head(t), out_ = (r - R) / s;
  vec3 c = vec3(.0353, .0353, .0431);

  // The face below the arc is brushed from its centre, so it only shines in the streak's direction.
  float under = -out_ - 20.;
  if (under > 0.) {
    float x = a * R0, grain = .68 + .34 * noise(x * 1.1) + .2 * noise(x * .37 + 7.) + .28 * (noise(x * .045 + 3.) - .5);
    float near = bell(a - ah + .03, .075) + .3 * bell(a - ah + .1, .2);
    float lamp = .2 * bell(a + .157, .13) * ease(${f(CUE.land)}, ${f(CUE.whole)}) * (1. - ease(4., 5.));
    float alive = smoothstep(.2, .7, t) * (1. - smoothstep(1.7, 2.3, t));
    float deep = smoothstep(0., 3., under) * exp(-under / 210.);
    c += vec3(.92, .94, 1.) * (near * alive * .46 + lamp) * deep * grain;
  }

  // The streak: a drop drawn out thin. Its surface is round, so it shows the room as a chromed rod would.
  float L = .5, u = (ah - a) / L, gone = 1. - smoothstep(1., 1.3, u);
  // The little light it throws on the air around it.
  float ahead_ = max(0., -u) * 9., behind = max(0., u);
  float air = exp(-length(vec2(ahead_, abs(out_) / 26.))) * .07 + exp(-length(vec2(ahead_ * .5, abs(out_) / 90.))) * .035;
  c += vec3(.86, .9, 1.) * air * exp(-behind * 2.6) * gone * smoothstep(.3, .45, t);
  if (u > -.005 && u < 1.25 && abs(out_) < 40.) {
    float body = u < .03 ? sqrt(max(0., 1. - pow(1. - max(u, 0.) / .03, 2.))) : pow(max(0., 1. - (u - .03) / .97), 1.05);
    // It gathers into beads as it runs, and towards its end it can't hold together.
    float wave = u * 15. - t * 9. + 3.5 * noise(u * 6. - t * 2.), bead = sin(wave);
    float swell = 1. + (.3 * bead + .3 * (noise(u * 23. + t * 4.) - .5)) * smoothstep(.06, .5, u);
    float torn = smoothstep(.02, .3, noise(a * R0 * .045) * .85 + noise(a * R0 * .17) * .3 - max(0., u - .28) * 1.3);
    float h = 12.5 * body * swell * mix(1., torn, smoothstep(.22, .42, u));
    float d = out_ - 3. - 4.5 * sin(u * 10. - t * 7.) * u;
    float n = clamp(d / max(h, .001), -1., 1.), px = 1. / (ratio * s);
    float cover = clamp((h - abs(d)) / px + .5, 0., 1.) * step(.12, h);
    // The slope of a round surface, and the ripple that runs along it.
    float slope = asin(n) + .2 * cos(wave) * smoothstep(0., .4, u) + .16 * (noise(u * 37. + t * 5.) - .5);
    float sky = smoothstep(.02, .2, slope) * (1. - .8 * smoothstep(.55, 1.25, slope));
    float low = .38 * smoothstep(-.3, -.95, slope) * (1. - .6 * smoothstep(-1.1, -1.5, slope));
    float shine = .035 + sky * (1. - .45 * smoothstep(.05, .8, u)) + low;
    c = mix(c, vec3(.965, .978, 1.) * shine, cover);
  }

  // The marks run out from where the point lands.
  float k = round(a / (5. * RAD / 12.)), run = (t - ${f(CUE.land)} - .1) * 62.;
  float ahead = run - abs(k);
  if (ahead > 0. && abs(k) < 46.) {
    float m = abs(mod(k, 12.)), tall = m < .5 ? 16. : mod(abs(k), 3.) < .5 ? 10. : 6.;
    float along = (a - k * 5. * RAD / 12.) * R, px = 1. / ratio;
    float line = clamp((.5 - abs(along)) / px + .5, 0., 1.) * clamp((-3. - out_) * s / px + .5, 0., 1.) * clamp((out_ + 3. + tall * min(1., ahead * .25)) * s / px + .5, 0., 1.);
    c = mix(c, vec3(.925, .933, .953), line * min(1., .62 * bell(k, 21.) * (1. + 1.2 * exp(-ahead * .35))));
  }
  // Half a step of noise, or the dark falls into bands.
  c += (hash(dot(gl_FragCoord.xy, vec2(.731, 1.193)) + t) - .5) / 255.;
  colour = vec4(c, 1.);
}`;

/** One filing: a short line from where it is to where it was a moment ago. */
const FILING = `${SHARED}
layout(location = 0) in vec4 one; layout(location = 1) in vec4 two; layout(location = 2) in vec2 goal;
uniform float k;
out float light, across, half_;
vec2 on(float a, float r) { return centre() + vec2(sin(a), -cos(a)) * r; }
void main() {
  // Born where the streak tears, a little behind its head.
  float birth = ${f(CUE.streak)} + ${f(CUE.across)} * one.x * 1.04 + .12 + .3 * one.y * one.y;
  float late = goal.y < 0. ? 1. : 0., far = abs(goal.y);
  float arrive = ${f(CUE.land)} + .68 * far + .22 * two.w + late * (.1 + .9 * one.z);
  float a0 = head(${f(CUE.streak)} + ${f(CUE.across)} * one.x * 1.04);
  vec2 from = on(a0, R0 * s + (two.x - .5) * 7. * s);
  vec2 way = vec2(sin(goal.x * RAD), -cos(goal.x * RAD)), to = tip + way * far * 97. * k;
  // Thrown on by the streak and upwards, then pulled in along the line of the hand it belongs to.
  float lift = two.y * two.y;
  vec2 p1 = from + vec2(cos(a0), sin(a0)) * (30. + 250. * two.x) * s + vec2(sin(a0), -cos(a0)) * (two.z < .16 ? -60. * lift : 40. + 330. * lift) * s;
  vec2 p2 = to + (way * (50. + 260. * one.z) + vec2(way.y, -way.x) * (two.w - .5) * 190.) * s;
  float span = max(.5, arrive - birth);
  #define AT(u) (mix(mix(mix(from, p1, u), mix(p1, p2, u), u), mix(mix(p1, p2, u), mix(p2, to, u), u), u))
  float x = clamp((t - birth) / span, 0., 1.), u = mix(1. - pow(1. - x, 1.7), x * x * x, smoothstep(0., 1., x));
  float y = clamp((t - .02 - birth) / span, 0., 1.), w = mix(1. - pow(1. - y, 1.7), y * y * y, smoothstep(0., 1., y));
  vec2 here = AT(u), was = AT(w), move = here - was;
  float fast = length(move);
  // Most are dust.
  float big = .55 + 1.5 * pow(two.x, 5.), least = (.8 + 3. * two.x * two.x) * s;
  float spin = one.w * 6.28 + t * (2. + 8. * two.y);
  vec2 dir = fast > .01 ? move / fast : vec2(1., 0.);
  // A filing at rest lies any way it likes; a moving one is a streak on the film.
  dir = normalize(mix(vec2(cos(spin), sin(spin)), dir, smoothstep(.2, 1.5, fast / s)));
  float px = 1. / ratio, thick = max(px, big * s), grow = min(1., big * s / px), reach = clamp(fast, least, 20. * s);
  vec2 corner = vec2(float(gl_VertexID & 1), float(gl_VertexID >> 1) - .5);
  vec2 at = here - dir * (corner.x * reach) + vec2(-dir.y, dir.x) * corner.y * (thick + px);
  across = corner.y * (thick + px) * ratio;
  half_ = thick * ratio * .5;
  // The streak lights them as they leave it, and the mark as they arrive. In between they only flash, when a flat side faces the lamp.
  vec2 q = here - centre();
  float near = bell(atan(q.x, -q.y) - head(t) - .05, .2) * (1. - smoothstep(1.8, 2.1, t)), home = smoothstep(.72, 1., x);
  float flash = pow(abs(sin(spin * .8)), 18.);
  float show = smoothstep(0., .1, t - birth) * (1. - smoothstep(0., .2, t - arrive));
  float lamp = .15 + .5 * near + .42 * home * home + flash * (.6 + 1.1 * one.y);
  light = show * lamp * (.35 + .65 * one.y) * grow * mix(1., .5, late) * mix(1., .6, clamp(fast / (20. * s), 0., 1.));
  gl_Position = vec4(at / size * vec2(2., -2.) + vec2(-1., 1.), 0., 1.);
}`;
const GLINT = `#version 300 es
precision highp float;
in float light, across, half_; out vec4 colour;
void main() { float a = min(1., light) * clamp(half_ - abs(across) + .5, 0., 1.); colour = vec4(vec3(.94, .955, 1.) * a, a); }`;

/** The mark in metal. The same planes and the same room as dial/mark.ts, only that the room can move. */
const METAL = `${SHARED}
uniform float k; out vec4 colour;
float s3(float a, float b, float v) { float x = clamp((v - a) / (b - a), 0., 1.); return x * x * (3. - 2. * x); }
float room(float x, float y) {
  float big = s3(-2., 5., 3. - y - x * .25) * (1. - .35 * s3(6., 26., -y)) * s3(40., 12., x);
  return min(1., .1 + .92 * big + s3(12., 18., x) * s3(29., 23., x) * .95 + .13 * s3(4., 22., y));
}
const vec2 cut[3] = vec2[3](${PLANES.map((p) => `vec2(${f(p.from)}, ${f(p.to)})`).join()});
const vec4 lie[3] = vec4[3](${PLANES.map((p) => `vec4(${[p.tilt, p.crown, p.lean, p.bend].map(f).join()})`).join()});
void main() {
  vec2 p = vec2(gl_FragCoord.x, size.y * ratio - gl_FragCoord.y) / ratio, q = (p - tip) / k;
  float r = length(q), a = atan(q.x, -q.y) / RAD, px = 1. / (ratio * k);
  float up = cos(a * RAD) * ${f(BELOW)}, reach = sqrt(up * up + ${f(ARC * ARC - BELOW * BELOW)}) - up;
  int i = a < ${f(PLANES[0]!.to)} ? 0 : a < 5. ? 1 : 2;
  vec2 hand = i == 2 ? cut[2] : vec2(cut[0].x, cut[1].y);
  float edge = min(min(a - hand.x, hand.y - a) * RAD * r, reach - r), cover = clamp(edge / px + .5, 0., 1.);
  if (cover <= 0.) discard;
  float u = (a - cut[i].x) / (cut[i].y - cut[i].x), v = 1. - r / reach;
  // It rises from the point like metal in a mould; the grains that have landed settle last.
  float front = smoothstep(${f(CUE.land - 0.05)}, ${f(CUE.whole)}, t) * 1.16;
  float rough = noise(a * 9.) * .5 + noise(a * 31. + r * .9) * .3 + noise(r * 2.3 + a * 5.) * .2;
  float solid = smoothstep(0., .07, front - (1. - v) - rough * .13);
  // The mark turns into the light and comes to rest.
  float turn = exp(-2.6 * max(0., t - ${f(CUE.land)})) * (1. - smoothstep(4., 4.6, t));
  vec4 w = lie[i];
  float l = room(w.x + w.y * (u - .5) - 30. * turn, w.z + w.w * (v - .5) * 2. + 26. * turn * cos(4. * (t - ${f(CUE.land)})));
  l += (noise(a * 2.3) - .5) * .1 * smoothstep(25., 70., r);
  // The light rises with the metal and leaves the point in the dark, until the whole of it has turned to the lamp.
  l *= mix(.1 + .75 * bell(r - front * 82., 42.), 1., smoothstep(2.75, 3.5, t));
  // A strip of light goes across; each plane throws it back from its own place.
  float glint = mix(-84., 34., clamp((t - ${f(CUE.glint)}) / 1.25, 0., 1.));
  l += .8 * bell(q.x + .3 * q.y - glint, 6.) * (1. - .6 * l);
  float ridge = i == 2 ? 0. : clamp(.5 - (abs(a - cut[0].y) * RAD * r - .0029 * r) / px, 0., 1.);
  l = mix(l, 1., max(ridge, clamp(.5 - (reach - r - .5) / px, 0., 1.)) * .95 * smoothstep(2.9, 3.4, t));
  // Still hot where it is rising.
  l += .5 * (1. - smoothstep(0., .1, front - (1. - v) - .1)) * (1. - ease(${f(CUE.whole - 0.1)}, ${f(CUE.whole)}));
  float c = pow(clamp(l, 0., 1.), .8), m = sin(3.14159 * c);
  colour = vec4(max(vec3(.045), vec3(c * .975 - .006 * m, c * .98 + .002 * m, c * .992 + .03 * m)), 1.) * cover * solid;
}`;

/** Where the film plays: in CSS pixels. `tip` is where the mark's point stands, `mark` its size, `scale` how large everything is. */
export interface Stage {
  width: number;
  height: number;
  ratio: number;
  tip: readonly [number, number];
  mark: number;
  scale: number;
}
export interface Film {
  draw(seconds: number, stage: Stage): void;
  end(): void;
}

/** Nothing when this computer can't: the caller then shows the still. */
export function makeFilm(canvas: HTMLCanvasElement): Film | null {
  const gl = canvas.getContext("webgl2", { alpha: false, antialias: false, powerPreference: "high-performance" });
  if (!gl) return null;
  const program = (vertex: string, fragment: string) => {
    const made = gl.createProgram();
    for (const [kind, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]] as const) {
      const shader = gl.createShader(kind)!;
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) console.error(gl.getShaderInfoLog(shader));
      gl.attachShader(made, shader);
    }
    gl.linkProgram(made);
    return gl.getProgramParameter(made, gl.LINK_STATUS) ? made : null;
  };
  // Three corners cover the window; the mark only needs the square it stands in.
  const WHOLE = `#version 300 es
void main() { gl_Position = vec4(float(gl_VertexID & 1) * 4. - 1., float(gl_VertexID >> 1) * 4. - 1., 0., 1.); }`;
  const programs = [program(WHOLE, SCENE), program(FILING, GLINT), program(WHOLE, METAL)];
  if (programs.some((made) => !made)) return null;

  let seed = 7;
  const random = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  const data = new Float32Array(FILINGS * 10);
  for (let i = 0; i < FILINGS; i++) {
    for (let j = 0; j < 8; j++) data[i * 10 + j] = random();
    // Filings fall evenly over the hands, so more of them go to where a hand is broad.
    const hand = random() < 0.28 ? NEEDLE : BLADE, angle = hand.from + random() * (hand.to - hand.from);
    const far = (Math.sqrt(random()) * reach(angle)) / 97;
    data[i * 10 + 8] = angle;
    // Some come too late and only pass by.
    data[i * 10 + 9] = random() < 0.1 ? -far : far;
  }
  const lines = gl.createVertexArray(), none = gl.createVertexArray();
  gl.bindVertexArray(lines);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
  [4, 4, 2].forEach((size, at) => {
    gl.enableVertexAttribArray(at);
    gl.vertexAttribPointer(at, size, gl.FLOAT, false, 40, at * 16);
    gl.vertexAttribDivisor(at, 1);
  });
  gl.enable(gl.BLEND);
  gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  const places = programs.map((made) => Object.fromEntries(["size", "ratio", "s", "t", "tip", "k"].map((name) => [name, gl.getUniformLocation(made!, name)])));

  return {
    draw(seconds, { width, height, ratio, tip, mark, scale }) {
      const w = Math.round(width * ratio), h = Math.round(height * ratio);
      if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
      gl.viewport(0, 0, w, h);
      programs.forEach((made, i) => {
        if ((i === 1 && (seconds < CUE.streak || seconds > 4.6)) || (i === 2 && seconds < CUE.land - 0.1)) return;
        const at = places[i]!;
        gl.useProgram(made);
        gl.uniform2f(at["size"]!, width, height);
        gl.uniform1f(at["ratio"]!, ratio);
        gl.uniform1f(at["s"]!, scale);
        gl.uniform1f(at["t"]!, seconds);
        gl.uniform2f(at["tip"]!, ...tip);
        if (at["k"]) gl.uniform1f(at["k"], mark / 100);
        gl.bindVertexArray(i === 1 ? lines : none);
        if (i === 2) {
          gl.enable(gl.SCISSOR_TEST);
          gl.scissor(Math.floor((tip[0] - mark * 0.6) * ratio), Math.floor((height - tip[1] - 2) * ratio), Math.ceil(mark * 1.2 * ratio), Math.ceil((mark + 4) * ratio));
        }
        if (i === 1) gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, FILINGS);
        else gl.drawArrays(gl.TRIANGLES, 0, 3);
        gl.disable(gl.SCISSOR_TEST);
      });
    },
    end: () => gl.getExtension("WEBGL_lose_context")?.loseContext(),
  };
}
