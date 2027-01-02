// The first launch: every way through it. Needs `npm run dev` and Playwright.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const { chromium } = createRequire(import.meta.url)("playwright");

const base = process.env.URL_UI ?? "http://localhost:5300/", errors = [];
const browser = await chromium.launch();
async function open(query = "", before, more = {}) {
  const page = await browser.newPage({ viewport: { width: 960, height: 600 }, ...more });
  page.on("pageerror", (e) => errors.push(e.message));
  await page.routeWebSocket(/./, () => {});
  if (before) await page.addInitScript(before);
  await page.goto(`${base}tests/dial/intro.html${query}`);
  await page.waitForSelector(".intro");
  return page;
}
const done = (page, timeout) => page.waitForFunction(() => document.title === "done" && !document.querySelector(".intro"), null, { timeout });
const focused = (page) => page.evaluate(() => document.activeElement.textContent);
const noCard = () => { const get = HTMLCanvasElement.prototype.getContext; HTMLCanvasElement.prototype.getContext = function (kind, ...a) { return kind === "webgl2" ? null : get.call(this, kind, ...a); }; };

// Every way out, at any moment, and what comes next has the keyboard afterwards.
const ways = {
  click: (p) => p.mouse.click(300, 200),
  escape: (p) => p.keyboard.press("Escape"),
  letter: (p) => p.keyboard.press("k"),
  button: (p) => p.getByRole("button", { name: "Skip" }).click(),
  "button by keyboard": async (p) => { await p.keyboard.press("Tab"); await p.keyboard.press("Tab"); assert.equal(await focused(p), "Skip"); await p.keyboard.press("Enter"); },
};
for (const [name, leave] of Object.entries(ways)) {
  const page = await open();
  await page.waitForTimeout(300);
  assert.equal(await page.title(), "First launch", `${name}: still playing`);
  await leave(page);
  await done(page, 3000);
  assert.equal(await focused(page), "Begin", name);
  await page.close();
}

// Sound is off until asked for, and asking doesn't end the film.
let page = await open("?hold=1");
const sound = page.getByRole("button", { name: "Sound" });
assert.equal(await sound.getAttribute("aria-pressed"), "false");
await sound.click();
assert.equal(await sound.getAttribute("aria-pressed"), "true");
await sound.press(" ");
assert.equal(await sound.getAttribute("aria-pressed"), "false");
assert.ok(await page.$(".intro"), "the film goes on");
await page.close();

// To the end by itself, however slow this computer's graphics are: the V becomes the clock's pointer, in one movement.
page = await open("", () => {
  const at = () => {
    const card = document.querySelector(".intro-mark"), hand = document.querySelector(".day-hand");
    if (card?.style.transform) (window.way ??= []).push([card.getBoundingClientRect().toJSON(), hand.getBoundingClientRect().toJSON(), hand.style.visibility]);
    requestAnimationFrame(at);
  };
  requestAnimationFrame(at);
});
const film = await page.locator(".intro-mark").boundingBox();
await done(page, 60_000);
const way = await page.evaluate(() => window.way), [began] = way[0], [landed, hand] = way.at(-1);
assert.ok(way.length > 3);
assert.ok(began.width > film.width * 0.5, "it starts from the film's own");
assert.ok(way.every(([, , seen]) => seen === "hidden"), "one logo at a time");
for (const side of ["x", "y", "width", "height"]) assert.ok(Math.abs(landed[side] - hand[side]) < 1, `it lands on the pointer: ${side}`);
assert.equal(await page.evaluate(() => getComputedStyle(document.querySelector(".day-hand")).visibility), "visible");
await page.close();
// Without a clock the film simply goes.
page = await open("?plain");
await done(page, 60_000);
await page.close();

// No graphics card, or a card that is lost half way: the last picture, with the same way out.
page = await open("?hold=5", noCard);
assert.ok((await page.locator(".intro canvas").count()) === 0);
assert.ok(await page.getByRole("img", { name: "VANTA" }).isVisible());
assert.equal(await page.getByRole("button", { name: "Sound" }).count(), 0, "nothing to hear");
await page.close();
page = await open();
await page.waitForTimeout(200);
await page.evaluate(() => document.querySelector(".intro canvas").getContext("webgl2").getExtension("WEBGL_lose_context").loseContext());
await page.waitForFunction(() => !document.querySelector(".intro canvas"));
await done(page, 6000);

await page.close();

// Windows asks for less movement: no film, nothing moves, and it still ends by itself.
page = await open("", undefined, { reducedMotion: "reduce" });
assert.ok((await page.locator(".intro canvas").count()) === 0);
await page.waitForTimeout(800);
const place = () => page.evaluate(() => JSON.stringify(document.querySelector(".intro-mark").getBoundingClientRect()));
const still = await place();
await page.waitForTimeout(1500);
assert.equal(await place(), still);
await done(page, 6000);

assert.deepEqual(errors, []);
await browser.close();
console.log("intro: ok");
