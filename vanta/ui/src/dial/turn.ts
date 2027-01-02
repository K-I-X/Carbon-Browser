// What turns the day dial: the hand, the wheel, the keyboard and time itself. At rest nothing here runs: the pointer and the
// bead are carried by the graphics card, and a timer looks once a minute.
import { effect, signal, untracked } from "@preact/signals";
import { awake, life, NEEDLE, Spring, type Feel } from "../motion";
import { dialPlace, dialTurn } from "../wallpaper";
import { angle, ends, home, HOUR, shownAt, timeAt } from "./day.ts";

/** Under the hand, by the wheel or a key, let go, and one mark further every five minutes. */
const HAND: Feel = { quick: 70, damp: 1 }, WHEEL: Feel = { quick: 15, damp: 1 }, SWING: Feel = { quick: 5.4, damp: 0.74 }, MARK: Feel = { quick: 2.2, damp: 1 };
/** The dial itself going somewhere else in the page. */
const PAGE: Feel = { quick: 10.5, damp: 0.92 };

/** In pixels: where the rim is highest, its radius, how wide the scale is, how deep the metal reaches, how large the pointer is. */
export interface Place {
  top: number;
  radius: number;
  band: number;
  depth: number;
  pointer: number;
  /** How far to the right of its page's middle. */
  x?: number;
}
const list = (p: Place) => [p.top, p.radius, p.band, p.depth, p.pointer, p.x ?? 0];

/** How far down the scale reaches at the edges of a window of this width. */
export const needs = ({ top, radius, band, x = 0 }: Place, width: number) => top + radius - Math.sqrt(Math.max(0, (radius - band) ** 2 - (width / 2 + Math.abs(x)) ** 2)) + 8;

/** The pointer's tip stands a little over the rim. */
export const TIP = 1.8;
const dials = new Set<Turn>();
/** Another picture of a dial, in the window's pixels, becomes the one that is on the screen: that one begins there, on the
 * full hour, and goes to its own place. `null` when no dial is on the screen. */
export const arrive = (from: Pick<Place, "top" | "radius" | "pointer"> & { x: number }) => [...dials].find((d) => d.width && d.arm.checkVisibility())?.arrive(from) ?? null;
/** Hours are counted from here, so that the numbers stay small. */
const BASE = home(Date.now());
/** When a dial was last seen in this window: that is how far a new one has to run. */
let seen = 0;

export class Turn {
  readonly arm: HTMLElement;
  readonly bead: HTMLElement;
  width = 0;
  since = 0;
  until = 0;
  /** Keep it where it is turned to. */
  stay = false;
  held = false;
  /** Turned to another time by somebody, or on the way there. */
  away = false;
  /** How much of the seconds' scale is there, 0 to 1. */
  readonly seconds = new Spring([0], { quick: 9, damp: 1 }, ([v]) => {
    this.bead.style.opacity = v!.toFixed(3);
    if (!v) this.stand();
    this.changed();
  }, 0.01);
  private spring = new Spring([0], SWING, () => this.turned(), 0.0006);
  private place: Spring;
  private tilt = new Spring([0], { ...NEEDLE, damp: 0.5 }, ([v]) => (this.hand.style.rotate = v ? `${v.toFixed(2)}deg` : ""), 0.03);
  private hand: HTMLElement;
  private changed: () => void;
  private rested: () => void;
  private travel?: Animation;
  private round?: Animation;
  /** For which scale of seconds the bead runs. */
  private ran = 0;
  private minute = 0;
  private back = 0;
  private asleep = 0;
  /** Out of sight: nothing moves by itself. */
  private quiet = false;
  private stops: () => void;
  private told = dialPlace.peek();
  /** How much room the scale needs on the way from another place, 0 when it is where it belongs. */
  readonly room = signal(0);

