// The layout report, measured in a real browser against the stand-in program. Needs `npm run dev` and Playwright.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const { chromium } = createRequire(import.meta.url)("playwright");

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1200, height: 800 } });
const reports = [], errors = [];
page.on("pageerror", (e) => errors.push(e.message));
await page.exposeFunction("sawLayout", (r) => void reports.push(r));
await page.addInitScript(() => {
  // The reporter turns each new report into JSON once, so that is where to see them.
  const stringify = JSON.stringify;
  JSON.stringify = (value, ...rest) => { if (value?.panes) window.sawLayout(value); return stringify(value, ...rest); };
});
await page.goto(process.env.URL_UI ?? "http://localhost:5300/");
await page.getByRole("button", { name: "Vantablack" }).first().click();
await page.waitForTimeout(150);
const at = () => reports.at(-1);
assert.equal(at().panes.length, 1, "the page has a place");
assert.equal(at().panes[0].radius, 10);
const box = await page.locator(".pane").boundingBox();
assert.deepEqual(at().panes[0].rect, { x: box.x, y: box.y, w: box.width, h: box.height });
assert.ok(at().maximize && at().drag.length === 1 && at().noDrag.length >= 4);

// A pane that slides is followed on the way, and measuring stops when it stands still.
const before = reports.length;
await page.addStyleTag({ content: "main { transition: margin-left .2s linear } main.in { margin-left: 200px }" });
await page.evaluate(() => document.querySelector("main").classList.add("in"));
await page.waitForTimeout(400);
const slid = reports.slice(before).map((r) => r.panes[0].rect.x);
assert.equal(slid.at(-1), 208);
assert.ok(slid.some((x) => x > 20 && x < 190), `seen on the way: ${slid}`);
// A spinner that never ends must not keep it busy.
await page.addStyleTag({ content: "@keyframes turn { to { rotate: 1turn } } form button { animation: turn 1s infinite }" });
await page.waitForTimeout(200);
const still = reports.length;
await page.waitForTimeout(500);
assert.equal(reports.length, still, "nothing measured while only a spinner turns");
// An error from the program shows, and the mouse can reach it over the page.
await page.evaluate(async () => (await import("/src/bridge.ts")).call("tabs", { cmd: "reopen", closed: null }).catch((e) => e.message)).then((m) => assert.match(m, /no closed tab/));
assert.deepEqual(errors, []);
await page.screenshot({ path: process.env.SHOT ?? "/dev/null", type: "png" });
await browser.close();
console.log("layout: ok");
