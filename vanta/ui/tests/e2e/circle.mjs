// The assistant's circle with the mouse and with the keyboard. Needs `npm run dev` and Playwright.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const { chromium } = createRequire(import.meta.url)("playwright");

const base = process.env.URL_UI ?? "http://localhost:5300/", errors = [];
const browser = await chromium.launch();
async function open(query = "", more = {}) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, ...more });
  page.on("pageerror", (e) => errors.push(e.message));
  await page.routeWebSocket(/./, () => {});
  await page.clock.install({ time: 0 });
  await page.goto(`${base}tests/dial/circle.html${query}`);
  await page.waitForSelector("header button");
  // Time only goes on when it is told to: a busy computer would make every throw a slow one.
  await page.clock.pauseAt(60_000);
  return page;
}
const page = await open();
const box = () => page.evaluate(() => { const c = document.querySelector(".circle"); return c && { ...c.getBoundingClientRect().toJSON(), size: c.dataset.size }; });
const settle = (p = page) => p.clock.runFor(2000);
const held = () => page.evaluate(() => document.activeElement.getAttribute("aria-label"));
const key = page.getByRole("button", { name: "Intelligence", exact: true }), dial = page.locator(".circle-dial");

// In the bar there is only its key.
assert.equal(await box(), null);
assert.equal(await key.getAttribute("aria-expanded"), "false");

// By mouse through the four sizes, and where it is sent back halfway it comes back from there, without a jump.
await key.click();
await page.clock.runFor(60);
const begun = await box(), from = await key.boundingBox();
assert.ok(begun.width > 20 && begun.width < 200 && Math.abs(begun.x - from.x) < 160, "it grows out of its key");
await settle();
let now = await box();
assert.deepEqual([now.size, now.width, now.height], ["ring", 244, 244]);
await dial.click();
await page.clock.runFor(96);
const half = await box();
assert.ok(half.height > 250 && half.height < 660, `on its way: ${half.height}`);
await page.keyboard.press("Escape");
await page.clock.runFor(16);
const back = await box();
assert.equal(back.size, "ring");
assert.ok(Math.abs(back.height - half.height) < 90, `no jump: ${half.height} to ${back.height}`);
await settle();
assert.equal((await box()).height, 244);
await dial.click();
await settle();
now = await box();
assert.deepEqual([now.size, now.width], ["panel", 392]);
assert.ok(await page.getByRole("dialog", { name: "Intelligence" }).isVisible());
assert.equal(await held(), "Ask", "the words have the keyboard");
await dial.click();
await settle();
now = await box();
assert.deepEqual([now.size, now.x, now.y, now.width, now.height], ["window", 6, 40, 1268, 754]);

// The whole window keeps the keyboard, and Escape makes it smaller step by step until its key has the keyboard again.
for (let i = 0; i < 9; i++) {
  await page.keyboard.press(i % 2 ? "Shift+Tab" : "Tab");
  assert.ok(await page.evaluate(() => document.querySelector(".circle").contains(document.activeElement)));
}
for (const size of ["panel", "ring"]) {
  await page.keyboard.press("Escape");
  await settle();
  assert.equal((await box()).size, size);
}
await page.keyboard.press("Escape");
await settle();
assert.equal(await box(), null);
assert.equal(await held(), "Intelligence");

// By keyboard: round the ring, past what can't be done now, and moved to an edge and away from it.
await page.keyboard.press("Enter");
await settle();
assert.match(await held(), /^Intelligence, ready/);
const names = [];
for (let i = 0; i < 5; i++) names.push((await page.keyboard.press("ArrowRight"), await held()));
assert.deepEqual(names.slice(0, 4), ["Sum up this page", "Explain a line", "Translate", "Talk"]);
assert.match(names[4], /^Intelligence/);
await page.keyboard.press("ArrowRight");
await page.keyboard.press("Enter");
assert.equal(await page.evaluate(() => document.querySelector("#done").textContent), "read");
await page.keyboard.press("ArrowLeft");
const was = await box();
await page.keyboard.press("Shift+ArrowLeft");
await settle();
assert.ok(Math.abs((await box()).x - was.x + 60) < 1);
for (let i = 0; i < 3; i++) await page.keyboard.press("Shift+ArrowRight");
await settle();
now = await box();
assert.deepEqual([now.size, now.width, now.right], ["parked", 66, 1270]);
await page.keyboard.press("Shift+ArrowLeft");
await settle();
assert.equal((await box()).size, "ring");

// In the hand it follows, thrown it flies on, and the edge holds it. A click that was a drag opens nothing.
const grab = async (x, y, steps) => {
  const b = await box(), [cx, cy] = [b.x + b.width / 2, b.y + b.height / 2];
  await page.mouse.move(cx, cy);
  await page.mouse.down();
  for (let i = 1; i <= steps; i++) (await page.mouse.move(cx + (x * i) / steps, cy + (y * i) / steps), await page.clock.runFor(16));
};
await grab(-500, 60, 30);
const hand = await box();
await page.clock.runFor(200);
await page.mouse.up();
await settle();
now = await box();
assert.equal(now.size, "ring");
assert.ok(Math.abs(now.x - hand.x) < 40, "let go at rest it stays");
await grab(-430, 0, 3);
await page.mouse.up();
await settle();
now = await box();
assert.deepEqual([now.size, now.x], ["parked", 10], "thrown to the left edge");
await dial.click();
await settle();
assert.equal((await box()).size, "ring");

// The marks are the seconds it was given, and the name says what it does.
await page.evaluate(() => window.measured([{ doing: "reading", amount: 0.6 }], true, "Reading, 3 of 12 paragraphs"));
await settle();
assert.match(await dial.getAttribute("aria-label"), /Reading, 3 of 12 paragraphs/);
assert.ok(await page.getByText("Reading, 3 of 12 paragraphs").first().isVisible());

// The window gets smaller: it is still inside.
await page.evaluate(() => addEventListener("resize", () => (window.resized = innerWidth === 480 && innerHeight === 420)));
await page.setViewportSize({ width: 480, height: 420 });
await page.waitForFunction(() => window.resized);
await settle();
for (const size of ["ring", "panel", "window"]) {
  now = await box();
  assert.equal(now.size, size);
  assert.ok(now.x >= 0 && now.y >= 0 && now.right <= 480 && now.bottom <= 420, `${size} in a small window: ${JSON.stringify(now)}`);
  await dial.click();
  await settle();
}
await page.close();

// Without movement it is there at once.
const still = await open("", { reducedMotion: "reduce" });
await still.getByRole("button", { name: "Intelligence", exact: true }).click();
await still.clock.runFor(32);
assert.equal(await still.evaluate(() => document.querySelector(".circle").getBoundingClientRect().width), 244);
await still.close();

assert.deepEqual(errors, []);
await browser.close();
console.log("circle: ok");
