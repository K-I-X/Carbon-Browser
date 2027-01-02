// What the marks of the round dials say. Each mark has a length and a brightness, 0 to 1.
export type Mark = readonly [length: number, lit: number];
const REST: Mark = [0.14, 0.12];

/** One second of the assistant's work, as it was measured: microphone level, share of a page read, words written. */
export interface Second {
  doing: "listening" | "reading" | "thinking" | "writing";
  /** 0 to 1. */
  amount: number;
}
/** The last of these seconds is now. Newer marks cover the ones of a minute ago, and four stay clear ahead of the pointer. */
export function minute(seconds: readonly Second[]): Mark[] {
  const marks: Mark[] = Array.from({ length: 60 }, () => REST), last = seconds.length - 1;
  for (let i = Math.max(0, last - 55); i <= last; i++) {
    const { doing, amount } = seconds[i]!, lit = { listening: 1, reading: 0.62, thinking: 0.3, writing: 1 }[doing];
    marks[i % 60] = [0.14 + 0.86 * Math.max(0, Math.min(1, amount)), i === last ? 1 : lit];
  }
  return marks;
}

/** A timer's marks: one for each `each` milliseconds, longer on the minute, longest every five minutes (or every minute of a short one). */
export function countdown(total: number, left: number): Mark[] {
  const minutes = total / 60_000, each = [5_000, 10_000, 15_000, 30_000, 60_000, 300_000].find((e) => total / e <= 120) ?? 600_000;
  const long = minutes > 90 ? 15 * 60_000 : minutes > 10 ? 5 * 60_000 : 60_000, middle = long / 5;
  return Array.from({ length: Math.ceil(total / each) }, (_, i) => [
    i * each % long === 0 ? 1 : i * each % middle === 0 ? 0.62 : 0.3,
    i * each < left ? 1 : 0.06,
  ]);
}
