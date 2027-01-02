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

// Nothing behind the film can be reached, and the logo ends exactly where the next screen has it.
page = await open("", () => {
  const animate = Element.prototype.animate;
  Element.prototype.animate = function (...a) {
    const run = animate.apply(this, a);
    if (this.matches(".intro-mark")) run.finished.then(() => (window.landed = [this.getBoundingClientRect().toJSON(), document.querySelector("[data-intro-mark]").getBoundingClientRect().toJSON()]));
    return run;
  };
});
await done(page, 60_000); // to the end by itself, however slow this computer's graphics are
const [from, to] = await page.evaluate(() => window.landed);
for (const side of ["x", "y", "width", "height"]) assert.ok(Math.abs(from[side] - to[side]) < 0.6, `the logo lands on its place: ${side}`);
assert.equal(await page.evaluate(() => getComputedStyle(document.querySelector("[data-intro-mark]")).visibility), "visible");
await page.close();

// No graphics card, or a card that is lost half way: the last picture, with the same way out.
page = await open("?hold=5", noCard);
assert.equal(await page.$("canvas"), null);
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
page = await browser.newPage({ viewport: { width: 960, height: 600 } });
page.on("pageerror", (e) => errors.push(e.message));
await page.route("**/src/mock/host.ts*", async (route) => {
  const reply = await route.fetch(), body = await reply.text();
  assert.match(body, /reducedMotion: false/);
  return route.fulfill({ response: reply, body: body.replace("reducedMotion: false", "reducedMotion: true") });
});
await page.goto(`${base}tests/dial/intro.html`);
await page.waitForSelector(".intro");
assert.equal(await page.$("canvas"), null);
await page.waitForTimeout(800);
const place = () => page.evaluate(() => JSON.stringify(document.querySelector(".intro-mark").getBoundingClientRect()));
const still = await place();
await page.waitForTimeout(1500);
assert.equal(await place(), still);
await done(page, 6000);

assert.deepEqual(errors, []);
await browser.close();
console.log("intro: ok");
