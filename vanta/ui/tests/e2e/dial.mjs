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
    window.drawn = { lines: 0, frames: 0 };
    const { stroke } = CanvasRenderingContext2D.prototype, frame = window.requestAnimationFrame;
    CanvasRenderingContext2D.prototype.stroke = function (...a) { window.drawn.lines++; return stroke.apply(this, a); };
    window.requestAnimationFrame = (f) => (window.drawn.frames++, frame(f));
  });
  // Half past two in the afternoon, so that there is a past and a future.
  await page.clock.install({ time: new Date(2026, 4, 12, 14, 30) });
  // Without the living metal: here it is painted by the processor, and a minute of the clock would take one.
  await page.goto(`${base}tests/dial/bench.html?w=none&${query}`);
  await page.waitForFunction(() => window.drawn.lines > 0);
  return page;
}
const page = await open();
const dial = page.getByRole("slider", { name: "Your day" }), text = () => dial.getAttribute("aria-valuetext");
const said = () => page.evaluate(() => document.querySelector("#said").textContent);
const press = (key) => page.keyboard.press(key);
const settle = () => page.clock.runFor(4000);
/** The bead and the pointer: how many run by themselves. */
const running = (p = page) => p.evaluate(() => document.querySelector(".day").getAnimations({ subtree: true }).filter((a) => a.playState === "running").length);
const figures = () => page.locator(".dial-time time").getAttribute("aria-label");
const away = () => page.locator(".dial-time b").count();

// It opens somewhere else and runs to now.
assert.notEqual(await figures(), "2:30 PM");
await settle();
assert.equal(await figures(), "2:30 PM");
assert.equal(await away(), 0);

// At rest no script runs: the graphics card carries the pointer and the bead.
assert.equal(await running(), 2);
const before = await page.evaluate(() => ({ ...window.drawn }));
await page.clock.runFor(20_000);
assert.deepEqual(await page.evaluate(() => ({ ...window.drawn })), before, "nothing runs while nothing changes");
// The next minute, and the dial's next mark with the pointer back at its other side.
await page.clock.runFor(36_000);
assert.equal(await figures(), "2:31 PM");
await page.clock.runFor(4 * 60_000);
assert.equal(await figures(), "2:35 PM");
assert.ok(await running() >= 1, "the bead goes on meanwhile");
await settle();
assert.ok(await page.evaluate(() => parseFloat(document.querySelector(".day-arm").style.rotate)) < 0, "the dial went on by one mark");
assert.equal(await running(), 2);

await dial.focus();
assert.match(await text(), /12 May.*2:35|May 12.*2:35/);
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
assert.equal(await away(), 0);

// The wheel turns it, and after a while it swings back.
const box = await dial.boundingBox(), middle = box.x + box.width / 2;
await page.mouse.move(middle, box.y + 500);
await page.mouse.wheel(0, 400);
await page.clock.runFor(1200);
assert.match(await page.locator(".dial-time b").textContent(), /h.* ago$/);
assert.equal(await running(), 0, "the bead is only there when it shows now");
await settle();
assert.equal(await away(), 0);
assert.equal(await running(), 2);

// The hand: what was taken stays under it, and let go it swings back. Taken again halfway, it follows at once.
const shown = async () => Number(await dial.getAttribute("aria-valuenow"));
const now = await shown();
await page.mouse.down();
await page.mouse.move(middle + 200, box.y + 500, { steps: 5 });
await page.clock.runFor(600);
const there = await shown();
assert.ok(there < now - 60, `the day before comes from the left: ${now - there} minutes`);
await page.clock.runFor(5000);
assert.equal(await shown(), there, "it stays in the hand");
await page.mouse.up();
await page.clock.runFor(120);
const swinging = await shown();
assert.ok(swinging > there && swinging < now, "it is on its way");
await page.mouse.down();
await page.mouse.move(middle + 260, box.y + 500, { steps: 3 });
await page.clock.runFor(600);
assert.ok((await shown()) < swinging, "caught on the way");
await page.mouse.up();
await settle();
assert.ok(Math.abs((await shown()) - now) < 2);

