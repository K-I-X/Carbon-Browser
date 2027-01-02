import assert from "node:assert/strict";
import { test } from "node:test";
import { contrast, mix } from "../src/look/theme.ts";
import { Pool } from "../src/wallpaper/pool.ts";
import { shadeFor, spots } from "../src/wallpaper/readable.ts";
import { WALLPAPERS } from "../src/wallpaper/registry.ts";
import { onRim } from "../src/wallpaper/rim.ts";

test("the shade is enough for the worst spot, and no more than that", () => {
  const ink = "#97979f", ground = "#0b0b0d";
  assert.equal(shadeFor(["#0b0b0d", "#101014"], ink, ground, 4.7), 0);
  const share = shadeFor(["#0b0b0d", "#c8ccd8"], ink, ground, 4.7);
  assert.ok(contrast(ink, mix("#c8ccd8", ground, share)) >= 4.7);
  assert.ok(contrast(ink, mix("#c8ccd8", ground, share - 0.05)) < 4.7);
  // A middle grey is nearest to other greys, but once shaded the bright spot is the hard one.
  assert.ok(contrast("#9e9e9e", mix("#f5eedc", "#000000", shadeFor(["#f5eedc", "#808080", "#101010"], "#9e9e9e", "#000000", 4.7))) >= 4.7);
  assert.ok(shadeFor(["#000000"], "#12202b", "#e9eff4", 4.7) > 0.5, "dark spots under dark words, in a light theme");
});
test("only what lies behind the words is looked at, and never past the picture's edge", () => {
  const data = new Uint8Array(4 * 2 * 4).fill(0);
  data.set([255, 255, 255, 255], 3 * 4);
  assert.deepEqual(spots({ w: 4, h: 2, data }, { x: 0, y: 0, w: 0.5, h: 0.9 }), ["#000000"]);
  assert.deepEqual(new Set(spots({ w: 4, h: 2, data }, { x: 0.5, y: -1, w: 3, h: 9 })), new Set(["#000000", "#ffffff"]));
});
test("a pool carries a ring outwards, comes to rest by itself, and is then perfectly flat", () => {
  const pool = new Pool(600, 400, 10), at = (x: number, y: number) => Math.hypot(...pool.slope.subarray((y * pool.w + x) * 2, (y * pool.w + x) * 2 + 2));
  pool.push(300, 200, 1.5);
  pool.pass(1 / 60);
  assert.equal(at(50, 20), 0);
  let reached = 0, frames = 0;
  while (!pool.still && frames++ < 1200) (pool.pass(1 / 60), (reached = Math.max(reached, at(50, 20))));
  assert.ok(reached > 0.01);
  assert.ok(frames < 720, `${frames} frames`);
  assert.ok(pool.slope.every((v) => v === 0));
});
test("the light starts where the rim was touched, going round with the clock", () => {
  const at = (x: number, y: number) => onRim(x, y, 600, 44, 9);
  assert.ok(at(100, 0) < at(500, 0) && at(500, 0) < at(600, 22) && at(600, 22) < at(300, 44) && at(300, 44) < at(0, 22));
  assert.ok(Math.abs(at(300, 1) - (300 - 9) / (2 * (582 + 26) + 2 * Math.PI * 9)) < 1e-9);
});
test("every wallpaper has its own name, and its options start inside their range", () => {
  assert.equal(new Set(WALLPAPERS.map((w) => w.id)).size, WALLPAPERS.length);
  for (const { options } of WALLPAPERS) for (const o of options) assert.ok(o.value >= o.min && o.value <= o.max && options.length <= 2);
});
