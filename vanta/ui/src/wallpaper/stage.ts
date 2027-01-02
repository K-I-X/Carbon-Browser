// Draws one scene at a time on one canvas: one graphics context for the whole window, and a frame only when something in
// it changed. The lamp, the presses, the theme and the dial's turning all come in here.
import { awake, life, pace } from "../motion/life.ts";
import { lamp, onLamp } from "../motion/lamp.ts";
import { halt, run } from "../motion/loop.ts";
import { Spring } from "../motion/spring.ts";
import { Pool } from "./pool.ts";
import { HEAD, TAIL, type Dial, type Look, type Scene } from "./scene.ts";

/** A small copy of what is on screen, 4 bytes a pixel, the top row first. */
export interface Ground {
  w: number;
  h: number;
  data: Uint8Array | Uint8ClampedArray;
}
/** A piece of text on the picture, in its pixels, and how bright the ground behind it may be (see `limitFor`). */
export interface Words {
  x: number;
  y: number;
  w: number;
  h: number;
  limit: number;
}
/** The map of the words: this many cells. */
const COLS = 96, ROWS = 56;
interface Part {
  program: WebGLProgram;
  at: Map<string, WebGLUniformLocation>;
}
interface Made {
  paint: Part;
  many?: Part;
}
interface Press {
  x: number;
  y: number;
  age: number;
  hard: number;
}
/** How high the lamp hangs over the surface, in pixels. */
const HIGH = 150;
/** More than this is not drawn per frame, however large the screen. */
const MOST = 3_400_000;
const TRIANGLE = "void main() { gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * 4. - 1., 0., 1.); }";
const flat = (look: Look) => [...look.bg, ...look.ink, ...look.accent, ...look.tint, look.dark, look.shine, look.day];

/** Strokes of a lathe tool in red and green (each column one stroke, changing slowly along it), plain noise in blue. */
function grain() {
  const W = 1024, H = 256, data = new Uint8Array(W * H * 4);
  let seed = 77;
  const any = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  const KNOTS = 9;
  for (let x = 0, drift = 0; x < W; x++) {
    const knots = [0, 1].map(() => Array.from({ length: KNOTS }, () => any() - 0.5)), lean = any() - 0.5, tone = any() - 0.5;
    drift = drift * 0.6 + (any() - 0.5) * 0.4;
    for (let y = 0; y < H; y++) {
      const k = (y / H) * KNOTS, i = Math.floor(k), f = k - i, s = f * f * (3 - 2 * f);
      const along = (row: number[]) => row[i]! * (1 - s) + row[(i + 1) % KNOTS]! * s, at = (y * W + x) * 4;
      data[at] = 127.5 + 255 * (lean * 0.55 + along(knots[0]!) * 0.45);
      data[at + 1] = 127.5 + 255 * (tone * 0.4 + drift * 0.9 + along(knots[1]!) * 0.3);
      data[at + 2] = any() * 255;
      data[at + 3] = 255;
    }
  }
  return { W, H, data };
}

export class Stage {
  readonly canvas: HTMLCanvasElement;
  /** False where the computer has no WebGL: then the plain picture behind the canvas stays. */
  readonly works: boolean;
  private gl: WebGL2RenderingContext;
  private made = new Map<string, Made>();
  private scene: Scene | null = null;
  private options = [0, 0];
  private width = 0;
  private height = 0;
  private ratio = 1;
  private rect = { left: 0, top: 0, at: -1e9 };
  private pool: Pool | null = null;
  private presses: Press[] = [];
  private time = 40;
  private idle = 0;
  private turned = 0;
  private place: Dial | null = null;
  private look: Spring;
  private dressed = false;
  private trail = new Spring([0, 0], { quick: 6.5, damp: 1 }, () => {}, 0.4);
  private was = { x: 0, y: 0, on: 0 };
  private ends: (() => void)[] = [];
  /** Who wants to know what the picture looks like, for the shade behind text. */
  private watchers = new Set<(ground: Ground) => void>();
  private sampled = 0;
  private near = new Uint8Array(COLS * ROWS * 2);
  private nearNow = new Float32Array(COLS * ROWS * 2);
  private nearLeft = false;
  private nearSent = false;
  private own: { x: number; y: number; on: number } | null = null;
  /** Pixels per CSS pixel, for a small picture: it shows a larger piece of the scene than its own size. */
  private fixed = 0;
  /** Called after every picture, while it can still be copied. */
  after: (() => void) | undefined;
  /** Frames drawn so far. For tests. */
  drawn = 0;

