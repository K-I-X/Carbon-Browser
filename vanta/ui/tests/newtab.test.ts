// The new tab page: what is saved as lines, where things stand, and that the pictures of choices are the program's choices.
import assert from "node:assert/strict";
import { test } from "node:test";
import { THEMES } from "../src/look/themes.ts";
import lists from "../src/mock/lists.json" with { type: "json" };
import { optionsOf, placed, withOption, written, type Size } from "../src/pages/newtab/options.ts";
import { places } from "../src/pages/newtab/places.ts";
import { hexOf, hslOf } from "../src/settings/hsl.ts";

test("a wallpaper's tuning is a line for each changed part", () => {
  const lines = withOption(withOption(["silver.flow=2"], "metal", "grain", 0.51234), "metal", "grain", 0.25);
  assert.deepEqual(lines, ["silver.flow=2", "metal.grain=0.25"]);
  assert.deepEqual(optionsOf(lines, "metal"), { grain: 0.25 });
  assert.deepEqual(withOption(lines, "metal", "grain", null), ["silver.flow=2"]);
  assert.deepEqual(optionsOf(["metal.grain=", "metal.grain=1..2", 7, null, "nonsense"], "metal"), {});
  assert.deepEqual(optionsOf("no list", "metal"), {});
});
test("widgets this VANTA doesn't know, and sizes they don't have, do no harm", () => {
  const all = [{ id: "closed", sizes: ["wide", "small"] as Size[] }, { id: "spaces", sizes: ["small"] as Size[] }];
  const list = placed(["spaces tall", "later large", "closed small", "closed wide", 3], all);
  assert.deepEqual(list, [{ id: "spaces", size: "small" }, { id: "closed", size: "small" }]);
  assert.deepEqual(written(list), ["spaces small", "closed small"]);
});
test("the glass never covers the scale, in any window", () => {
  for (const productive of [false, true]) for (const width of [240, 480, 1386, 2300, 3840]) for (const height of [300, 640, 852, 1400, 2100]) {
    const { dial, field, board, wide } = places(width, height, productive), inner = dial.radius - dial.band;
    const corner = dial.top + dial.radius - Math.sqrt(inner ** 2 - (wide / 2) ** 2);
    assert.ok(field >= corner, `${width} by ${height}`);
    assert.ok(board > field && wide <= width && dial.depth > 0);
  }
});
test("there is a picture for each of the program's choices", () => {
  const options = (key: string) => {
    const kind = lists.settings.find((s) => s.key === key)!.kind as { options?: { value: string }[] };
    return kind.options!.map((o) => o.value);
  };
  assert.deepEqual(THEMES.map((t) => t.id).sort(), options("appearance.theme").filter((id) => id !== "custom").sort());
});
test("colours go to hue, strength and lightness and back", () => {
  for (const hex of ["#000000", "#ffffff", "#c8322f", "#2f6ec8", "#8a8a8a"]) {
    const back = hexOf(...hslOf(hex)), far = [1, 3, 5].map((i) => Math.abs(parseInt(back.slice(i, i + 2), 16) - parseInt(hex.slice(i, i + 2), 16)));
    assert.ok(Math.max(...far) <= 4, `${hex} came back as ${back}`);
  }
});
