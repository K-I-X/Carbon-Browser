// What the scripts for the window share: a browser with the stand-in program, and ways to look at it.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const { chromium } = createRequire(import.meta.url)("playwright");

export const URL_UI = process.env.URL_UI ?? "http://localhost:5300/";
export const browser = await chromium.launch();
/** Everything that went wrong in any window, for the end. */
export const errors = [];
export async function open(query = "", { width = 1280, height = 800, ...more } = {}) {
  const page = await browser.newPage({ viewport: { width, height }, ...more });
  page.on("pageerror", (e) => errors.push(e.stack ?? e.message));
  page.on("console", (m) => m.type() === "error" && !/vanta\.ui\/thumb|ERR_|Failed to load/.test(m.text()) && errors.push(m.text()));
  await page.goto(`${URL_UI}?${query}`);
  await page.locator(".w-bar").waitFor();
  await page.waitForTimeout(500);
  return page;
}
/** What the program thinks the tabs are. */
export const book = (page) => page.evaluate(() => structuredClone(globalThis.stand.world.tabs));
export const report = (page) => page.evaluate(() => structuredClone(globalThis.report));
export async function until(what, test, time = 3000) {
  const end = Date.now() + time;
  for (let last; ; await new Promise((r) => setTimeout(r, 30))) {
    try {
      if ((last = await test())) return last;
    } catch (e) {
      last = e;
    }
    if (Date.now() > end) assert.fail(`${what}: ${last instanceof Error ? last.message : JSON.stringify(last)}`);
  }
}
export const row = (page, name) => page.locator(".t-row, .t-part").filter({ hasText: name }).first();
export async function middle(at) {
  const { x, y, width, height } = await until("it is to be seen", () => at.boundingBox());
  return [x + width / 2, y + height / 2];
}
/** Carries something by hand, slowly enough to be seen on the way. `held` is called before letting go. */
export async function carry(page, from, to, held) {
  await page.mouse.move(...from);
  await page.mouse.down();
  await page.mouse.move(from[0] + 8, from[1] + 8, { steps: 3 });
  await page.mouse.move(...to, { steps: 14 });
  await page.waitForTimeout(260);
  await held?.();
  await page.mouse.up();
  await page.waitForTimeout(500);
}
export async function done(name) {
  assert.deepEqual(errors, []);
  await browser.close();
  console.log(`${name}: ok`);
}