  /** `alone`: for a small picture in a list. It doesn't follow the window's lamp but the one it is told (see `light`). */
  constructor(canvas: HTMLCanvasElement, alone = false) {
    this.canvas = canvas;
    this.gl = canvas.getContext("webgl2", { alpha: false, antialias: false, depth: false, powerPreference: "low-power" })!;
    this.works = !!this.gl;
    this.look = new Spring(Array<number>(15).fill(0), { quick: 20, damp: 1 }, () => this.wake(), 0.002);
    if (alone) this.own = { x: 0, y: 0, on: 0 };
    if (!this.works) return;
    this.setUp();
    // The small pictures share a canvas that is never on the screen, so it has no style: see `lost` in Live.tsx.
    const show = (visibility: string) => "style" in canvas && (canvas.style.visibility = visibility);
    canvas.addEventListener("webglcontextlost", (e) => {
      e.preventDefault();
      halt(this.frame);
      show("hidden");
    });
    canvas.addEventListener("webglcontextrestored", () => {
      this.made.clear();
      this.setUp();
      const scene = this.scene;
      this.scene = null;
      if (scene) void this.show(scene, this.options).then(() => show(""));
    });
    if (alone) return;
    const size = new ResizeObserver(() => this.fit(canvas.clientWidth, canvas.clientHeight));
    size.observe(canvas);
    const press = (e: PointerEvent) => {
      const { left, top } = this.spot(), x = e.clientX - left, y = e.clientY - top;
      if (x >= 0 && y >= 0 && x < this.width && y < this.height) this.press(x, y);
    };
    addEventListener("pointerdown", press, { capture: true, passive: true });
    this.ends = [onLamp(() => this.wake()), life.subscribe(() => this.wake()), awake.subscribe(() => this.wake()), () => size.disconnect(), () => removeEventListener("pointerdown", press, true)];
  }
  private setUp() {
    const { gl } = this;
    gl.bindVertexArray(gl.createVertexArray());
    const { W, H, data } = grain();
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, W, H, 0, gl.RGBA, gl.UNSIGNED_BYTE, data);
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    // Strokes are long and thin, so they are seen at very different scales along and across.
    const more = gl.getExtension("EXT_texture_filter_anisotropic");
    if (more) gl.texParameterf(gl.TEXTURE_2D, more.TEXTURE_MAX_ANISOTROPY_EXT, 4);
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
    const smooth = () => { for (const [name, value] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(gl.TEXTURE_2D, name, value); };
    smooth();
    gl.activeTexture(gl.TEXTURE3);
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
    smooth();
    this.nearSent = false;
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  }

  /** Changes to a scene, when it is ready. `before` is called just before the old one goes, so it can be kept and faded. */
  async show(scene: Scene, options: readonly number[], before?: () => void): Promise<void> {
    this.options = [...options];
    if (!this.works || this.scene === scene) return this.wake();
    // Nothing can be made now. It is, when the graphics are back.
    if (this.lost) return void (this.scene = scene);
    const wanted = (this.wanted = Symbol());
    let made = this.made.get(scene.id);
    if (!made) {
      const parts = [this.compile(TRIANGLE, `${HEAD}${scene.paint}${TAIL}`), scene.many && this.compile(scene.many.vertex, `${HEAD}${scene.many.fragment}`)] as const;
      const wait = this.gl.getExtension("KHR_parallel_shader_compile");
      // The graphics driver takes its time over a new shader; the window doesn't wait for it.
      while (wait && !this.gl.isContextLost() && parts.some((p) => p && !this.gl.getProgramParameter(p, wait.COMPLETION_STATUS_KHR))) await new Promise((later) => setTimeout(later, 8));
      made = { paint: this.find(parts[0]), ...(parts[1] && { many: this.find(parts[1]) }) };
      this.made.set(scene.id, made);
      if (this.wanted !== wanted) return;
    }
    if (this.scene) before?.();
    this.scene = scene;
    this.pool = null;
    this.size();
    this.draw();
    this.wake();
  }
  private wanted: symbol | undefined;
  /** Something else covers it: nothing is drawn until the next `show`. */
  hide() {
    halt(this.frame);
    this.wanted = undefined;
    this.scene = null;
  }
  private compile(vertex: string, fragment: string) {
    const { gl } = this, program = gl.createProgram();
    for (const [type, text] of [[gl.VERTEX_SHADER, HEAD + vertex], [gl.FRAGMENT_SHADER, fragment]] as const) {
      const shader = gl.createShader(type)!;
      gl.shaderSource(shader, text);
      gl.compileShader(shader);
      gl.attachShader(program, shader);
    }
    gl.linkProgram(program);
    return program;
  }
  private find(program: WebGLProgram): Part {
    const { gl } = this, at = new Map<string, WebGLUniformLocation>();
    if (!gl.getProgramParameter(program, gl.LINK_STATUS) && !gl.isContextLost()) throw new Error(`A wallpaper can't be drawn: ${[gl.getProgramInfoLog(program), ...gl.getAttachedShaders(program)!.map((s) => gl.getShaderInfoLog(s))].join("\n")}`);
    for (let i = gl.getProgramParameter(program, gl.ACTIVE_UNIFORMS) - 1; i >= 0; i--) {
      const { name } = gl.getActiveUniform(program, i)!;
      at.set(name.replace("[0]", ""), gl.getUniformLocation(program, name)!);
    }
    return { program, at };
  }

