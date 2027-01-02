// The codes below were read back by a real decoder (zxing) when they were made, as were codes of every size up to the largest.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { test } from "node:test";
import { qr } from "../src/tools/qr.ts";

const print = (text: string) => {
  const rows = qr(text)!;
  return `${rows.length} ${createHash("sha256").update(rows.map((r) => r.map(Number).join("")).join("\n")).digest("hex").slice(0, 16)}`;
};
const EXPECTED = ["25 b1d1b2fb69a09369", "29 e052a8f2db78df76", "57 06e0ed54504cdd63", "117 c0e86ef35116023b"];
test("a code is what it was when a decoder read it", () => {
  assert.deepEqual(["https://vanta.example/", "https://ar.wikipedia.org/wiki/الكويت", `https://a.example/?q=${"x1-".repeat(60)}`, "x".repeat(997)].map(print), EXPECTED);
});
test("an address that no phone could read has no code", () => {
  assert.equal(qr("x".repeat(998)), null);
  assert.equal(qr("ب".repeat(499)), null, "bytes count, not letters");
});
