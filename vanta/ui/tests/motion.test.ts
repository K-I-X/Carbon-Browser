import assert from "node:assert/strict";
import { test } from "node:test";
import { life } from "../src/motion/life.ts";
import { busy } from "../src/motion/loop.ts";
import { edge, nearest, slots } from "../src/motion/order.ts";
import { CARD, NEEDLE, PANEL, PLATE, Spring } from "../src/motion/spring.ts";

// The loop's clock, turned by hand.
let frames: ((now: number) => void)[] = [], clock = 0;
globalThis.requestAnimationFrame = (call) => frames.push(call);
const turn = (ms: number) => {
  clock += ms;
  for (const call of frames.splice(0)) call(clock);
};
const settle = () => {
  let n = 0;
  while (busy() && n++ < 2000) turn(1000 / 60);
  return n * (1000 / 60);
};
const spring = (from: number[], feel = PANEL) => new Spring(from, feel, () => {});

test("every spring comes to rest exactly on its goal, in time, and the loop stops", () => {
  for (const [feel, most] of [[PLATE, 320], [PANEL, 520], [CARD, 520], [NEEDLE, 1000]] as const) {
    const s = spring([0], feel);
    s.to([300]);
    let reached = 0;
    for (let ms = 0; busy(); ms += 1000 / 60) (turn(1000 / 60), !reached && Math.abs(s.at[0]! - 300) < 9 && (reached = ms));
    assert.equal(s.at[0], 300);
    assert.equal(s.speed[0], 0);
    assert.ok(reached < 220, `${reached} ms`);
    s.to([0]);
    assert.ok(settle() < most);
    assert.equal(busy(), 0);
  }
});

test("the plate is on the next item within 100 ms, and only the needle and the card overshoot", () => {
  const plate = spring([0], PLATE);
  plate.to([28]);
  for (let i = 0; i < 6; i++) turn(1000 / 60);
  assert.ok(plate.at[0]! > 26 && plate.at[0]! <= 28, String(plate.at[0]));
  settle();
  const needle = spring([0], NEEDLE);
  needle.to([100]);
  let most = 0;
  while (busy()) (turn(8), (most = Math.max(most, needle.at[0]!)));
  assert.ok(most > 104 && most < 115, String(most));
});

test("caught in the middle it turns round from where it is, with the speed it has", () => {
  const s = spring([0], PANEL);
  s.to([500]);
  for (let i = 0; i < 5; i++) turn(1000 / 60);
  const { at: [at], speed: [speed] } = s;
  assert.ok(speed! > 0);
  s.to([0]);
  assert.deepEqual([s.at[0], s.speed[0]], [at, speed]);
  turn(4);
  assert.ok(s.at[0]! > at!, "it still moves on for a moment");
  settle();
  assert.equal(s.at[0], 0);
});

test("the frame rate changes nothing: 30, 60 and 240 Hz and one long stutter end in the same place", () => {
  const run = (steps: number[]) => {
    const s = spring([0, 50], CARD);
    s.to([100, -20]);
    for (const ms of steps) s.advance(ms / 1000);
    const end = [...s.at, ...s.speed];
    s.jump([0, 0]);
    settle();
    return end;
  };
  const even = (hz: number) => Array<number>(Math.round(hz / 10)).fill(1000 / hz);
  const want = run(even(60));
  for (const steps of [even(30), even(240), [1, 77, 22], [100]]) run(steps).forEach((v, i) => assert.ok(Math.abs(v - want[i]!) < 1e-6));
});

test("a ground that moves under it keeps its speed, and going back and forth a thousand times leaves no drift", () => {
  const s = spring([0], PLATE);
  s.to([40]);
  turn(16);
  const speed = s.speed[0];
  s.shift([-12]);
  assert.equal(s.speed[0], speed);
  for (let i = 0; i < 1000; i++) (s.to([i % 2 ? 40 : 0]), turn(7));
  s.to([40]);
  settle();
  assert.equal(s.at[0], 40);
});

test("off: everything is where it should be at once, and no frame is asked for. Calm: nothing overshoots", async () => {
  const s = spring([0], NEEDLE);
  life.value = "off";
  s.to([10]);
  assert.equal(s.at[0], 10);
  assert.equal(busy(), 0);
  await s.rest();
  life.value = "calm";
  s.to([110]);
  let most = 0;
  while (busy()) (turn(8), (most = Math.max(most, s.at[0]!)));
  assert.ok(most <= 110);
  life.value = "full";
});

const rows = (...heights: number[]) => {
  let y = 0;
  return heights.map((h) => ((y += h + 1), { x: 0, y: y - h - 1, w: 200, h }));
};
test("rows make room: those between the old and the new place step over by the card, the rest stay", () => {
  const all = rows(32, 32, 32, 32), held = all.splice(0, 1)[0]!, s = slots(all, held, 0, "y");
  assert.deepEqual(all.map((_, i) => s.aside(i, 0).y), [0, 0, 0]);
  assert.deepEqual(all.map((_, i) => s.aside(i, 2).y), [-33, -33, 0]);
  assert.deepEqual(s.at.map((b) => b.y), [0, 33, 66, 99]);
});
test("a row from another list opens a gap, in an empty list too", () => {
  const s = slots(rows(32, 32), { x: 9, y: 9, w: 180, h: 32 }, null, "y");
  assert.deepEqual([0, 1].map((i) => s.aside(i, 1).y), [0, 33]);
  assert.equal(s.at[2]!.y, 66);
  assert.equal(slots([], { x: 9, y: 9, w: 180, h: 32 }, null, "y").at.length, 1);
});
test("in a grid the places between move on by one, over the end of a line too", () => {
  const cell = (i: number) => ({ x: (i % 3) * 50, y: Math.floor(i / 3) * 40, w: 48, h: 38 }), all = [0, 1, 2, 3].map(cell), held = all.splice(3, 1)[0]!;
  const s = slots(all, held, 3, "both");
  assert.deepEqual(s.aside(2, 0), { x: -100, y: 40 });
  assert.deepEqual(s.aside(0, 3), { x: 0, y: 0 });
});
test("the nearest gap wins, but not by a hair", () => {
  const at = rows(32, 32, 32);
  assert.equal(nearest(at, 0, 50, "y", null), 1);
  assert.equal(nearest(at, 0, 33.5, "y", 0), 0);
  assert.equal(nearest(at, 0, 45, "y", 0), 1);
});
test("a list scrolls by itself only near its edges, faster the nearer", () => {
  assert.equal(edge(300, 0, 600), 0);
  assert.ok(edge(10, 0, 600) < edge(30, 0, 600) && edge(30, 0, 600) < 0);
  assert.ok(edge(598, 0, 600) > 0);
});