  /** The theme. The first one is simply there, the next ones fade in. */
  dress(look: Look) {
    if (this.dressed) this.look.to(flat(look));
    else this.look.jump(flat(look));
    this.dressed = true;
  }
  /** The next picture is another one's: no fading over from the last, no rings left in it. */
  forget() {
    this.dressed = false;
    this.pool = null;
    this.presses = [];
  }
  /** Where the day dial is, in this canvas. Without one, grooves run round a dial where it usually is. */
  dial(place: Dial | null) {
    this.place = place;
    this.wake();
  }
  /** Turns the grain with the dial, in radians. */
  turn(radians: number) {
    this.turned = radians;
    this.wake();
  }
  press(x: number, y: number) {
    if (life.peek() !== "full") return;
    this.presses = [...this.presses.slice(-3), { x, y, age: 0, hard: 1 }];
    this.pool?.push(x, y, 1.5, 34);
    this.wake();
  }
  /** A lamp of its own, for a small picture that is pointed at. */
  light(x: number, y: number, on: number) {
    this.own = { x, y, on };
    this.wake();
  }
  /** Calls back with a small copy of the picture, now and after it has changed. */
  watch(watcher: (ground: Ground) => void) {
    this.watchers.add(watcher);
    this.sampled = 0;
    this.wake();
    return () => void this.watchers.delete(watcher);
  }

  /** Where there are words. The light gives way to new ones within a moment, not at once. */
  words(all: readonly Words[]) {
    this.near.fill(0);
    const { near, width, height } = this, FADE = 84, dx = width / COLS, dy = height / ROWS;
    for (const { x, y, w, h, limit } of all)
      for (let j = Math.max(0, Math.floor((y - FADE) / dy)); j < Math.min(ROWS, (y + h + FADE) / dy); j++)
        for (let i = Math.max(0, Math.floor((x - FADE) / dx)); i < Math.min(COLS, (x + w + FADE) / dx); i++) {
          const px = (i + 0.5) * dx, py = (j + 0.5) * dy, far = Math.hypot(Math.max(x - px, 0, px - x - w), Math.max(y - py, 0, py - y - h));
          const t = Math.max(0, Math.min(1, 1 - (far - dx) / (FADE - dx))), on = t * t * (3 - 2 * t) * 255, at = (j * COLS + i) * 2;
          if (on > near[at]!) (near[at] = on), (near[at + 1] = limit * 255);
        }
    this.nearLeft = true;
    this.wake();
  }
  private ease(seconds: number) {
    if (!this.nearLeft) return;
    const { near, nearNow } = this, share = life.peek() === "off" ? 1 : 1 - Math.exp(-seconds * 12);
    let most = 0;
    for (let i = 0; i < near.length; i += 2) {
      const d = near[i]! - nearNow[i]!;
      most = Math.max(most, Math.abs(d));
      nearNow[i]! += d * share;
      // The limit has nothing to fade from; where a word goes, its last one stays while the light comes back.
      if (near[i]) nearNow[i + 1] = near[i + 1]!;
    }
    if (most * (1 - share) < 1) {
      for (let i = 0; i < near.length; i += 2) nearNow[i] = near[i]!;
      this.nearLeft = false;
    }
    this.nearSent = false;
  }

