// How long the interface works for each frame with 200 tabs. Prints a table; fails where a person would see it. CROWD=1000 for more.
import assert from "node:assert/strict";
import { book, done, middle, open, until } from "./kit.mjs";

const many = Number(process.env.CROWD ?? 200), rows = [];
/** What the browser itself says it did during `act`: time at work per frame, the longest piece at once, and how many pieces over 50 ms. */
async function measure(page, name, act) {
  await page.evaluate(() => {
    const m = (globalThis.measured = { frames: 0, long: [], on: true });
    m.look = new PerformanceObserver((list) => m.long.push(...list.getEntries().map((e) => e.duration)));
    m.look.observe({ type: "longtask" });
    requestAnimationFrame(function tick() {
      if (m.on) m.frames++, requestAnimationFrame(tick);
    });
  });
  const cdp = await page.context().newCDPSession(page), all = async () => Object.fromEntries((await cdp.send("Performance.getMetrics")).metrics.map((m) => [m.name, m.value]));
  await cdp.send("Performance.enable");
  const a = await all();
  await act();
  const b = await all(), { frames, long } = await page.evaluate(() => (globalThis.measured.on = false, globalThis.measured.look.disconnect(), { frames: globalThis.measured.frames, long: globalThis.measured.long }));
  const each = (key) => +(((b[key] - a[key]) * 1000) / frames).toFixed(2);
  rows.push({ what: name, frames, "ms/frame": each("TaskDuration"), script: each("ScriptDuration"), style: each("RecalcStyleDuration"), layout: each("LayoutDuration"), longest: Math.round(Math.max(0, ...long)), "over 50": long.length });
  await cdp.detach();
}

for (const layout of ["vertical", "horizontal"]) {
  const page = await open(`crowd=${many}&set=tabs.layout:${layout}`, { width: 1600, height: 900 }), at = layout === "vertical" ? "side" : "top", tab = page.locator(".t-row[data-tab]");
  assert.ok((await book(page)).tabs.length >= many);
  await page.waitForTimeout(600);
  await measure(page, `${at}: pointing along it`, async () => {
    for (let i = 0; i < 90; i++) await page.mouse.move(layout === "vertical" ? 120 : 200 + i * 12, layout === "vertical" ? 120 + i * 7 : 18), await page.waitForTimeout(10);
  });
  await measure(page, `${at}: scrolling`, async () => {
    await page.mouse.move(layout === "vertical" ? 120 : 600, layout === "vertical" ? 400 : 18);
    for (let i = 0; i < 40; i++) await page.mouse.wheel(0, i < 20 ? 160 : -160), await page.waitForTimeout(16);
  });
  const seen = await tab.evaluateAll((all) => all.flatMap((r, i) => (r.getBoundingClientRect().top < innerHeight - 60 && r.getBoundingClientRect().right < innerWidth - 200 && r.getBoundingClientRect().left > 0 ? [i] : [])));
  await measure(page, `${at}: switching 12 times`, async () => {
    for (let i = 0; i < 12; i++) await tab.nth(seen[4 + (i % 2) * 5 + (i % 3)]).click(), await page.waitForTimeout(80);
  });
  await measure(page, `${at}: carrying`, async () => {
    const [x, y] = await middle(tab.nth(seen[6]));
    await page.mouse.move(x, y);
    await page.mouse.down();
    for (let i = 0; i < 80; i++) await page.mouse.move(layout === "vertical" ? x + 4 : x + i * 5, layout === "vertical" ? y + i * 4 : y), await page.waitForTimeout(10);
    await page.keyboard.press("Escape");
    await page.mouse.up();
    await page.waitForTimeout(400);
  });
  if (layout === "vertical") {
    await measure(page, "opening all tabs", async () => {
      await page.locator('[aria-label^="All tabs"]').first().click();
      await until("cards", () => page.locator(".t-pic").count());
      await page.waitForTimeout(900);
    });
    await measure(page, "finding in all tabs", async () => {
      await page.keyboard.type("field cam", { delay: 60 });
      await page.waitForTimeout(200);
    });
  }
  await page.close();
}
console.table(rows);
// Painting is in "ms/frame", and without a graphics card it is most of it, so what is asked for is the interface's own part. Opening all
// tabs makes 200 cards at once: that one may take longer. Run it while nothing else is running.
for (const row of rows) assert.ok(row.script + row.style + row.layout < (row.what === "opening all tabs" ? 20 : 8), `${row.what}: ${row.script} + ${row.style} + ${row.layout} ms a frame`);
await done("crowd");
