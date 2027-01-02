import assert from "node:assert/strict";
import { test } from "node:test";
import type { SplitShape } from "../src/api/gen/SplitShape.ts";
import { drag, even, lines, parts, plan } from "../src/window/split.ts";

const shapes: [SplitShape, number][] = [["columns", 2], ["rows", 2], ["columns", 3], ["rows", 3], ["mainLeft", 3], ["grid", 4]];
test("every shape fills the area, and its lines are on the edges of its pages", () => {
  for (const [shape, count] of shapes) {
    const cut = { shape, at: even(shape, count) }, all = parts(cut, count);
    assert.equal(all.length, count);
    assert.ok(Math.abs(all.reduce((sum, p) => sum + p.w * p.h, 0) - 1) < 1e-9, shape);
    for (const l of lines(cut, count)) assert.ok(all.some((p) => Math.abs((l.axis === "x" ? p.x : p.y) - l.at) < 1e-9), shape);
  }
});
test("a line catches in the middle and stays away from its neighbours", () => {
  assert.deepEqual(drag({ shape: "columns", at: [0.4] }, 2, 0, 0.507), [0.5]);
  assert.deepEqual(drag({ shape: "columns", at: [0.4] }, 2, 0, 0.99), [0.85]);
  const [, second] = drag({ shape: "columns", at: [0.4, 0.7] }, 3, 1, 0.1);
  assert.ok(Math.abs(second! - 0.55) < 1e-9);
});
test("dropping a tab on the page", () => {
  assert.deepEqual(plan(["a"], undefined, "t", 0.1, 0.5), { tabs: ["t", "a"], shape: "columns", at: [0.5] });
  assert.deepEqual(plan(["a"], undefined, "t", 0.5, 0.95), { tabs: ["a", "t"], shape: "rows", at: [0.5] });
  assert.equal(plan(["a"], undefined, "t", 0.5, 0.5), null, "the middle opens it");
  assert.equal(plan(["a"], undefined, "a", 0.1, 0.5), null, "nothing to split it with");
  const two = { shape: "columns" as const, at: [0.5] };
  assert.deepEqual(plan(["a", "b"], two, "t", 0.5, 0.5)?.tabs, ["a", "t", "b"]);
  assert.deepEqual(plan(["a", "b"], two, "t", 0.75, 0.9), { tabs: ["a", "b", "t"], shape: "mainLeft", at: [0.5, 0.5] });
  assert.deepEqual(plan(["a", "b"], two, "b", 0.1, 0.5)?.tabs, ["b", "a"], "a tab that is in it changes its place");
  const three = { shape: "columns" as const, at: even("columns", 3) };
  assert.deepEqual(plan(["a", "b", "c"], three, "t", 0.9, 0.1), { tabs: ["a", "t", "b", "c"], shape: "grid", at: [0.5, 0.5] });
  const four = { shape: "grid" as const, at: [0.5, 0.5] };
  assert.deepEqual(plan(["a", "b", "c", "d"], four, "t", 0.9, 0.9)?.tabs, ["a", "b", "c", "t"], "a fifth takes the place of the one under it");
  assert.deepEqual(plan(["a", "b", "c", "d"], four, "a", 0.9, 0.9)?.tabs, ["d", "b", "c", "a"], "two change places");
});
