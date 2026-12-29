import test from "node:test"
import assert from "node:assert/strict"
import { answer, convert, siteSearch, sum } from "../src/answers.ts"

test("sums", () => {
  for (const [q, want] of [["2+2", 4], ["2 + 3 * 4", 14], ["(2+3)*4", 20], ["2^3^2", 512], ["-2^2", -4], ["2^-1", .5], ["15% of 80", 12], ["10 % 3", 1], ["50%", .5], ["1,234 + 1", 1235], ["3 x 4", 12], ["6 ÷ 4", 1.5], ["sqrt(16) + abs(-2)", 6], ["2*pi", 2 * Math.PI], ["0.1+0.2=", .1 + .2]] as const) assert.equal(sum(q), want, q)
  for (const q of ["", "hello", "2+", "(2", "1/0", "2 3", "constructor(1)", "4x", "2+2 cats"]) assert.equal(sum(q), undefined, q)
})
test("conversions", () => {
  assert.equal(convert("5 km in miles")!.value.toFixed(4), "3.1069"); assert.equal(convert("212 f to c")!.value, 100); assert.equal(convert("0c to k")!.value, 273.15)
  assert.equal(convert("1,000 g to kg")!.value, 1); assert.equal(convert("90 min in hours")!.value, 1.5)
  for (const q of ["5 km in kg", "5 cats in dogs", "km in miles", "5 km in km"]) assert.equal(convert(q), undefined, q)
})
test("the address bar only answers what's meant as a sum", () => {
  assert.deepEqual(answer("0.1+0.2"), { show: "0.3", copy: "0.3" }); assert.deepEqual(answer("1000*1000"), { show: "1,000,000", copy: "1000000" }); assert.deepEqual(answer("10 in to cm"), { show: "25.4 cm", copy: "25.4" })
  for (const q of ["2026", "2026-12-29", "12/29/2026", "555-1234", "1.2.3", "youtube.com", "c++", "https://a.com/1-2", "how to make a (good) cake"]) assert.equal(answer(q), undefined, q)
})
test("site shortcuts", () => {
  assert.equal(siteSearch("!yt lofi beats")!.url, "https://www.youtube.com/results?search_query=lofi%20beats"); assert.equal(siteSearch("cell division !W")!.name, "Wikipedia")
  for (const q of ["!yt", "!zz cats", "wow!", "hi !", "a & b"]) assert.equal(siteSearch(q), undefined, q)
})
