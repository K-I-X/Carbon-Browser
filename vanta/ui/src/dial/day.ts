// The day dial's arithmetic. Five degrees are an hour. Times are milliseconds since 1970; hours are read from the
// computer's own clock, so a day with a clock change has its real length.
export const HOUR = 3_600_000, SLICE = 300_000, DEGREES = 5;
const RAD = Math.PI / 180;

/** Minutes browsed in one slice of five, and the page that had most of it. */
export interface Slice {
  at: number;
  minutes: number;
  title: string;
}
export interface Planned {
  at: number;
  minutes: number;
  title: string;
  note?: string;
}

/** Radians from the top of the dial, clockwise, when `middle` is under the pointer. */
export const angle = (time: number, middle: number) => (((time - middle) / HOUR) * DEGREES * RAD);
export const timeAt = (radians: number, middle: number) => middle + (radians / RAD / DEGREES) * HOUR;

/** Where the dial rests: on the middle of the five minutes that are running. So the pointer really travels from mark to
 * mark, and the dial follows by one mark when it has passed one. */
export const home = (now: number) => Math.floor(now / SLICE) * SLICE + SLICE / 2;
/** The time the pointer shows when `middle` is at the top of the dial: now, as long as that is near, and the middle when the
 * dial is turned away. In between it goes over without a jump. */
export function shownAt(middle: number, now: number) {
  const off = now - middle, t = Math.max(0, Math.min(1, (Math.abs(off) / 60_000 - 4) / 16));
  return middle + off * (1 - t * t * (3 - 2 * t));
}
/** Past its ends the dial gives a little. */
export const ends = (time: number, since: number, until: number) =>
  time < since ? since - (since - time) * 0.22 : time > until ? until + (time - until) * 0.22 : time;

export interface Tick {
  at: number;
  /** 2 on the hour, 1 on the quarter, 0 on every five minutes. */
  size: 0 | 1 | 2;
  hour: number;
}
/** The five-minute marks within `half` radians of the top. */
export function ticks(middle: number, half: number): Tick[] {
  const found: Tick[] = [], last = timeAt(half, middle), clock = new Date(0);
  for (let at = Math.ceil(timeAt(-half, middle) / SLICE) * SLICE; at <= last; at += SLICE) {
    clock.setTime(at);
    const minute = clock.getMinutes();
    found.push({ at, size: minute === 0 ? 2 : minute % 15 === 0 ? 1 : 0, hour: clock.getHours() });
  }
  return found;
}

/** The entry next to `from` in time, or the nearest one in that direction from `middle` when nothing is chosen yet. */
export function step<T extends { at: number }>(entries: readonly T[], from: T | null, middle: number, way: 1 | -1): T | null {
  const start = from?.at ?? middle;
  let best: T | null = null;
  for (const entry of entries) {
    const ahead = (entry.at - start) * way;
    if (ahead > 0 && (!best || ahead < (best.at - start) * way)) best = entry;
  }
  return best;
}

/** The browsed slice at a time. A slice is narrow, so a near miss counts. */
export function sliceAt<S extends Slice>(slices: readonly S[], time: number): S | null {
  let best: S | null = null, off = SLICE;
  for (const slice of slices) {
    const miss = Math.abs(slice.at + SLICE / 2 - time);
    if (slice.minutes > 0 && miss < off) [best, off] = [slice, miss];
  }
  return best;
}

export const dayStart = (time: number) => new Date(time).setHours(0, 0, 0, 0);
/** The same clock time some days away, whatever the length of the days between. */
export const daysAway = (time: number, days: number) => {
  const date = new Date(time);
  return date.setDate(date.getDate() + days);
};

/** Minutes browsed on the day of `time`. */
export const browsed = (slices: readonly Slice[], time: number) => {
  const from = dayStart(time), to = daysAway(from, 1);
  return Math.round(slices.reduce((sum, s) => (s.at >= from && s.at < to ? sum + s.minutes : sum), 0));
};

/** "3 h 20 min ago", for a time the dial is turned to. */
export function away(time: number, now: number): string {
  const minutes = Math.round(Math.abs(time - now) / 60_000), h = Math.floor(minutes / 60), m = minutes % 60;
  return `${[h && `${h} h`, (m || !h) && `${m} min`].filter(Boolean).join(" ")} ${time < now ? "ago" : "from now"}`;
}

/** "3 hours 12 minutes" in plain English. */
export function spell(minutes: number): string {
  const whole = Math.max(0, Math.round(minutes)), h = Math.floor(whole / 60), m = whole % 60;
  const part = (n: number, word: string) => (n ? `${n} ${word}${n === 1 ? "" : "s"}` : "");
  return [part(h, "hour"), part(m, "minute")].filter(Boolean).join(" ") || "0 minutes";
}
