import assert from "node:assert/strict";
import { test } from "node:test";
import { angle, away, browsed, dayStart, daysAway, ends, home, HOUR, shownAt, SLICE, sliceAt, spell, step, ticks, timeAt } from "../src/dial/day.ts";
import { ARC, BELOW, FLAT, reach } from "../src/dial/mark.ts";
import { countdown, minute } from "../src/dial/ring.ts";

process.env.TZ = "Europe/Berlin";
const noon = new Date(2026, 4, 12, 12).getTime(), slice = (at: number, minutes = 3) => ({ at, minutes, title: "" });

test("five degrees are an hour, both ways", () => {
  assert.ok(Math.abs(angle(noon + HOUR, noon) - (5 * Math.PI) / 180) < 1e-12);
  assert.ok(Math.abs(timeAt(angle(noon - 7 * HOUR, noon), noon) - (noon - 7 * HOUR)) < 1);
});

test("the dial rests between two marks, and the pointer shows now there and the turned time elsewhere", () => {
  const now = noon + 3 * 60_000;
  assert.equal(home(now), noon + SLICE / 2);
  assert.equal(shownAt(home(now), now), now);
  assert.equal(shownAt(now - 2 * HOUR, now), now - 2 * HOUR);
  // Going over from one to the other it never runs backwards.
  let last = -Infinity;
  for (let off = -30; off <= 30; off += 0.25) {
    const shown = shownAt(now + off * 60_000, now);
    assert.ok(shown >= last, `${off} minutes`);
    last = shown;
  }
  assert.ok(ends(noon - HOUR, noon, now) > noon - HOUR && ends(noon - HOUR, noon, now) < noon);
  assert.equal(away(now - 200 * 60_000, now), "3 h 20 min ago");
  assert.equal(away(now + 2 * HOUR, now), "2 h from now");
});

test("marks: twelve an hour, long on the hour, and a day with a clock change has its real length", () => {
  const marks = ticks(noon, angle(noon + 2 * HOUR, noon));
  assert.equal(marks.filter((t) => t.size === 2).length, 5);
  assert.equal(marks.filter((t) => t.size === 1).length, 12);
  assert.equal(marks.length, 49);
  // On 25 October 2026 two o'clock comes twice in Berlin.
  const night = new Date(2026, 9, 25, 0).getTime();
  const hours = ticks(night + 2.5 * HOUR, angle(2.6 * HOUR, 0)).filter((t) => t.size === 2).map((t) => t.hour);
  assert.deepEqual(hours, [0, 1, 2, 2, 3, 4]);
  assert.equal(daysAway(night, 1) - night, 25 * HOUR);
});

test("arrows go to the nearest entry that way, and stop at the end", () => {
  const entries = [slice(noon - 2 * HOUR), slice(noon - HOUR), slice(noon + HOUR)];
  assert.equal(step(entries, null, noon, -1), entries[1]);
  assert.equal(step(entries, entries[1]!, noon, -1), entries[0]);
  assert.equal(step(entries, entries[0]!, noon, -1), null);
  assert.equal(step(entries, null, noon, 1), entries[2]);
});

test("pointing finds the slice under the mouse or right beside it, never an empty one", () => {
  const entries = [slice(noon), slice(noon + SLICE, 0)];
  assert.equal(sliceAt(entries, noon + SLICE * 0.9), entries[0]);
  assert.equal(sliceAt(entries, noon + SLICE * 1.4), entries[0]);
  assert.equal(sliceAt(entries, noon + SLICE * 3), null);
});

test("the day's sum is that day's only, in words", () => {
  const midnight = dayStart(noon);
  assert.equal(browsed([slice(midnight - SLICE), slice(midnight, 2.4), slice(noon, 4)], noon), 6);
  assert.equal(spell(61), "1 hour 1 minute");
  assert.equal(spell(120), "2 hours");
  assert.equal(spell(0.2), "0 minutes");
});

test("the assistant's dial: the newest second is brightest, and the oldest make room", () => {
  const marks = minute(Array.from({ length: 70 }, () => ({ doing: "reading" as const, amount: 2 })));
  assert.equal(marks.length, 60);
  assert.deepEqual(marks[69 % 60], [1, 1]);
  assert.equal(marks.filter(([length]) => length === 1).length, 56);
  assert.ok(minute([]).every(([length]) => length < 0.2));
});

test("a timer's marks go out one by one", () => {
  const lit = (left: number) => countdown(25 * 60_000, left).filter(([, on]) => on === 1).length;
  assert.equal(lit(25 * 60_000), 100);
  assert.equal(lit(60_000), 4);
  assert.equal(lit(0), 0);
});

test("both hands of the mark end on one arc", () => {
  for (const a of [-27.5, -9, 20, 26.5]) {
    const r = reach(a), x = Math.sin((a * Math.PI) / 180) * r, y = BELOW + Math.cos((a * Math.PI) / 180) * r;
    assert.ok(Math.abs(Math.hypot(x, y) - ARC) < 0.01);
  }
  assert.equal(FLAT.match(/A263 263/g)?.length, 2);
});
