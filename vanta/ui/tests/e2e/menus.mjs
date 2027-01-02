// What the menus of tabs, folders, splits and Spaces do, and that it can be taken back. SHOTS=<folder> keeps pictures.
import assert from "node:assert/strict";
import { book, done, open, report, row, until } from "./kit.mjs";

const shot = (page, name) => process.env.SHOTS && page.screenshot({ path: `${process.env.SHOTS}/menus-${name}.png` });
const find = (state, name) => state.tabs.find((t) => (t.name ?? t.title).startsWith(name));
/** Opens the menu of `at` and goes down the lines by their names. */
async function pick(page, at, ...names) {
  await at.click({ button: "right" });
  for (const [i, name] of names.entries()) {
    const line = page.locator(".v-menu [role^=menuitem]").filter({ hasText: name }).last();
    await line.waitFor();
    await page.waitForTimeout(120);
    if (i < names.length - 1) await line.hover(), await page.waitForTimeout(350);
    else await line.click();
  }
  await page.waitForTimeout(200);
}
const undo = (page) => page.locator(".v-toast").getByText("Undo").last().click();

{ // One tab.
  const page = await open("set=tabs.layout:vertical"), at = (name) => row(page, name), tab = async (name) => find(await book(page), name);
  await pick(page, at("Dough"), "Pin");
  await until("pinned", async () => (await tab("Dough")).pinned);
  await pick(page, at("Long night"), "Mute");
  await until("muted", async () => (await tab("Long night")).muted);
  await pick(page, at("Flights"), "Let it sleep");
  await until("asleep", async () => (await tab("Flights")).life !== "awake");
  await pick(page, at("Servicing"), "Move to a folder", "Cameras");
  await until("in the folder", async () => (await tab("Servicing")).folder === "f2");
  await pick(page, at("Hire"), "Duplicate");
  await until("twice", async () => (await book(page)).tabs.filter((t) => t.title.startsWith("Hire")).length === 2);
  await pick(page, at("Hire"), "Close the other copy");
  await until("once", async () => (await book(page)).tabs.filter((t) => t.title.startsWith("Hire")).length === 1);
  // One closed tab makes no fuss; several come with Undo.
  await pick(page, at("Hire"), "Bring back closed tab");
  await until("taken back", async () => (await book(page)).tabs.filter((t) => t.title.startsWith("Hire")).length === 2);
  await pick(page, page.locator(".t-crowd .t-new"), "Close pages that are open twice");
  await until("the copies are closed", async () => (await book(page)).tabs.filter((t) => t.title.startsWith("Hire")).length === 1);

  // Away until later: gone from the list, to be found again, and back.
  await pick(page, at("Issue 1184"), "Put away until", "Tomorrow");
  await until("put away", async () => (await tab("Issue 1184")).snoozedUntil > Date.now() && !(await at("Issue 1184").count()));
  await page.locator('[aria-label="VANTA"]').click();
  await page.locator(".v-menu [role^=menuitem]").filter({ hasText: "Put away" }).hover();
  await page.waitForTimeout(350);
  await shot(page, "put-away");
  await page.locator(".v-menu [role^=menuitem]").filter({ hasText: "Issue 1184" }).click();
  await until("back again", async () => (await tab("Issue 1184")).snoozedUntil === null);

  // Folders: colour, and removing one without what is in it.
  const colour = (await book(page)).folders.find((f) => f.id === "f2").color;
  await at("Cameras").click({ button: "right" });
  await page.locator(".v-menu .t-colours button[aria-checked=false]").first().click();
  await until("another colour", async () => (await book(page)).folders.find((f) => f.id === "f2").color !== colour);
  await page.keyboard.press("Escape");
  await page.waitForTimeout(200);
  await pick(page, at("Cameras"), "Remove folder, keep its tabs");
  await until("the folder is gone, its tabs aren't", async () => !(await book(page)).folders.some((f) => f.id === "f2") && !!(await tab("Wide field")));
  await page.close();
}

