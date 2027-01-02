import assert from "node:assert/strict";
import { test } from "node:test";
import { graph } from "../src/search/graph.ts";
import { rows } from "../src/search/rows.ts";

const shapes = Array.from({ length: 40 }, (_, i) => ({ width: [300, 200, 1800, 0, 90][i % 5]!, height: [200, 300, 400, 0, 900][(i * 3) % 5]! }));

test("every full row is exactly as wide as the wall", () => {
  for (const width of [360, 900, 1256, 3800]) {
    const wall = rows(shapes, width, 180, 8);
    assert.equal(wall.flat().length, shapes.length);
    for (const row of wall.slice(0, -1)) assert.equal(row.reduce((a, b) => a + b, 0) + 8 * (row.length - 1), width);
    assert.ok(wall.flat().every((w) => w > 20 && Number.isInteger(w)));
  }
});
test("rows that are full stay as they are when more arrives, and an open last row waits", () => {
  const before = rows(shapes.slice(0, 17), 1000, 180, 8, true), after = rows(shapes, 1000, 180, 8);
  assert.deepEqual(after.slice(0, before.length), before);
  assert.ok(before.flat().length < 17);
  assert.equal(rows(shapes.slice(0, 2), 1000, 180, 8, true).flat().length, 2, "but never an empty wall");
});
test("a graph goes from edge to edge, its highest value on top, and one point is no graph", () => {
  const line = graph([[0, 1], [5, 3], [10, 2]], 100, 43)!;
  assert.deepEqual([line.path, line.low, line.high], ["M0.0 41.5L50.0 1.5L100.0 21.5", 1, 3]);
  assert.match(graph([[0, 2], [1, 2]], 10, 20)!.path, /M0.0 10.0L10.0 10.0/);
  assert.equal(graph([[0, 1]], 100, 40), null);
  assert.equal(graph([[3, 1], [3, 2]], 100, 40), null);
});
