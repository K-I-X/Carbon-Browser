// The window in every width, theme and way of seeing: nothing outside, nothing on top of something else, words to be read. SHOTS=<folder> keeps pictures.
import assert from "node:assert/strict";
import { browser, done, errors, open, until } from "./kit.mjs";

const shot = (page, name) => process.env.SHOTS && page.screenshot({ path: `${process.env.SHOTS}/look-${name}.png` });
/** What can be pressed in the bars, each with its place: none may be outside the window or under another one. */
const faults = (page) => page.evaluate(() => {
  const wrong = [], keys = [...document.querySelectorAll(".w-bar button, .w-bar input, .t-strip button, .t-foot button, .w-captions button")].filter((e) => e.checkVisibility({ visibilityProperty: true }) && !e.closest(".t-row"));
  const boxes = keys.map((e) => [e, e.getBoundingClientRect()]).filter(([, b]) => b.width && b.height), name = (e) => e.getAttribute("aria-label") ?? e.textContent;
  for (const [e, b] of boxes) {
    if (b.left < -0.5 || b.right > innerWidth + 0.5 || b.bottom > innerHeight + 0.5) wrong.push(`${name(e)} is outside: ${Math.round(b.left)}–${Math.round(b.right)} of ${innerWidth}`);
    for (const [f, c] of boxes) if (e !== f && !e.contains(f) && !f.contains(e) && e.compareDocumentPosition(f) & 4 && Math.min(b.right, c.right) - Math.max(b.left, c.left) > 1 && Math.min(b.bottom, c.bottom) - Math.max(b.top, c.top) > 1) wrong.push(`${name(e)} lies on ${name(f)}`);
  }
  for (const e of document.querySelectorAll(".w-bar, .t-strip")) if (e.scrollWidth > e.clientWidth + 1) wrong.push(`${e.className} is ${e.scrollWidth - e.clientWidth} too wide`);
  return wrong;
});
const check = async (page, what) => assert.deepEqual(await faults(page), [], what);

for (const layout of ["vertical", "horizontal"]) for (const width of [480, 640, 900, 1280, 1920, 3840]) {
  const page = await open(`set=tabs.layout:${layout}`, { width, height: width > 2000 ? 1600 : 800 });
  await shot(page, `${layout}-${width}`);
  await check(page, `${layout} ${width}`);
  await page.close();
}
// 200 %: half as many pixels for the same window.
for (const layout of ["vertical", "horizontal"]) {
  const page = await open(`set=tabs.layout:${layout}`, { width: 683, height: 384, deviceScaleFactor: 2 });
  await shot(page, `${layout}-200`);
  await check(page, `${layout} 200 %`);
  await page.close();
}
for (const theme of ["obsidian", "glacier", "eclipse", "inferno", "titanium", "aurora", "royal", "spectre", "nebula", "monochrome", "sandstone", "emerald"]) {
  const page = await open(`set=tabs.layout:vertical,appearance.theme:${theme}`);
  await shot(page, `theme-${theme}`);
  // Words on what they lie on, as the browser paints them: at least 4.5 to 1 for titles, 3 to 1 for the quiet ones.
  const weak = await page.evaluate(() => {
    const at = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
    const read = (c) => (at.clearRect(0, 0, 1, 1), (at.fillStyle = c), at.fillRect(0, 0, 1, 1), [...at.getImageData(0, 0, 1, 1).data]);
    const light = ([r, g, b]) => [r, g, b].map((v) => ((v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)).reduce((s, v, i) => s + v * [0.2126, 0.7152, 0.0722][i], 0);
    const ground = light(read(getComputedStyle(document.documentElement).getPropertyValue("--bg")));
    const ratio = (c) => (([a, b]) => (a + 0.05) / (b + 0.05))([light(read(c)), ground].sort((a, b) => b - a));
    return [...document.querySelectorAll(".t-row:not([data-on]) .t-name, .t-new .t-name, .w-space, .t-count")].map((e) => [e.textContent, +ratio(getComputedStyle(e).color).toFixed(2), e.closest('[data-life="asleep"]') || e.closest(".t-new, .t-count") ? 3 : 4.5]).filter(([, r, least]) => r < least);
  });
  assert.deepEqual(weak, [], `${theme}: to be read`);
  await check(page, theme);
  await page.close();
}

{ // Titles as they come: very long, none at all, from right to left, signs, and a site without an icon.
  const names = ["W".repeat(300), "", "صحيفة القبس: أخبار الكويت والعالم العربي اليوم", "👩‍🚀 مرحبا hello 🌌 שלום", "‮evil", "a\nb\tc"];
  for (const layout of ["vertical", "horizontal"]) {
    const page = await open(`set=tabs.layout:${layout}`);
    await page.evaluate((names) => {
      const { world, tell } = globalThis.stand;
      names.forEach((title, i) => tell("tabs.tab", Object.assign(world.tabs.tabs.filter((t) => t.space === "s1" && !t.pinned)[i + 1], { title, name: null, icon: null })));
    }, names);
    await page.waitForTimeout(300);
    await shot(page, `${layout}-titles`);
    await check(page, `${layout} titles`);
    // What is cut off is the end of a title, in both directions of writing.
    const starts = await page.locator(".t-name").evaluateAll((all) => all.filter((n) => n.offsetWidth).map((n) => {
      const text = document.createRange(), node = n.firstElementChild.firstChild, box = n.getBoundingClientRect();
      text.setStart(node, 0), text.setEnd(node, 1);
      const first = text.getBoundingClientRect();
      return [n.textContent.slice(0, 20), first.left >= box.left - 1 && first.right <= box.right + 1];
    }));
    assert.deepEqual(starts.filter(([, seen]) => !seen), [], "the first letter is to be seen");
    assert.equal(await page.locator(".t-row[data-tab]").evaluateAll((all) => all.filter((r) => !(r.getAttribute("aria-label") ?? document.getElementById(r.getAttribute("aria-labelledby"))?.textContent)?.trim()).length), 0, "each has a name, also without a title");
    await page.close();
  }
}
{ // Less movement: everything is there at once. High contrast: what is chosen can be told from the rest.
  const page = await open("set=tabs.layout:vertical", { reducedMotion: "reduce", forcedColors: "active" });
  await shot(page, "contrast");
  assert.notEqual(await page.locator(".t-row[data-on]").evaluate((e) => getComputedStyle(e).outlineStyle), "none");
  await page.evaluate(() => globalThis.stand.window({ reducedMotion: true }));
  await page.locator('[aria-label="Icons only"]').click();
  await page.waitForTimeout(60);
  assert.equal(await page.locator(".t-side").evaluate((e) => e.offsetWidth), 60, "without a way in between");
  await page.close();
}
for (const [name, query] of [["ghost", "ghost"], ["rows-28", "set=tabs.layout:vertical,appearance.rows:\"28\""], ["rows-36", "set=tabs.layout:vertical,appearance.rows:\"36\""]]) {
  const page = await open(query);
  await shot(page, name);
  if (name.startsWith("rows")) assert.equal(await page.locator(".t-row:not([data-pin])").first().evaluate((e) => `rows-${e.offsetHeight}`), name);
  await check(page, name);
  await page.close();
}
await done("looks");