// Another layout: it goes there, and comes to rest exactly there.
await page.locator("#low").evaluate((b) => b.click());
await page.clock.runFor(100);
const top = () => page.evaluate(() => parseFloat(document.querySelector(".day-arm").style.top));
assert.ok((await top()) < 276 && (await top()) > 137, "on the way");
await settle();
assert.equal(await top(), 137);

// It doesn't turn past what there is.
for (let i = 0; i < 30; i++) await page.mouse.wheel(0, 2000);
await settle();
assert.ok(Number(await dial.getAttribute("aria-valuenow")) >= Number(await dial.getAttribute("aria-valuemin")) - 1);
await page.close();

// A moment: pointed at it says how much was open; opened, the dial goes there and waits while one decides.
const past = await open("moments");
const day = past.getByRole("slider", { name: "Your day" }), told = () => past.evaluate(() => document.querySelector("#said").textContent);
await past.clock.runFor(4000);
await day.focus();
for (let i = 0; i < 60 && !/tabs/.test(await day.getAttribute("aria-valuetext")); i++) await past.keyboard.press("ArrowLeft");
assert.match(await day.getAttribute("aria-valuetext"), /^10 tabs, 3 side by side\. 10:52/);
await past.keyboard.press("Enter");
await past.clock.runFor(5000);
const card = past.getByRole("dialog", { name: /10:52/ });
assert.equal(await past.locator(".dial-time time").getAttribute("aria-label"), "10:52 AM", "it stays there");
assert.equal(await card.locator(".moment-split > div").count(), 3);
assert.equal(await past.evaluate(() => document.activeElement.textContent), "Open in a new Space");
await past.keyboard.press("Escape");
await past.clock.runFor(4000);
assert.equal(await past.locator(".dial-time time").getAttribute("aria-label"), "2:30 PM");
assert.equal(await past.evaluate(() => document.activeElement.role), "slider", "the keyboard comes back");
assert.doesNotMatch(await told(), /restored|deleted/);
for (let i = 0; i < 60 && !/tabs/.test(await day.getAttribute("aria-valuetext")); i++) await past.keyboard.press("ArrowLeft");
await past.keyboard.press("Enter");
await past.clock.runFor(300);
await card.getByRole("button", { name: "Open in a new Space" }).click();
assert.match(await told(), /^restored .*T/);
await card.waitFor({ state: "detached" });
await past.close();

// With no history it is a clock: a picture with a name, no focus, nothing to turn.
const empty = await open("empty");
assert.match(await empty.getByRole("img", { name: /^Clock/ }).getAttribute("aria-label"), /2:30/);
assert.equal(await empty.getByRole("slider").count(), 0);
await empty.close();

// Calm has no bead; off goes everywhere at once; high contrast keeps its marks and words.
for (const [life, count] of [["calm", 0], ["off", 0]]) {
  const quiet = await open(`appearance.life=${life}`);
  await quiet.clock.runFor(life === "off" ? 50 : 4000);
  assert.equal(await running(quiet), count, life);
  assert.equal(await quiet.locator(".dial-time time").getAttribute("aria-label"), "2:30 PM");
  await quiet.close();
}

// The others say what they show.
const others = await open("dials");
const names = await others.evaluate(() => [...document.querySelectorAll("[role=img],[role=progressbar],[role=meter],[role=timer]")].map((e) => `${e.role}: ${e.ariaLabel} ${e.ariaValueText ?? ""}`));
console.log(names.slice(0, 9).join("\n"));
assert.ok(names.length >= 8 && names.every((n) => !n.includes("null")), "every dial has a name");
await others.close();

assert.deepEqual(errors, []);
await browser.close();
console.log("dial: ok");
