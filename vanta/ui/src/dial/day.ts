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

/** "3 hours 12 minutes" in plain English. */
export function spell(minutes: number): string {
  const whole = Math.max(0, Math.round(minutes)), h = Math.floor(whole / 60), m = whole % 60;
  const part = (n: number, word: string) => (n ? `${n} ${word}${n === 1 ? "" : "s"}` : "");
  return [part(h, "hour"), part(m, "minute")].filter(Boolean).join(" ") || "0 minutes";
}