  private spot() {
    if (performance.now() - this.rect.at > 400) {
      const { left, top } = this.canvas.getBoundingClientRect();
      this.rect = { left, top, at: performance.now() };
    }
    return this.rect;
  }
  /** Its size in CSS pixels. */
  fit(width: number, height: number, fixed = 0) {
    this.fixed = fixed;
    if (!width || !height || (width === this.width && height === this.height && this.scale() === this.ratio)) return;
    [this.width, this.height] = [width, height];
    this.rect.at = -1e9;
    this.pool = null;
    if (!this.scene || !this.works) return;
    this.size();
    // Now, not next frame, or the old picture would be stretched for a moment.
    this.draw();
  }
  private scale() {
    if (this.fixed) return this.fixed;
    const sharp = this.scene?.sharp ?? 1, screen = devicePixelRatio, wanted = sharp ? Math.min(screen, 1.5) * sharp : Math.min(screen, 2);
    return Math.min(wanted, Math.sqrt(MOST / (this.width * this.height || 1)));
  }
  private size() {
    this.ratio = this.scale();
    const w = Math.round(this.width * this.ratio), h = Math.round(this.height * this.ratio), { canvas } = this;
    if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
  }

  /** The computer took the graphics away, for a moment or for good. */
  get lost() {
    return this.works && this.gl.isContextLost();
  }
  private wake() {
    if (this.scene && this.works && !this.lost) run(this.frame, "draw");
  }
  /** Only while something changes. */
  private frame = (seconds: number): boolean => {
    const { scene } = this, mode = life.peek(), at = this.own ?? lamp, { left, top } = this.own ? { left: 0, top: 0 } : this.spot();
    if (!scene || !this.width) return false;
    const step = seconds * pace.peek(), x = at.x - left, y = at.y - top, moved = at.on !== this.was.on || ((x !== this.was.x || y !== this.was.y) && at.on > 0);
    if (this.was.on < 0.02) this.trail.jump([x, y]);
    this.trail.to([x, y]);

    if (scene.pool && mode !== "off") {
      this.pool ??= new Pool(this.width, this.height, scene.pool);
      const far = Math.hypot(x - this.was.x, y - this.was.y);
      if (moved && this.was.on > 0.3 && far > 0.5 && far < 400) {
        // A quick hand would leave a dotted line, so it pushes all the way along.
        const steps = Math.min(12, Math.ceil(far / 14)), hard = (Math.min(far, 60) / 60) * (mode === "full" ? 0.5 : 0.2);
        for (let i = 1; i <= steps; i++) this.pool.push(this.was.x + ((x - this.was.x) * i) / steps, this.was.y + ((y - this.was.y) * i) / steps, hard / Math.sqrt(steps));
      }
      this.pool.pass(step);
    }
    this.was = { x, y, on: at.on };
    for (const press of this.presses) press.age += step;
    this.presses = this.presses.filter((p) => p.age < 2);
    this.ease(step);
    const alive = moved || this.nearLeft || this.trail.moving || this.look.moving || this.presses.length > 0 || (!!this.pool && !this.pool.still);
    const runs = !!scene.runs && mode === "full" && (this.own ? this.own.on > 0 : awake.peek() && !document.hidden);
    if (runs) this.time += step;
    this.idle += seconds;
    // What drifts by itself does so slowly: thirty pictures a second are as smooth as sixty, for half the work.
    if (!alive && runs && this.idle < 0.03) return true;
    this.idle = 0;
    this.draw();
    const more = alive || runs;
    if (this.watchers.size && (!more || performance.now() - this.sampled > 400)) this.sample();
    return more;
  };