  /** `changed`: something has to be drawn, `rested`: it has come to rest. */
  constructor(arm: HTMLElement, bead: HTMLElement, place: Place, changed: () => void, rested: () => void) {
    [this.arm, this.bead, this.changed, this.rested] = [arm, bead, changed, rested];
    this.hand = arm.firstElementChild as HTMLElement;
    const now = Date.now();
    this.place = new Spring(list(place), PAGE, () => this.moved(), 0.04);
    // It has the time to catch up since a dial was last seen.
    this.spring.jump([(now - Math.max(40 * 60_000, Math.min(6 * HOUR, now - seen)) - BASE) / HOUR]);
    dials.add(this);
    const look = () => {
      clearTimeout(this.asleep);
      // A window in the background runs on for a minute, a hidden one not at all.
      if (document.hidden) this.still();
      else if (awake.value) this.wake();
      else this.asleep = window.setTimeout(() => this.still(), 60_000);
    };
    const end = effect(() => (void life.value, void awake.value, untracked(look)));
    document.addEventListener("visibilitychange", look);
    this.stops = () => (end(), document.removeEventListener("visibilitychange", look));
  }

  get middle() {
    return BASE + this.spring.at[0]! * HOUR;
  }
  /** Where it is going. */
  get goal() {
    return BASE + this.spring.goal[0]! * HOUR;
  }
  /** What the pointer shows. */
  get shown() {
    return shownAt(this.middle, Date.now());
  }
  get moving() {
    return this.spring.moving || this.place.moving;
  }
  get where(): Required<Place> & { cx: number; cy: number } {
    const [top, radius, band, depth, pointer, x] = this.place.at as [number, number, number, number, number, number];
    return { top, radius, band, depth, pointer, x, cx: this.width / 2 + x, cy: top + radius };
  }
  /** Radians from the top of the window's piece of the dial. */
  angleAt(x: number, y: number) {
    const { cx, cy } = this.where;
    return Math.atan2(x - cx, cy - y);
  }

  go(place: Place) {
    this.place.to(list(place));
    if (this.place.moving) this.room.value = needs(this.where, this.width);
  }
  arrive({ top, radius, pointer, x }: Parameters<typeof arrive>[0]) {
    const box = this.arm.parentElement!.getBoundingClientRect(), goal = [...this.place.goal], start = Math.floor(Date.now() / HOUR) * HOUR - HOUR;
    this.place.jump([top - box.top, radius, , , pointer, x - box.left - this.width / 2]);
    this.room.value = needs(this.where, this.width);
    this.spring.jump([(start - BASE) / HOUR]);
    this.place.to(goal);
    this.home();
    return {
      hand: this.hand,
      /** Where the pointer's tip is and how it leans, where the dial's middle is, and how far the scale has turned since. */
      pose: () => {
        const { cx, cy, radius, pointer } = this.where, a = angle(this.shown, this.middle), x = box.left + cx, y = box.top + cy;
        return { tip: [x + Math.sin(a) * (radius + TIP), y - Math.cos(a) * (radius + TIP)] as const, middle: [x, y] as const, pointer, radius, lean: a + (this.tilt.at[0]! * Math.PI) / 180, turned: angle(start, this.middle), there: !this.place.moving };
      },
    };
  }
  /** The time at `x, y` when it was taken comes along with the hand. */
  drag(time: number, x: number, y: number) {
    this.to(ends(time - timeAt(this.angleAt(x, y), 0), this.since, this.until), HAND);
  }
  wheel(by: number) {
    this.to(Math.max(this.since, Math.min(this.until, this.goal + by)));
  }
  to(time: number, feel = WHEEL) {
    this.away = true;
    this.send(time, feel);
  }
  home(feel = SWING) {
    if (this.held || this.stay) return;
    this.away = false;
    this.send(home(Date.now()), feel);
  }
  private send(time: number, feel: Feel) {
    clearTimeout(this.back);
    this.spring.to([(time - BASE) / HOUR], feel);
  }
  /** Home in a while, unless it is turned again. */
  later(ms: number | null) {
    clearTimeout(this.back);
    if (ms !== null && this.away) this.back = window.setTimeout(() => this.home(), ms);
  }
  /** Nothing for a page that isn't on the screen. Coming back, it runs to now again. */
  fit(width: number) {
    const first = !this.width;
    this.width = width;
    if (!width) return this.travel?.cancel(), this.stand();
    if (first) this.home();
    this.moved();
  }

