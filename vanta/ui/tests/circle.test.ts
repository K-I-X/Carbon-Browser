import assert from "node:assert/strict";
import test from "node:test";
import { direction, nearest, type Put, RING, shapeOf, type Size, thrown } from "../src/dial/circle.ts";

const room = { width: 1280, height: 800, top: 40 }, put: Put = { edge: "right" };
const inside = (size: Size, room: { width: number; height: number; top: number }, put: Put) => {
  const { x, y, w, h } = shapeOf(size, room, put, null);
  return x >= 0 && y >= 0 && x + w <= room.width && y + h <= room.height;
};

test("every size is inside the window, wherever it was put and however small the window is", () => {
  const places: Put[] = [put, { edge: "left", ring: [-500, 9000], panel: [5000, -80] }, { edge: "right", ring: [9000, -20], panel: [-900, 4000] }];
  for (const size of ["ring", "parked", "panel", "window"] as const)
    for (const width of [480, 800, 1280, 3840]) for (const where of places) assert.ok(inside(size, { width, height: 600, top: 40 }, where), `${size} at ${width}`);
  assert.ok(inside("panel", { width: 320, height: 300, top: 40 }, put));
});

test("the dial keeps its middle when it is parked and comes back", () => {
  const ring = shapeOf("ring", room, { edge: "right", ring: [600, 300] }, null);
  assert.deepEqual([ring.x + RING / 2, ring.y + RING / 2, ring.ox], [600, 300, RING / 2]);
  const bar = shapeOf("bar", room, put, [1200, 20]);
  assert.deepEqual([bar.x + bar.ox, bar.y + bar.oy], [1200, 20]);
});

test("thrown at an edge it is held there, thrown into the window it lands where it was going", () => {
  const at = { x: 500, y: 300, w: RING, h: RING }, middle = 500 + RING / 2;
  assert.deepEqual(thrown("ring", at, [0, 0], 1280, put), { size: "ring", put: { edge: "right", ring: [middle, 300 + RING / 2] } });
  assert.equal(thrown("ring", at, [500, 0], 1280, put).put.ring![0], middle + 100);
  assert.deepEqual([thrown("ring", at, [4000, 0], 1280, put).size, thrown("ring", at, [4000, 0], 1280, put).put.edge], ["parked", "right"]);
  assert.equal(thrown("ring", at, [-4000, 0], 1280, put).put.edge, "left");
  assert.equal(thrown("parked", { x: 300, y: 300, w: 66, h: 66 }, [0, 0], 1280, put).size, "ring");
  // A panel stays a panel and lines up with the edge it comes near.
  assert.deepEqual(thrown("panel", { x: 30, y: 90, w: 392, h: 600 }, [0, 0], 1280, put), { size: "panel", put: { edge: "right", panel: [14, 90] } });
});

test("directions", () => {
  assert.ok(Math.abs(direction(1, 2) - Math.PI / 2) < 1e-9);
  // From just left of the top to just right of it is a short way, not all round.
  assert.ok(Math.abs(nearest(0.1, 2 * Math.PI - 0.1) - (2 * Math.PI + 0.1)) < 1e-9);
});