  /** One picture, now. */
  draw() {
    const { gl, scene } = this, made = scene && this.made.get(scene.id);
    if (!made || !this.width || gl.isContextLost()) return;
    this.drawn++;
    gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    if (scene.pool) {
      this.pool ??= new Pool(this.width, this.height, scene.pool);
      gl.activeTexture(gl.TEXTURE1);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RG16F, this.pool.w, this.pool.h, 0, gl.RG, gl.FLOAT, this.pool.slope);
    }
    if (!this.nearSent) {
      gl.activeTexture(gl.TEXTURE3);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RG8, COLS, ROWS, 0, gl.RG, gl.UNSIGNED_BYTE, Uint8Array.from(this.nearNow));
      this.nearSent = true;
    }
    gl.disable(gl.BLEND);
    this.give(made.paint);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    if (made.many) {
      gl.enable(gl.BLEND);
      this.give(made.many);
      gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, scene.many!.count(this.width, this.height));
    }
    this.after?.();
  }
  private give({ program, at }: Part) {
    const { gl, width, height } = this, look = this.look.at, where = this.own ?? lamp, { left, top } = this.own ? { left: 0, top: 0 } : this.spot();
    gl.useProgram(program);
    const set = (name: string, ...v: number[]) => {
      const to = at.get(name);
      if (to) [gl.uniform1f, gl.uniform2f, gl.uniform3f, gl.uniform4f][v.length - 1]!.apply(gl, [to, ...v] as never);
    };
    // A dial of the usual shape stands in where there is none; a small picture shows a smaller one.
    const small = this.own ? 0.42 : 1, dial = this.place ?? { x: width / 2, top: this.own ? height * 0.24 : 276, radius: (width > 2900 ? 3000 : width > 2000 ? 1900 : 1180) * small, band: 54 * small, depth: 640 * small };
    set("size", width, height);
    set("ratio", this.canvas.width / width);
    set("time", this.time);
    ["bg", "ink", "accent", "tint"].forEach((name, i) => set(name, look[i * 3]!, look[i * 3 + 1]!, look[i * 3 + 2]!));
    set("dark", look[12]!);
    set("shine", look[13]!);
    set("day", look[14]!);
    set("turn", this.turned);
    set("lamp", where.x - left, where.y - top, where.on, this.own ? HIGH * 0.55 : HIGH);
    set("trail", this.trail.at[0]!, this.trail.at[1]!);
    set("dial", dial.x, dial.top + dial.radius, dial.radius, dial.band);
    set("depth", dial.depth);
    set("opt", this.options[0] ?? 0, this.options[1] ?? 0);
    const presses = at.get("press");
    if (presses) gl.uniform4fv(presses, [0, 1, 2, 3].flatMap((i) => { const p = this.presses[i]; return p ? [p.x, p.y, p.age, p.hard] : [0, 0, 0, 0]; }));
    for (const [name, unit] of [["grain", 0], ["pool", 1], ["words", 3]] as const) if (at.has(name)) gl.uniform1i(at.get(name)!, unit);
  }

  /** Shrinks the picture on the graphics card and fetches 64 by 32 pixels of it when they are ready, without waiting. */
  private sample() {
    const { gl } = this;
    if (gl.isContextLost()) return;
    this.sampled = performance.now();
    const texture = gl.createTexture(), into = gl.createFramebuffer(), pack = gl.createBuffer();
    gl.activeTexture(gl.TEXTURE2);
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texStorage2D(gl.TEXTURE_2D, 3, gl.RGBA8, 256, 128);
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, into);
    gl.framebufferTexture2D(gl.DRAW_FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
    gl.blitFramebuffer(0, 0, this.canvas.width, this.canvas.height, 0, 128, 256, 0, gl.COLOR_BUFFER_BIT, gl.LINEAR);
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.bindFramebuffer(gl.FRAMEBUFFER, into);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 2);
    gl.bindBuffer(gl.PIXEL_PACK_BUFFER, pack);
    gl.bufferData(gl.PIXEL_PACK_BUFFER, 64 * 32 * 4, gl.STREAM_READ);
    gl.readPixels(0, 0, 64, 32, gl.RGBA, gl.UNSIGNED_BYTE, 0);
    gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    const ready = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0)!;
    gl.flush();
    const look = () => {
      const state = gl.clientWaitSync(ready, 0, 0);
      if (state === gl.TIMEOUT_EXPIRED) return void setTimeout(look, 12);
      const data = new Uint8Array(64 * 32 * 4);
      gl.bindBuffer(gl.PIXEL_PACK_BUFFER, pack);
      gl.getBufferSubData(gl.PIXEL_PACK_BUFFER, 0, data);
      gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null);
      gl.deleteSync(ready);
      gl.deleteBuffer(pack);
      gl.deleteFramebuffer(into);
      gl.deleteTexture(texture);
      if (!gl.isContextLost()) for (const tell of this.watchers) tell({ w: 64, h: 32, data });
    };
    setTimeout(look, 12);
  }

  stop() {
    halt(this.frame);
    for (const end of this.ends) end();
    this.watchers.clear();
    this.gl?.getExtension("WEBGL_lose_context")?.loseContext();
  }
}
