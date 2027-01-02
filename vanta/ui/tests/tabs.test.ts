import assert from "node:assert/strict";
import { test } from "node:test";
import type { Folder } from "../src/api/gen/Folder.ts";
import type { Tab } from "../src/api/gen/Tab.ts";
import type { TabsState } from "../src/api/gen/TabsState.ts";
import { between, landing, pinsOf, rowsOf, type Row } from "../src/tabs/rows.ts";
import { BARE, widths, type Item } from "../src/tabs/strip.ts";
import { later, since, unread } from "../src/tabs/times.ts";

const tab = (id: string, more: Partial<Tab> = {}) => ({ id, space: "s", folder: null, pinned: false, snoozedUntil: null, ...more }) as Tab;
const folder = (id: string, more: Partial<Folder> = {}): Folder => ({ id, space: "s", parent: null, name: id, color: "f1", icon: null, collapsed: false, ...more });
const state = (more: Partial<TabsState>): TabsState => ({ tabs: [], folders: [], splits: [], space: "s", active: null, ...more });
const draw = (rows: Row[]) => rows.map((r) => `${"-".repeat(r.depth)}${r.id}`).join(" ");

const nested = state({
  tabs: [tab("p", { pinned: true }), tab("a"), tab("b", { folder: "f" }), tab("c", { folder: "g" }), tab("d", { folder: "f" }), tab("e"), tab("z", { snoozedUntil: 9 }), tab("other", { space: "s2" })],
  folders: [folder("f"), folder("g", { parent: "f" }), folder("empty")],
});
test("rows: folders stand where their first tab is, one in another, empty ones at the end", () => {
  assert.equal(draw(rowsOf(nested, "s")), "a f -b -g --c -d e empty");
  assert.equal(draw(pinsOf(nested, "s")), "p");
  const shut = { ...nested, folders: nested.folders.with(0, folder("f", { collapsed: true })) };
  assert.equal(draw(rowsOf(shut, "s")), "a f e empty");
  assert.equal(draw(rowsOf(shut, "s", "all")), draw(rowsOf(nested, "s")));
});
test("rows: a folder inside itself doesn't hang", () => {
  const ring = state({ tabs: [tab("a", { folder: "f" })], folders: [folder("f", { parent: "g" }), folder("g", { parent: "f" })] });
  assert.equal(draw(rowsOf(ring, "s")), "a");
});
test("rows: a split is one row", () => {
  const split = state({ tabs: [tab("a"), tab("b"), tab("c")], splits: [{ id: "x", tabs: ["a", "b"], shape: "columns", at: [0.5] }] });
  assert.equal(draw(rowsOf(split, "s")), "x c");
});
test("landing: the folder follows the rows around the gap, and the hand where both are right", () => {
  const rows = rowsOf(nested, "s");
  assert.deepEqual(landing(rows, 0), { folder: null, before: "a", depth: 0 });
  assert.deepEqual(landing(rows, 2), { folder: "f", before: "b", depth: 1 }, "right under an open folder is inside it");
  assert.deepEqual(landing(rows, 5, 2), { folder: "g", before: "d", depth: 2 });
  assert.deepEqual(landing(rows, 5, 0), { folder: "f", before: "d", depth: 1 }, "not further out than the row below");
  assert.deepEqual(landing(rows, 6, 0), { folder: null, before: "e", depth: 0 });
  assert.deepEqual(landing(rows, 6, 1), { folder: "f", before: "e", depth: 1 });
  assert.deepEqual(landing(rows, rows.length), { folder: null, before: null, depth: 0 });
});
test("selecting with Shift, in both directions", () => {
  assert.deepEqual(between(["a", "b", "c", "d"], "c", "a"), ["a", "b", "c"]);
  assert.deepEqual(between(["a", "b"], "gone", "b"), ["b"]);
});

const strip = (count: number): Item[] => Array.from({ length: count }, (_, i) => ({ id: `${i}`, used: i, active: i === 0 }));
test("top tabs: titles or nothing, never more than there is room", () => {
  for (const [count, room] of [[3, 1000], [12, 1000], [25, 1000], [8, 300]] as const) {
    const all = [...widths(strip(count), room).values()];
    assert.ok(all.every((w) => w === BARE || w >= 96), `${count} in ${room}: ${all}`);
    if (count * BARE + 90 < room) assert.ok(all.reduce((a, b) => a + b) <= room, `${count} in ${room}`);
  }
  const some = widths(strip(12), 800);
  assert.ok(some.get("11")! > BARE && some.get("1") === BARE, "the ones used last keep their words");
});

test("times: how long it slept", () => {
  assert.deepEqual([0, 59_000, 60_000, 3_600_000 * 5, 86_400_000 * 2].map((ms) => since(0, ms)), ["", "", "1 min", "5 h", "2 d"]);
});
test("snooze: only times that are still to come and make sense", () => {
  const at = (text: string) => later(new Date(text), "en-GB").map((l) => `${l.label}: ${l.note}`);
  assert.deepEqual(at("2027-01-06T10:00"), ["In three hours: 13:00", "This evening: 18:00", "Tomorrow morning: 9:00", "At the weekend: Sat 9 Jan", "Next Monday: Mon 11 Jan"]);
  assert.deepEqual(at("2027-01-08T22:30"), ["Tomorrow morning: 9:00", "Next Monday: Mon 11 Jan"], "Friday night: tomorrow is the weekend");
  for (const when of later(new Date("2027-01-10T17:45"))) assert.ok(when.until - Date.parse("2027-01-10T17:45") >= 1_800_000);
});

test("unread: the number sites put in brackets, and nothing else", () => {
  assert.deepEqual(["Inbox (4) - me", "(12) Videos", "(99+) Chat", "Inbox", "Plan (draft)", "Report (2024)"].map(unread), [4, 12, 99, 0, 0, 0]);
});
