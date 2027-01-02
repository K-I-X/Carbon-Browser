import assert from "node:assert/strict";
import { test } from "node:test";
import { heading, place } from "../src/controls/place.ts";
import { graduate, keyWords, pressed, snap, typed } from "../src/controls/words.ts";

const room = { w: 1000, h: 800 };
test("a menu goes where there is room, and never outside the window", () => {
  const key = { x: 100, y: 10, w: 28, h: 28 };
  assert.deepEqual(place(key, { w: 200, h: 300 }, room, "below", "start", 4), { x: 100, y: 42, side: "below", height: 752 });
  assert.equal(place({ ...key, y: 700 }, { w: 200, h: 300 }, room, "below", "start", 4).side, "above");
  assert.equal(place({ ...key, y: 700 }, { w: 200, h: 300 }, room, "below", "start", 4).y, 396);
  assert.equal(place({ ...key, x: 900 }, { w: 200, h: 300 }, room, "below", "start", 4).x, 728, "lines up with the other end");
  assert.equal(place({ x: 990, y: 400, w: 0, h: 0 }, { w: 200, h: 100 }, room, "below", "start", 0).x, 790, "left of the mouse, not under it");
  assert.equal(place({ x: 800, y: 100, w: 190, h: 26 }, { w: 200, h: 100 }, room, "right", "start", -3).side, "left", "a submenu turns");
  const tall = place(key, { w: 200, h: 2000 }, room, "below", "start", 4);
  assert.equal(tall.y + tall.height, 794, "a tall one scrolls");
  const tiny = place(key, { w: 600, h: 90 }, { w: 480, h: 200 }, "below", "start", 4);
  assert.equal(tiny.x, 6);
});

test("moving towards an open submenu is told from moving along the menu", () => {
  const sub = { x: 300, y: 100, w: 200, h: 200 };
  assert.ok(heading({ x: 200, y: 110 }, { x: 220, y: 130 }, sub));
  assert.ok(!heading({ x: 200, y: 110 }, { x: 200, y: 130 }, sub), "straight down");
  assert.ok(!heading({ x: 220, y: 110 }, { x: 200, y: 130 }, sub), "away");
  assert.ok(heading({ x: 600, y: 110 }, { x: 580, y: 130 }, sub), "a submenu on the left");
});

test("shortcuts are written the way the program writes them", () => {
  const e = (keyCode: number, held = "") => pressed({ keyCode, ctrlKey: held.includes("c"), altKey: held.includes("a"), shiftKey: held.includes("s") });
  assert.equal(e(84, "cs"), "Ctrl+Shift+T");
  assert.equal(e(188, "c"), "Ctrl+Comma");
  assert.equal(e(123), "F12");
  assert.equal(e(101, "a"), "Alt+5", "the number pad");
  assert.equal(e(17, "c"), undefined, "Ctrl alone");
  assert.equal(keyWords("Ctrl+Shift+Comma"), "Ctrl Shift ,");
  assert.equal(keyWords("Alt+Left"), "Alt ←");
});

test("letters find a line, and the same letter again the next one", () => {
  const names = ["Obsidian", "Eclipse", "Émerald", "Glacier"];
  assert.equal(typed(names, "e", -1), 1);
  assert.equal(typed(names, "ee", 1), 2);
  assert.equal(typed(names, "em", 1), 2);
  assert.equal(typed(names, "x", 0), -1);
  assert.equal(typed([], "x", -1), -1);
});

test("a scale has marks at round values, and not too many", () => {
  const zoom = graduate(25, 500, 5);
  assert.ok(zoom.length <= 51);
  const values = zoom.map((m) => 25 + m.at * 475);
  assert.ok(values.every((v) => Math.abs(v / 10 - Math.round(v / 10)) < 1e-6), values.join());
  assert.ok(zoom.some((m, i) => m.long && Math.round(values[i]!) === 100));
  const corners = graduate(0, 16, 1);
  assert.equal(corners.length, 17);
  assert.ok(corners[0]!.long && corners.at(-1)!.long && corners[0]!.at === 0 && corners.at(-1)!.at === 1);
  assert.equal(snap(0.3000001, 0, 1, 0.1), 0.3);
  assert.equal(snap(99, 0, 10, 1), 10);
});