{ // Two, three and four pages, in every shape.
  const page = await open("set=tabs.layout:vertical", { width: 1600, height: 900 }), places = async () => (await report(page)).panes.map((p) => p.rect);
  const split = async () => (await book(page)).splits[0], calm = () => page.waitForTimeout(700);
  await pick(page, row(page, "Dough"), "Open beside this page", "Side by side");
  await until("two", async () => (await places()).length === 2);
  await pick(page, row(page, "Issue 1184"), "Open beside this page", "One large, two small");
  await until("three", async () => (await places()).length === 3);
  await calm();
  await shot(page, "three");
  let [a, b, c] = await places();
  assert.ok(a.h > b.h * 1.9 && Math.abs(b.x - c.x) < 1 && c.y > b.y + b.h, "a large one and two small ones");
  for (const [name, test] of [["Side by side", ([p, q, r]) => p.x < q.x && q.x < r.x && p.h === r.h], ["One above the other", ([p, q, r]) => p.y < q.y && q.y < r.y && p.w === r.w]]) {
    await pick(page, row(page, "Issue 1184"), "Split screen", name);
    await calm();
    assert.ok(test(await places()), name);
  }
  await pick(page, row(page, "Servicing"), "Open beside this page", "Two by two");
  await until("four", async () => (await places()).length === 4);
  await calm();
  await shot(page, "four");
  const all = await places();
  assert.ok(new Set(all.map((p) => p.x)).size === 2 && new Set(all.map((p) => p.y)).size === 2);
  for (const [i, p] of all.entries()) for (const q of all.slice(i + 1)) assert.ok(Math.min(p.x + p.w, q.x + q.w) <= Math.max(p.x, q.x) || Math.min(p.y + p.h, q.y + q.h) <= Math.max(p.y, q.y), "no page lies on another");
  // The small bar of a page: swap, and close.
  const was = (await split()).tabs;
  await page.mouse.move(all[0].x + all[0].w / 2, all[0].y + 4);
  await page.waitForTimeout(200);
  await shot(page, "grip");
  await page.locator('.w-grip [aria-label="Swap with the next page"]').first().click();
  await until("swapped", async () => (await split()).tabs.join() === [was[1], was[0], was[2], was[3]].join());
  // A click in another page makes it the one in front; that comes from the page itself.
  await pick(page, row(page, "Servicing"), "Split screen", "End split screen");
  await until("one page", async () => (await places()).length === 1 && !(await split()));
  await page.close();
}

{ // Spaces: another name, another order, removed and taken back.
  const page = await open("set=tabs.layout:vertical"), spaces = () => page.evaluate(() => globalThis.stand.world.spaces.map((s) => s.name)), one = (name) => page.locator(`.w-one[aria-label="${name}"]`);
  await pick(page, one("Work"), "Change name");
  await page.locator(".t-edit input").fill("Office");
  await page.keyboard.press("Enter");
  await until("renamed", async () => (await spaces()).includes("Office"));
  await page.waitForTimeout(300);
  await pick(page, one("Office"), "Move on");
  await until("later in the row", async () => (await spaces()).join() === "Night sky,Games,Office");
  const count = (await book(page)).tabs.length;
  await pick(page, one("Office"), "Remove");
  await until("removed with its tabs", async () => !(await spaces()).includes("Office") && (await book(page)).tabs.length < count);
  await undo(page);
  await until("all of it back", async () => (await spaces()).includes("Office") && (await book(page)).tabs.length === count);
  // What came back is shown, so back to the first one, and a tab from there to another Space.
  await one("Night sky").click();
  await until("the first Space", async () => (await book(page)).space === "s1");
  await page.waitForTimeout(400);
  await pick(page, row(page, "Flights"), "Move to another Space", "Games");
  await until("moved", async () => find(await book(page), "Flights").space === "s3");
  await page.close();
}
await done("menus");
