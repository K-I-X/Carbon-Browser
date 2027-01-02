// The surface of a liquid on a coarse grid: waves that spread, meet the walls and die away. Worked out on the processor,
// where 15 000 cells take a tenth of a millisecond and we can see for ourselves when it has come to rest.

export class Pool {
  readonly w: number;
  readonly h: number;
  readonly cell: number;
  /** The slope at every cell, two numbers each, as the shader reads it. */
  readonly slope: Float32Array<ArrayBuffer>;
  private now: Float32Array;
  private before: Float32Array;
  private late = 0;
  /** Nothing moves that could be seen. */
  still = true;

  constructor(width: number, height: number, cell: number) {
    this.w = Math.max(4, Math.ceil(width / cell));
    this.h = Math.max(4, Math.ceil(height / cell));
    this.cell = cell;
    this.now = new Float32Array(this.w * this.h);
    this.before = new Float32Array(this.w * this.h);
    this.slope = new Float32Array(this.w * this.h * 2);
  }
  /** Pushes the surface down at a place, in pixels. */
  push(x: number, y: number, hard: number, wide = 30) {
    const r = wide / this.cell, cx = x / this.cell - 0.5, cy = y / this.cell - 0.5, { w, h, now } = this;
    for (let j = Math.max(1, Math.floor(cy - 2 * r)); j <= Math.min(h - 2, cy + 2 * r); j++)
      for (let i = Math.max(1, Math.floor(cx - 2 * r)); i <= Math.min(w - 2, cx + 2 * r); i++) now[j * w + i]! -= hard * Math.exp(-((i - cx) ** 2 + (j - cy) ** 2) / (r * r));
    this.still = false;
  }
  /** Lets time pass, in steps of a sixtieth so that waves run equally fast on every screen. */
  pass(seconds: number, calm = 0.984) {
    if (this.still) return;
    // shortcut: at most three steps a frame, so below 20 frames a second the waves slow down instead of the window.
    this.late = Math.min(this.late + seconds * 60, 3);
    const { w, h } = this;
    while (this.late >= 1) {
      this.late--;
      const { now, before } = this;
      for (let j = 1; j < h - 1; j++) for (let i = 1, at = j * w + 1; i < w - 1; i++, at++) before[at] = ((now[at - 1]! + now[at + 1]! + now[at - w]! + now[at + w]!) * 0.5 - before[at]!) * calm;
      // The walls: the edge does what its neighbour does, so waves come back.
      for (let i = 0; i < w; i++) (before[i] = before[i + w]!), (before[(h - 1) * w + i] = before[(h - 2) * w + i]!);
      for (let j = 0; j < h; j++) (before[j * w] = before[j * w + 1]!), (before[j * w + w - 1] = before[j * w + w - 2]!);
      [this.now, this.before] = [before, now];
    }
    const { now, slope } = this;
    let most = 0;
    for (let j = 1; j < h - 1; j++)
      for (let i = 1, at = j * w + 1; i < w - 1; i++, at++) {
        const x = now[at + 1]! - now[at - 1]!, y = now[at + w]! - now[at - w]!;
        slope[at * 2] = x;
        slope[at * 2 + 1] = y;
        most = Math.max(most, Math.abs(x), Math.abs(y));
      }
    if (most < 0.0025) {
      this.still = true;
      for (const field of [this.now, this.before, slope]) field.fill(0);
    }
  }
}
