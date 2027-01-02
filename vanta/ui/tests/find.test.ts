// Finding: Ctrl+K, the settings' search, what was used before, times to snooze until, and completion.
import assert from "node:assert/strict";
import { test } from "node:test";
import { carry } from "../src/address/carry.ts";
import type { Def } from "../src/api/gen/Def.ts";
import { count, worth } from "../src/command/count.ts";
import { fold, marks, query, ready, score } from "../src/command/fuzzy.ts";
import { rank, type Entry } from "../src/command/sources.ts";
import { readTime, times } from "../src/command/time.ts";
import { findSettings } from "../src/settings/find.ts";
import lists from "../src/mock/lists.json" with { type: "json" };

const first = (text: string, titles: string[]) => titles.map((title) => ({ title, fits: score(query(text), ready(title)) })).filter((t) => t.fits).sort((a, b) => b.fits - a.fits).map((t) => t.title);

test("the beginning beats the middle, letters of words count, and a slip is forgiven", () => {
  assert.deepEqual(first("tab", ["Stable", "New tab", "Tab to the left"]), ["Tab to the left", "New tab", "Stable"]);
  assert.deepEqual(first("ngw", ["New Ghost window", "New window"]), ["New Ghost window"]);
  assert.deepEqual(first("settigns", ["Settings", "Next tab"]), ["Settings"]);
  assert.deepEqual(first("xyz", ["Settings"]), []);
  assert.deepEqual(first("window new", ["New window"]), ["New window"], "in any order");
});
test("accents and other alphabets", () => {
  assert.equal(fold("Łódź Ünter"), "lodz unter");
  assert.deepEqual(first("zurich", ["Zürich"]), ["Zürich"]);
  assert.deepEqual(first("الكويت", ["مدينة الكويت"]), ["مدينة الكويت"]);
  const title = "Straße nach Zürich", spans = marks(query("zur"), ready(title));
  assert.deepEqual(spans.map(([a, b]) => title.slice(a, b)), ["Zür"]);
});
test("what was used lately comes first among equals, and old use fades", () => {
  const now = Date.now(), entries: Entry[] = ["a", "b"].map((id) => ({ id, title: "Same words", learn: id })), day = 86_400_000;
  const used = count(count({}, "b", now), "b", now);
  assert.equal(rank(entries, query("same"), (id) => worth(used, id, now), now, 5).hits[0]!.entry.id, "b");
  assert.ok(worth(used, "b", now + 60 * day) < worth(used, "b", now) / 3);
  assert.deepEqual(Object.keys(count(used, "c", now + 400 * day)), ["c"], "what counts for nothing is forgotten");
  assert.deepEqual(rank([{ id: "t1", title: "News", last: now - 5 * day }, { id: "t2", title: "News", last: now - 60_000 }], query("news"), () => 0, now, 1), { ...rank([{ id: "t2", title: "News", last: now - 60_000 }], query("news"), () => 0, now, 1), rest: 1 });
});
test("10,000 entries are searched within a frame, once they are ready", () => {
  const words = ["moon", "harbour", "dough", "redshift", "invoice", "lens", "sailing", "الكويت", "tape", "garden"];
  const entries: Entry[] = Array.from({ length: 10_000 }, (_, i) => ({ id: `${i}`, title: `${words[i % 10]} ${words[(i * 7) % 9]} ${i}`, note: `example${i}.org/${words[i % 7]}` }));
  const go = (text: string) => {
    const from = performance.now(), { hits } = rank(entries, query(text), () => 0, 0, 5);
    return [performance.now() - from, hits.length] as const;
  };
  go("warm");
  const took = ["h", "har", "harbour", "harbour sail", "gardne", "zzzz"].map(go);
  assert.ok(took.slice(0, 5).every(([, hits]) => hits === 5));
  const middle = took.map(([ms]) => ms).sort((a, b) => a - b)[3]!;
  console.log(`# 10,000 entries: ${took.map(([ms]) => ms.toFixed(1)).join(", ")} ms`);
  // Generous, because other programs run on the same computer.
  assert.ok(middle < 60, `${middle} ms`);
});

test("when a snoozed tab comes back", () => {
  const now = new Date(2027, 0, 2, 13, 30).getTime(), day = (d: number, h: number, m = 0) => new Date(2027, 0, d, h, m).getTime(); // A Saturday.
  for (const [words, until] of [
    ["20 min", now + 20 * 60_000], ["in 2h", now + 7_200_000], ["3 days", day(5, 13, 30)], ["tomorrow", day(3, 9)], ["tomorrow 7:15", day(3, 7, 15)], ["tom 8pm", day(3, 20)],
    ["15:00", day(2, 15)], ["9", day(3, 9)], ["today 18", day(2, 18)], ["tonight", day(2, 20)], ["tonight 9", day(2, 21)], ["mon", day(4, 9)], ["fri 14:30", day(8, 14, 30)], ["saturday", day(9, 9)],
  ] as const) assert.equal(readTime(words, now), until, words);
  for (const words of ["", "today 9", "25:00", "13pm", "0 min", "someday", "400 days", "s"]) assert.equal(readTime(words, now), undefined, words);
  for (let hour = 0; hour < 24 * 8; hour++) for (const { title, until } of times(now + hour * 3_600_000)) assert.ok(until > now + hour * 3_600_000, `${title} after ${hour} hours`);
});

test("a completion is carried on while one types into it", () => {
  assert.equal(carry({ text: "git", rest: "hub.com" }, "gith"), "ub.com");
  assert.equal(carry({ text: "git", rest: "Hub.com" }, "gith"), "ub.com");
  assert.equal(carry({ text: "git", rest: "hub.com" }, "gitl"), null);
  assert.equal(carry({ text: "git", rest: "hub.com" }, "gi"), null, "deleting");
  assert.equal(carry({ text: "git", rest: "hub.com" }, "git"), null);
});

test("settings are found by the words people use", () => {
  const found = (text: string) => findSettings(lists.settings as unknown as Def[], text).map((f) => f.def.key);
  assert.equal(found("theme")[0], "appearance.theme");
  for (const [words, key] of [["dark", "appearance.nightTheme"], ["hotkeys", "keyboard.shortcuts"], ["animation", "appearance.life"], ["google", "search.engine"], ["memory", "tabs.sleep"], ["background picture", "appearance.wallpaper"]] as const)
    assert.ok(found(words).includes(key), `${words}: ${found(words).slice(0, 5)}`);
  assert.deepEqual(found("qqqqqq"), []);
});
