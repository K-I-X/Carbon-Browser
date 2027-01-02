// Springs worked out exactly (not stepped), so the frame rate can't change where they go and nothing drifts. They can be
// sent elsewhere at any moment and keep the speed they have.
import { life, pace } from "./life.ts";
import { run } from "./loop.ts";

/** `quick`: how fast, in radians a second; about 4.7 / quick seconds until it looks settled. `damp`: 1 never overshoots. */
export interface Feel {
  quick: number;
  damp: number;
}
/** The plate under the pointer: there before a click can be. */
export const PLATE: Feel = { quick: 46, damp: 1 };
/** Menus, panels, rows that change place. */
export const PANEL: Feel = { quick: 26, damp: 0.9 };
/** Something held in the hand. */
export const CARD: Feel = { quick: 34, damp: 0.78 };
/** A damped needle: 320 ms with one small overshoot. */
export const NEEDLE: Feel = { quick: 19, damp: 0.6 };

export class Spring {
  readonly at: number[];
  readonly speed: number[];
  readonly goal: number[];
  moving = false;
  private feel: Feel | readonly Feel[];
  private draw: (at: readonly number[], spring: Spring) => void;
  private near: number | readonly number[];
  private waiting: (() => void)[] = [];

  /** `near`: closer than this counts as there, for all values or for each. */
  constructor(from: readonly number[], feel: Feel | readonly Feel[], draw: (at: readonly number[], spring: Spring) => void, near: number | readonly number[] = 0.03) {
    this.at = [...from];
    this.goal = [...from];
    this.speed = from.map(() => 0);
    this.feel = feel;
    this.draw = draw;
    this.near = near;
  }

  /** Sends it somewhere. A value left out (undefined) keeps its goal. */
  to(goal: readonly (number | undefined)[], feel?: Feel | readonly Feel[]) {
    if (feel) this.feel = feel;
    goal.forEach((value, i) => value !== undefined && (this.goal[i] = value));
    if (life.peek() === "off") return this.jump(this.goal);
    if (this.at.some((at, i) => at !== this.goal[i] || this.speed[i] !== 0)) this.go();
  }
  /** Puts it somewhere, at rest, at once. */
  jump(at: readonly (number | undefined)[]) {
    at.forEach((value, i) => value !== undefined && ((this.at[i] = this.goal[i] = value), (this.speed[i] = 0)));
    this.draw(this.at, this);
    if (!this.moving) this.settle();
  }
  /** Moves where it is without touching its speed or goal: for when the ground under it moved. */
  shift(by: readonly number[]) {
    by.forEach((value, i) => (this.at[i]! += value));
    this.draw(this.at, this);
    this.go();
  }
  /** Resolves when it has come to rest, wherever that is then. */
  rest(): Promise<void> {
    return this.moving ? new Promise((done) => this.waiting.push(done)) : Promise.resolve();
  }

  /** One step in time. The loop calls it; tests do too. */
  advance = (seconds: number): boolean => {
    const calm = life.peek() !== "full";
    let moving = false;
    for (let i = 0; i < this.at.length; i++) {
      const { quick, damp } = Array.isArray(this.feel) ? this.feel[i]! : (this.feel as Feel);
      const w = quick * pace.peek(), z = calm ? 1 : damp, to = this.goal[i]!, x = this.at[i]! - to, v = this.speed[i]!;
      if (z >= 1) {
        const k = v + w * x, fade = Math.exp(-w * seconds);
        this.at[i] = to + (x + k * seconds) * fade;
        this.speed[i] = (v - w * k * seconds) * fade;
      } else {
        const turn = w * Math.sqrt(1 - z * z), k = (v + z * w * x) / turn, fade = Math.exp(-z * w * seconds), c = Math.cos(turn * seconds), s = Math.sin(turn * seconds);
        this.at[i] = to + (x * c + k * s) * fade;
        this.speed[i] = ((k * turn - z * w * x) * c - (x * turn + z * w * k) * s) * fade;
      }
      const near = typeof this.near === "number" ? this.near : this.near[i]!;
      if (Math.abs(this.at[i]! - to) < near && Math.abs(this.speed[i]!) < near * w) [this.at[i], this.speed[i]] = [to, 0];
      else moving = true;
    }
    this.moving = moving;
    this.draw(this.at, this);
    if (!this.moving) this.settle();
    return this.moving;
  };
  private go() {
    this.moving = true;
    run(this.advance);
  }
  private settle() {
    for (const done of this.waiting.splice(0)) done();
  }
}
