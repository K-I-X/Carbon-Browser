// An element with weight: a spring bound to its place, size, turn and opacity. Nothing is drawn by Preact again; the
// separate `translate`, `rotate` and `scale` are used, so an element's own `transform` stays its own.
import { PANEL, Spring, type Feel } from "./spring.ts";

const KEYS = ["x", "y", "scale", "turn", "opacity", "w", "h"] as const;
type Key = (typeof KEYS)[number];
/** Pixels, degrees, and 1 for full size and fully there. */
export type Pose = Partial<Record<Key, number>>;
const REST = [0, 0, 1, 0, 1, 0, 0];

export class Body {
  readonly element: HTMLElement;
  private used = new Set<Key>();
  private spring: Spring;

  constructor(element: HTMLElement) {
    this.element = element;
    this.spring = new Spring(REST, PANEL, () => this.draw(), [0.03, 0.03, 0.0005, 0.02, 0.004, 0.03, 0.03]);
  }
  /** Where it is now, in the middle of a movement too. */
  get now(): Required<Pose> {
    return Object.fromEntries(KEYS.map((key, i) => [key, this.spring.at[i]])) as Required<Pose>;
  }
  get speed(): Required<Pose> {
    return Object.fromEntries(KEYS.map((key, i) => [key, this.spring.speed[i]])) as Required<Pose>;
  }
  get moving() {
    return this.spring.moving;
  }
  to(pose: Pose, feel?: Feel) {
    this.spring.to(this.list(pose), feel);
    return this;
  }
  jump(pose: Pose) {
    this.spring.jump(this.list(pose));
    return this;
  }
  /** Its place in the page changed by this much: keep it where it is seen. */
  shift(x: number, y: number) {
    this.used.add("x");
    this.spring.shift([x, y]);
    return this;
  }
  rest() {
    return this.spring.rest();
  }
  private list(pose: Pose) {
    for (const key in pose) if (pose[key as Key] !== undefined) this.used.add(key as Key);
    return KEYS.map((key) => pose[key]);
  }
  private draw() {
    const { used } = this, { style } = this.element, [x, y, scale, turn, opacity, w, h] = this.spring.at as [number, number, number, number, number, number, number];
    // At rest in its own place it leaves no style behind, and no layer of its own on the graphics card.
    if (used.has("x") || used.has("y")) style.translate = x || y ? `${x.toFixed(2)}px ${y.toFixed(2)}px` : "";
    if (used.has("scale")) style.scale = scale === 1 ? "" : scale.toFixed(4);
    if (used.has("turn")) style.rotate = turn ? `${turn.toFixed(2)}deg` : "";
    if (used.has("opacity")) style.opacity = opacity === 1 ? "" : Math.max(0, Math.min(1, opacity)).toFixed(3);
    if (used.has("w")) style.width = `${w.toFixed(2)}px`;
    if (used.has("h")) style.height = `${h.toFixed(2)}px`;
  }
}

const bodies = new WeakMap<HTMLElement, Body>();
/** The one body of an element: whoever moves it next takes over from where it is. */
export function body(element: HTMLElement): Body {
  let made = bodies.get(element);
  if (!made) bodies.set(element, (made = new Body(element)));
  return made;
}
/** Does it have one? So that looking at 200 rows doesn't make 200. */
export const hasBody = (element: HTMLElement) => bodies.has(element);