  private turned() {
    const speed = this.spring.speed[0]!;
    // The marks take the pointer's tip along a little.
    this.tilt.to([life.peek() === "full" && this.spring.moving ? Math.max(-13, Math.min(13, speed * 1.1)) : 0]);
    dialTurn.value = angle(this.middle, BASE);
    this.follow();
  }
  private moved() {
    if (!this.width) return;
    const { top, radius, band, depth, pointer, cx } = this.where;
    dialPlace.value = this.told = { x: cx, top, radius, band, depth };
    Object.assign(this.arm.style, { left: `${cx}px`, top: `${top}px`, transformOrigin: `0 ${radius}px` });
    Object.assign(this.bead.style, { left: `${cx}px`, top: `${top + band}px`, transformOrigin: `0 ${radius - band}px` });
    this.hand.style.scale = String(pointer / 60);
    this.follow();
  }
  private follow() {
    if (!this.width) return;
    if (this.moving) this.halt();
    else this.settle();
    this.changed();
  }
  /** By hand, while the dial moves, and where nothing moves by itself. */
  private halt() {
    this.travel?.cancel();
    this.arm.style.rotate = `${angle(this.shown, this.middle)}rad`;
    if (this.away || this.place.moving) this.seconds.to([0]);
  }
  /** Nobody sees the bead any more. */
  private stand() {
    this.round?.cancel();
    this.round = undefined;
  }
  private settle() {
    this.halt();
    this.room.value = 0;
    this.rested();
    const now = Date.now();
    if (this.away || life.peek() !== "full" || this.quiet) return void this.seconds.to([0]);
    // From here on the graphics card moves both, and no script runs.
    const TEN = 600_000, a = this.span();
    this.travel = this.arm.animate({ rotate: [now, now + TEN].map((t) => `${angle(t, this.middle)}rad`) }, { duration: TEN });
    if (!this.round || a !== this.ran || this.behind(now)) {
      this.stand();
      this.round = this.bead.animate({ rotate: [`${-a}rad`, `${a}rad`] }, { duration: 60_000, iterations: Infinity });
      // Under the pointer on the full minute.
      this.round.currentTime = (now + 30_000) % 60_000;
      this.ran = a;
    }
    this.seconds.to([1]);
  }
  /** Half of the seconds' scale: a little more than what is in the window. */
  span() {
    const { radius, band } = this.where;
    return Math.asin(Math.min(1, (this.width / 2 + 40) / (radius - band)));
  }

  private still() {
    this.quiet = true;
    this.travel?.cancel();
    this.arm.style.rotate = `${angle(this.shown, this.middle)}rad`;
    this.seconds.to([0]);
  }
  private wake() {
    this.quiet = false;
    seen = Date.now();
    this.tick();
    if (this.width && !this.moving) this.follow();
  }
  /** Once a minute: the figures change, and every five the dial goes one mark further. */
  private tick = () => {
    clearTimeout(this.minute);
    if (document.hidden) return;
    const now = Date.now();
    seen = now;
    if (this.width && !this.held && !this.away && this.goal !== home(now)) this.home(Math.abs(this.goal - now) < 2 * 300_000 ? MARK : SWING);
    else if (this.width && !this.moving) this.resync(now);
    this.minute = window.setTimeout(this.tick, 60_000 - (now % 60_000) + 8);
  };
  /** The graphics card counts by itself; after the computer slept it is behind. */
  private behind(now: number) {
    const off = Math.abs((Number(this.round?.currentTime) % 60_000) - ((now + 30_000) % 60_000));
    return off > 200 && off < 59_800;
  }
  private resync(now: number) {
    if (this.behind(now)) this.follow();
    else this.changed();
  }

  stop() {
    dials.delete(this);
    this.stops();
    for (const timer of [this.minute, this.back, this.asleep]) clearTimeout(timer);
    this.travel?.cancel();
    this.stand();
    // Another page's dial may have taken over.
    if (dialPlace.peek() === this.told) dialPlace.value = null;
    seen = Date.now();
  }
}
