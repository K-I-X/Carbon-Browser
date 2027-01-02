// The dials by keyboard and mouse, and what they cost at rest. Needs `npm run dev` and Playwright.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const { chromium } = createRequire(import.meta.url)("playwright");

const base = process.env.URL_UI ?? "http://localhost:5300/", errors = [];
const browser = await chromium.launch();
async function open(query = "") {
  const page = await browser.newPage({ viewport: { width: 1386, height: 800 } });
  page.on("pageerror", (e) => errors.push(e.message));
  await page.routeWebSocket(/./, () => {});
  // Counts what is drawn, and when.
  await page.addInitScript(() => {
    window.drawn = { lines: 0, metal: 0, frames: 0 };
    const { stroke, putImageData } = CanvasRenderingContext2D.prototype, frame = window.requestAnimationFrame;
    CanvasRenderingContext2D.prototype.stroke = function (...a) { window.drawn.lines++; window.drawn.first ??= performance.now(); return stroke.apply(this, a); };
    CanvasRenderingContext2D.prototype.putImageData = function (...a) { window.drawn.metal++; window.drawn.metalAt ??= performance.now(); return putImageData.apply(this, a); };
    window.requestAnimationFrame = (f) => (window.drawn.frames++, frame(f));
  });
  // Half past two in the afternoon, so that there is a past and a future.
  await page.clock.install({ time: new Date(2026, 4, 12, 14, 30) });
  await page.goto(`${base}tests/dial/bench.html?${query}`);
  await page.waitForFunction(() => window.drawn.metal > 0);
  return page;
}
const page = await open();
const dial = page.getByRole("slider", { name: "Your day" }), text = () => dial.getAttribute("aria-valuetext");
const said = () => page.evaluate(() => document.querySelector("#said").textContent);
const press = (key) => page.keyboard.press(key);
const settle = () => page.clock.runFor(1500);

const order = await page.evaluate(() => window.drawn);
assert.ok(order.first < order.metalAt, "the scale doesn't wait for the metal");

// At rest nothing is drawn: a minute passes and the hand moves once.
await settle();
const before = await page.evaluate(() => ({ ...window.drawn }));
await page.clock.runFor(20_000);
assert.deepEqual(await page.evaluate(() => ({ ...window.drawn })), before, "nothing runs while nothing changes");

await dial.focus();
assert.match(await text(), /12 May.*2:30|May 12.*2:30/);
await press("ArrowLeft");
const first = await text();
await press("ArrowLeft");
assert.notEqual(await text(), first);
await press("Enter");
assert.match(await said(), /^opened/);
await press("Escape");
await press("ArrowRight");
assert.match(await text(), /^Observing call/, "to the right is what is planned");

await press("PageUp");
await settle();
assert.match(await text(), /11 May|May 11/);
assert.match(await said(), /^turned 2026-05-11/);
await press("Home");
await settle();
assert.match(await text(), /12 May|May 12/);
assert.equal(await page.locator(".day-back").count(), 0);

// The wheel turns it, and there is a way back for the mouse.
const box = await dial.boundingBox();
await page.mouse.move(box.x + box.width / 2, box.y + 500);
await page.mouse.wheel(0, 400);
await settle();
const back = page.locator(".day-back");
assert.match(await back.textContent(), /Back to now/);
await back.click();
await settle();
assert.equal(await back.count(), 0);
// It doesn't turn past what there is.
for (let i = 0; i < 30; i++) await page.mouse.wheel(0, 2000);
await settle();
assert.ok(Number(await dial.getAttribute("aria-valuenow")) >= Number(await dial.getAttribute("aria-valuemin")) - 1);
await page.close();

// With no history it is a clock: a picture with a name, no focus, nothing to turn.
const empty = await open("empty");
assert.match(await empty.getByRole("img", { name: /^Clock/ }).getAttribute("aria-label"), /2:30/);
assert.equal(await empty.getByRole("slider").count(), 0);
await empty.close();

// The others say what they show.
const others = await open("dials");
const names = await others.evaluate(() => [...document.querySelectorAll("[role=img],[role=progressbar],[role=meter],[role=timer]")].map((e) => `${e.role}: ${e.ariaLabel} ${e.ariaValueText ?? ""}`));
console.log(names.slice(0, 9).join("\n"));
assert.ok(names.length >= 8 && names.every((n) => !n.includes("null")), "every dial has a name");
await others.close();

assert.deepEqual(errors, []);
await browser.close();
console.log("dial: ok");
