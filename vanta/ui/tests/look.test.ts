import assert from "node:assert/strict";
import { test } from "node:test";
import { colours, contrast, isDark, mix, pairs, problem, readTheme, shift, type Hex, type Theme } from "../src/look/theme.ts";
import { THEMES } from "../src/look/themes.ts";

test("contrast is WCAG's, and shifting keeps the colour", () => {
  assert.equal(contrast("#000000", "#ffffff"), 21);
  assert.ok(Math.abs(contrast("#777777", "#ffffff") - 4.48) < 0.01);
  assert.equal(shift("#c8322f", 0), "#c8322f");
  assert.equal(shift("#c8322f", 1), "#ffffff");
  assert.equal(shift("#c8322f", -1), "#000000");
});

test("twelve themes, light ones among them, the owner's colours untouched", () => {
  assert.deepEqual(THEMES.map((t) => t.id), ["obsidian", "glacier", "eclipse", "inferno", "titanium", "aurora", "royal", "spectre", "nebula", "monochrome", "sandstone", "emerald"]);
  assert.deepEqual(THEMES.filter((t) => !isDark(t)).map((t) => t.id), ["glacier", "sandstone"]);
  const { bg, bg2, up, ink, ink2 } = colours(THEMES[0]!);
  assert.deepEqual([bg, bg2, up, ink, ink2], ["#09090b", "#111114", "#19191d", "#f5f5f7", "#97979f"]);
});

// Hard ones on purpose: too dark, too light, garish, and grey in the middle where neither ink is at home.
const ACCENTS: (Hex | undefined)[] = [undefined, "#000000", "#ffffff", "#ffff00", "#0000ff", "#777777", "#ff00ff", "#00ff88", "#c0392b"];

test("everything can be read, in every theme, with any accent, with more contrast, and with the window see-through", () => {
  for (const theme of THEMES)
    for (const accent of ACCENTS)
      for (const strong of [false, true]) {
        const c = colours(theme, { accent, strong, glass: 1 });
        const name = `${theme.id}, accent ${accent ?? "its own"}${strong ? ", strong" : ""}`;
        for (const [what, front, behind, least] of pairs(c)) assert.ok(contrast(front, behind) >= least, `${name}: ${what} is ${contrast(front, behind).toFixed(2)}, needs ${least}`);
        // What Windows shows behind the window at its worst, through as much of it as the colours allow.
        const shows = 1 - parseInt(c.window.slice(7), 16) / 255;
        const window = mix(c.bg, isDark(theme) ? "#383838" : "#d6d6d6", shows);
        for (const text of [c.ink, c.ink2, c.soft]) assert.ok(contrast(text, window) >= 4.45, `${name}: text on the window is ${contrast(text, window).toFixed(2)}`);
        if (strong) assert.ok(shows === 0 && contrast(c.ink2, c.up) >= 7 && contrast(c.edge, c.up) >= 4.5, name);
      }
});

test("a theme from a file is checked and cleaned", () => {
  const good = { id: "mine", name: " Mine ", about: "Moss", window: "#0A100A", raised: "#182018", ink: "#F0F5F0", accent: "#88CC88", evil: "<script>" };
  const read = readTheme(good) as Theme;
  assert.deepEqual(read, { id: "mine", name: "Mine", about: "Moss", window: "#0a100a", raised: "#182018", ink: "#f0f5f0", accent: "#88cc88" });
  for (const theme of THEMES) assert.deepEqual(readTheme(JSON.parse(JSON.stringify(theme))), theme, "what is saved reads back the same");
  for (const [change, why] of [
    [{ ink: "#555555" }, /can't be read.*lighter/],
    [{ window: "#ffffff" }, /can't be read/],
    [{ window: "#777777", raised: "#777777", ink: "#ffffff" }, /can't be read|couldn't be read/],
    [{ accent: "red" }, /accent colour/],
    [{ raised: undefined }, /raised colour/],
    [{ ink2: 7 }, /second text/],
    [{ name: "a\u0000b" }, /no name/],
    [{ id: "../x" }, /no name/],
    [{ metal: { tint: [1, 2, 3], dark: 0, lamp: 0 } }, /metal/],
    [{ glass: 99 }, /see-through/],
  ] as const) {
    const said = readTheme({ ...good, ...change });
    assert.ok(typeof said === "string" && why.test(said) && said.endsWith("."), `${JSON.stringify(change)}: ${JSON.stringify(said)}`);
  }
  for (const odd of [null, 1, "x", [], {}]) assert.equal(typeof readTheme(odd), "string");
  assert.equal(problem(THEMES[0]!), undefined);
});
