// The window and its tabs, used as a person does: with a mouse and a keyboard. Needs `npm run dev` and Playwright.
import assert from "node:assert/strict";
import { book, done, open, report, row, until } from "./kit.mjs";

for (const layout of ["vertical", "horizontal"]) {
  const page = await open(`set=tabs.layout:${layout}`), side = layout === "vertical";
  // What the Windows tests look for.
  for (const name of ["New tab", "Address", "Minimize", "Maximize", "Close"]) assert.ok(await page.locator(`[aria-label="${name}"]`).count(), `${layout}: ${name}`);
  assert.equal(await page.evaluate(() => document.querySelector('[aria-label="New tab"]').tagName), "BUTTON");
  const now = await report(page), [hole] = now.panes, place = await page.locator(".w-hole").boundingBox();
  assert.deepEqual(hole.rect, { x: place.x, y: place.y, w: place.width, h: place.height }, "the page has a place");
  assert.ok(now.maximize && now.drag.length && now.noDrag.length > 3 && !now.modal);

  await row(page, "Redshift").click();
  await until("a click goes to a tab", async () => (await book(page)).active === (await book(page)).tabs.find((t) => t.title.startsWith("Redshift")).id);
  const before = (await book(page)).tabs.length;
  await page.locator('[aria-label="New tab"]').first().click();
  await until("a new tab", async () => (await book(page)).tabs.length === before + 1);
  await until("ready for an address", () => page.evaluate(() => document.activeElement?.getAttribute("aria-label") === "Address"));
  await page.keyboard.type("x");
  await until("typing works at once", () => page.evaluate(() => document.activeElement.value.startsWith("x")));
  await page.keyboard.press("Escape");

  await row(page, "Flights to La Palma").click();
  await row(page, "Flights to La Palma").hover();
  await page.locator('[aria-label="Close Flights to La Palma, 12 March"]').click();
  await until("closed", async () => !(await book(page)).tabs.some((t) => t.title.startsWith("Flights")));
  await row(page, "Hire a 300").click({ button: "middle" });
  await until("closed with the middle button", async () => !(await book(page)).tabs.some((t) => t.title.startsWith("Hire")));

  // A page is the same one in the other layout: it isn't loaded again, and what was typed stays.
  await row(page, "Issue 1184").click();
  const field = page.locator("#pages > div:visible input");
  await field.fill("half a sentence");
  const born = await page.locator("#pages > div:visible .page").getAttribute("data-born");
  await page.evaluate(async (to) => (await import("/src/bridge.ts")).call("settings", { cmd: "set", key: "tabs.layout", value: to }), side ? "horizontal" : "vertical");
  await until("the other layout", () => page.locator(side ? ".t-strip" : ".t-side").count());
  await page.waitForTimeout(500);
  assert.equal(await page.locator("#pages > div:visible .page").getAttribute("data-born"), born);
  assert.equal(await field.inputValue(), "half a sentence");
  await page.close();
}
await done("window");
