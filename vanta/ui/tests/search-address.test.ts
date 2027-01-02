import assert from "node:assert/strict";
import { test } from "node:test";
import { tail, Writing } from "../src/search/words.ts";
import { blank, DAY, day, read, span, turned, write } from "../src/search/address.ts";
import { late, settle } from "../src/search/settle.ts";

const now = Date.parse("2027-01-02T12:00:00Z");
const kuwait = { language: null, region: "KW", safe: "strict", near: "حولي" } as const;

test("a search survives the way into the address and back", () => {
  const search = {
    ...blank('"طقس الكويت" -site:x.com & more', kuwait), kind: "images" as const, asTyped: true, language: "ar", region: null, page: 3, safe: "off" as const, near: null,
    from: Date.parse("2026-12-01"), to: Date.parse("2026-12-31") + DAY - 1, lens: "l1", plain: true, filters: { size: "large", colour: "red" },
  };
  assert.deepEqual(read(write(search, kuwait), kuwait, now), search);
  assert.equal(write(blank("otters")), "?q=otters", "what is usual isn't written");
  assert.equal(write(blank("otters", kuwait), kuwait), "?q=otters");
  assert.equal(read("?q=a&region=&near=", kuwait).region, null, "an empty region means everywhere, whatever the settings say");
});

test("a span of days stays one", () => {
  const search = read("?q=a&from=7d", undefined, now);
  assert.equal(search.from, now - 7 * DAY);
  assert.equal(span("?q=a&from=7d"), "7d");
  assert.equal(write(search, undefined, "7d"), "?q=a&from=7d");
  assert.equal(span("?q=a&from=9d"), null);
});

test("a made-up address can only make an ordinary search", () => {
  const search = read("?q=a&kind=admin&page=-4&lang=<b>&region=kuwait&from=yesterday&to=2026-99-99&safe=no&size=huge&typed=yes&lens=" + "x".repeat(99), undefined, now);
  assert.deepEqual(search, blank("a"));
  assert.equal(read("?q=" + "a".repeat(5000)).text.length, 1000);
  assert.deepEqual(read("?q=a&kind=images&size=huge&type=photo&length=long").filters, { type: "photo" });
  assert.equal(day(read("?q=a&to=2026-12-31").to!), "2026-12-31", "the last day is counted whole");
});

test("another kind keeps the words, the time and the place, and drops what it doesn't know", () => {
  const search = turned({ ...blank("a"), kind: "images", page: 4, region: "KW", filters: { size: "large" } }, "news");
  assert.deepEqual([search.kind, search.page, search.region, search.filters], ["news", 1, "KW", {}]);
});

const list = (text: string) => [...text].map((key) => ({ key }));
const text = (blocks: { key: string }[]) => blocks.map((b) => b.key).join("");

test("nothing seen moves when more arrives", () => {
  assert.equal(text(settle(list("abcd"), list("xaybzcd"), 2)), "abxyzcd");
  assert.equal(text(settle(list("abc"), list("xbya"), 3)), "abcxy", "what was seen stays, even when the newest answer no longer has it");
  assert.equal(text(settle([], list("abc"), 0)), "abc");
  assert.equal(settle([{ key: "a", n: 1 }], [{ key: "a", n: 2 }], 1)[0]!.n, 2, "the place stays, what it says is renewed");
});

test("how many would stand higher", () => {
  assert.equal(late(list("abcd"), list("abcd")), 0);
  assert.equal(late(list("abxy"), list("xaby")), 1);
  assert.equal(late(list("abxy"), list("xyab")), 2);
  assert.equal(late(list("ab"), list("abzz")), 0, "what isn't on the page isn't late");
});

test("a long path keeps the end that tells pages apart", () => {
  assert.equal(tail("/docs/gap"), "/docs/gap");
  assert.equal(tail("/en-US/docs/Web/CSS/Reference/Properties/gap"), "…/Reference/Properties/gap");
  assert.equal(tail(`/a/${"x".repeat(60)}`), `…/${"x".repeat(60)}`);
  assert.ok(tail("/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array/map/").length <= 29);
});

test("a date a source wrote in numbers is told in words, and nothing else is touched", () => {
  const en = new Writing("en", null), ar = new Writing("ar", "KW");
  assert.equal(en.dated("2027-02-25", true), "Thu, 25 Feb 2027");
  assert.equal(en.dated("2027-03-09 (expected)"), "9 Mar 2027 (expected)");
  assert.equal(ar.dated("2027-02-25 (متوقع)").replace(/\p{Cf}/gu, ""), "25 فبراير 2027 (متوقع)");
  for (const text of ["2027-02-25T10:00", "2027-99-99", "ISO 8601-2019-02", "187 m"]) assert.equal(en.dated(text), text);
});
