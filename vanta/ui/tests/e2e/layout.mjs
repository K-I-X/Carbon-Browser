// The layout report, measured in a real browser against the stand-in program. Needs `npm run dev` and Playwright.
import assert from "node:assert/strict";
import { browser, done, errors, URL_UI } from "./kit.mjs";

const page = await browser.newPage({ viewport: { width: 1200, height: 800 } }), reports = [];
page.on("pageerror", (e) => errors.push(e.message));
await page.exposeFunction("sawLayout", (r) => void reports.push(r));
await page.addInitScript(() => {
  // The reporter turns each new report into JSON once, so that is where to see them.
  const stringify = JSON.stringify;
  JSON.stringify = (value, ...rest) => { if (value?.panes) window.sawLayout(value); return stringify(value, ...rest); };
});
await page.goto(`${URL_UI}?set=tabs.layout:vertical&keep={"tabs.side":"narrow"}`);
await page.locator(".w-hole").waitFor();
await page.waitForTimeout(600);
const at = () => reports.at(-1);
assert.equal(at().panes.length, 1, "the page has a place");
assert.equal(at().panes[0].radius, 7);
const box = await page.locator(".w-hole").boundingBox();
assert.deepEqual(at().panes[0].rect, { x: box.x, y: box.y, w: box.width, h: box.height });
assert.ok(at().maximize && at().drag.length === 1 && at().noDrag.length >= 4);

// Keeping the sidebar open pushes the page, which is followed on the way; measuring stops when it stands still.
const before = reports.length;
await page.locator(".t-keep").click();
await page.waitForTimeout(700);
const slid = reports.slice(before).map((r) => r.panes[0].rect.x);
assert.equal(slid.at(-1), 264);
assert.ok(slid.some((x) => x > 80 && x < 240), `seen on the way: ${slid}`);
// The sound of a tab moves all the time: that must not keep it busy.
await page.mouse.move(700, 500);
await page.waitForTimeout(900);
const still = reports.length;
await page.waitForTimeout(500);
assert.equal(reports.length, still, "nothing measured while only a small sign moves");
assert.ok(reports.length < 250, `a frame is measured once: ${reports.length}`);
await done("layout");
