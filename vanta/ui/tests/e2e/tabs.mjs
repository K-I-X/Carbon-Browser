// Carrying, choosing several, folders, splits, Spaces and the overview, with a hand and with the keyboard. SHOTS=<folder> keeps pictures.
import assert from "node:assert/strict";
import { book, carry, done, middle, open, report, row, until } from "./kit.mjs";

const shot = (page, name) => process.env.SHOTS && page.screenshot({ path: `${process.env.SHOTS}/${name}.png` });
const tab = (state, name) => state.tabs.find((t) => (t.name ?? t.title).startsWith(name));
const folder = (state, name) => state.folders.find((f) => f.name === name);

{ // By hand, at the side.
  const page = await open("set=tabs.layout:vertical");
  const [fx, fy] = await middle(row(page, "Hire a 300")), before = await book(page);
  const [, ty] = await middle(row(page, "Long night mix"));
  await carry(page, [fx, fy], [fx, ty - 6], () => shot(page, "carry-row"));
  await until("it stands before the other", async () => {
    const { tabs } = await book(page), at = (n) => tabs.indexOf(tab({ tabs }, n));
    return at("Hire") < at("Long night") && at("Hire") >= 0;
  });
  await carry(page, await middle(row(page, "Dough")), await middle(row(page, "Cameras")), () => shot(page, "carry-folder"));
  await until("into the folder it was let go on", async () => tab(await book(page), "Dough").folder === folder(before, "Cameras").id);
  await carry(page, await middle(row(page, "Roque")), await middle(row(page, "Inbox")));
  await until("pinned", async () => tab(await book(page), "Roque").pinned);

  // Escape puts everything back.
  const still = JSON.stringify((await book(page)).tabs.map((t) => [t.id, t.folder, t.pinned]));
  await carry(page, await middle(row(page, "Issue 1184")), await middle(row(page, "Deep field, original")), () => page.keyboard.press("Escape"));
  assert.equal(JSON.stringify((await book(page)).tabs.map((t) => [t.id, t.folder, t.pinned])), still);
  assert.equal((await report(page)).modal, false, "the window is the pages' again");

  // To the right edge of the page: a split, and the page that was there has made room before it was let go.
  await row(page, "Issue 1184").click();
  const { width, height } = page.viewportSize();
  let during;
  await carry(page, await middle(row(page, "Servicing")), [width - 60, height / 2], async () => {
    await shot(page, "carry-split");
    during = await report(page);
  });
  assert.ok(during.panes[0].rect.w < 560, `it makes room while the other is held: ${during.panes[0].rect.w}`);
  assert.equal(during.previews.length, 1, "the page is in the hand");
  await until("split", async () => (await book(page)).splits.length === 1 && (await report(page)).panes.length === 2);
  await page.waitForTimeout(500);
  await shot(page, "split");
  let [a, b] = (await report(page)).panes;
  assert.ok(Math.abs(a.rect.w - b.rect.w) < 2 && b.rect.x > a.rect.x + a.rect.w);
  // The line between them: by hand, to a third; and with the keyboard.
  const line = page.locator(".w-line"), from = await middle(line);
  await carry(page, from, [from[0] - 160, from[1]]);
  await until("the line stays where it was put", async () => (await report(page)).panes[0].rect.w < a.rect.w - 100);
  await line.focus();
  await page.keyboard.press("Enter");
  await until("even again", async () => (([p, q]) => Math.abs(p.rect.w - q.rect.w) < 2)((await report(page)).panes));
  await page.close();
}

{ // Several at once, names, and the keyboard alone.
  const page = await open("set=tabs.layout:vertical");
  await row(page, "Hire a 300").click({ modifiers: ["Control"] });
  await row(page, "Dough").click({ modifiers: ["Shift"] });
  assert.equal(await page.locator(".t-row[data-picked]").count(), 4 + 1, "the one in front goes with them");
  await row(page, "Issue 1184").click({ button: "right" });
  await shot(page, "menu-several");
  await page.getByText("Move 5 tabs to a folder").hover();
  await page.getByText("New folder", { exact: true }).last().click();
  await until("a folder that waits for its name", () => page.locator(".t-rename").count());
  await page.keyboard.type("Trip");
  await page.keyboard.press("Enter");
  await until("named", async () => folder(await book(page), "Trip"));
  const trip = folder(await book(page), "Trip").id;
  await until("with all five in it", async () => (await book(page)).tabs.filter((t) => t.folder === trip).length === 5);

  const list = page.locator(".t-row");
  await row(page, "Trip").focus();
  await page.keyboard.press("ArrowLeft");
  await until("folded", async () => folder(await book(page), "Trip").collapsed);
  await page.keyboard.press("F2");
  await page.keyboard.type("Away");
  await page.keyboard.press("Enter");
  await until("renamed in its place", async () => folder(await book(page), "Away"));
  assert.ok(await list.evaluateAll((all) => all.some((r) => r === document.activeElement)), "the keyboard stays in the list");
  await page.close();
}

{ // Along the top: closing many with the mouse in one place.
  const page = await open("few&set=tabs.layout:horizontal");
  for (let i = 0; i < 6; i++) await page.locator('.t-strip [aria-label="New tab"]').click();
  await page.waitForTimeout(500);
  const wide = await page.locator(".t-strip .t-list .t-row").nth(2).boundingBox();
  await page.mouse.move(wide.x + 20, 18);
  const widths = () => page.locator(".t-strip .t-list .t-row:not([data-leaving])").evaluateAll((all) => all.map((r) => r.offsetWidth)), sizes = await widths();
  await page.mouse.click(wide.x + 20, 18, { button: "middle" });
  await until("closed", async () => (await widths()).length === sizes.length - 1);
  await page.waitForTimeout(400);
  const after = await widths();
  assert.equal(after[2], sizes[3], "the next one has come under the mouse, as wide as it was");
  await page.close();
}

{ // A page on its way is a frame behind what is drawn here: open is only where it was in the last frame, or a rim of nothing shows.
  const page = await open("set=tabs.layout:vertical");
  await page.locator('.w-tools [aria-label^="All tabs"]').first().click();
  await until("the page is a card", () => page.evaluate(() => !document.querySelector(".t-fly") && !!document.querySelector(".t-pic")));
  await page.evaluate(() => {
    globalThis.rims = [];
    let was = document.querySelector(".t-pic[data-on] .t-pic-page").getBoundingClientRect().width;
    // Seen once in a frame, after everything has moved.
    const sizes = new ResizeObserver(([e]) => {
      const [, w, r] = /M ?-?[\d.]+ -?[\d.]+ ?h ?(-?[\d.]+) ?a ?([\d.]+)/.exec(document.querySelector(".t-over")?.style.clipPath ?? "") ?? [];
      if (w) rims.push(Number(w) + 2 * Number(r) - was);
      was = e.contentRect.width;
    });
    new MutationObserver(() => document.querySelector(".t-fly") && sizes.observe(document.querySelector(".t-fly"))).observe(document.getElementById("app"), { childList: true, subtree: true });
  });
  await page.keyboard.press("Escape");
  await until("the page is back", () => page.evaluate(() => !document.querySelector(".t-over")));
  const rims = await page.evaluate(() => rims);
  assert.ok(rims.length > 4, `${rims.length} frames seen`);
  assert.ok(Math.max(...rims) < 2, `open beside the page by ${Math.max(...rims)} pixels`);
  await page.close();
}

{ // All tabs.
  const page = await open("set=tabs.layout:vertical");
  await page.locator('.w-tools [aria-label^="All tabs"]').first().click();
  await until("cards", () => page.locator(".t-pic").count());
  await page.waitForTimeout(900);
  const now = await report(page);
  assert.equal(now.panes.length, 0);
  assert.ok(now.previews.length > 2 && now.previews.length <= 8, `a few run: ${now.previews.length}`);
  const places = () => page.locator(".t-pic").evaluateAll((all) => all.map((c) => [c.offsetLeft, c.offsetTop].join()).join(";"));
  const there = await places();
  await page.keyboard.type("dough");
  await page.waitForTimeout(300);
  assert.equal(await places(), there, "searching moves nothing");
  assert.equal(await page.locator(".t-pic:not([data-dark])").count(), 1);
  await shot(page, "overview-search");
  await page.keyboard.press("Enter");
  await until("back in the page it found", async () => (await report(page)).panes[0]?.tab === tab(await book(page), "Dough").id);
  await until("the grid is gone", async () => !(await page.locator(".t-over").count()));
  await page.waitForTimeout(300);
  await page.locator('.w-tools [aria-label^="All tabs"]').first().click();
  await page.waitForTimeout(700);
  await carry(page, await middle(page.locator(".t-pic").filter({ hasText: "Flights" })), await middle(page.locator(".t-pic").filter({ hasText: "Charge" })), () => shot(page, "overview-carry"));
  await until("a card dropped among a folder's is in it", async () => tab(await book(page), "Flights").folder === folder(await book(page), "Cameras").id);
  await page.keyboard.press("Escape");
  await until("closed with Escape", async () => !(await page.locator(".t-over").count()));
  await page.close();
}

{ // Spaces.
  const page = await open("set=tabs.layout:vertical"), was = (await book(page)).space;
  await page.locator(".w-one").nth(1).click();
  await until("another Space", async () => (await book(page)).space !== was);
  await page.locator(".w-space").click();
  await shot(page, "spaces-menu");
  await page.getByRole("menuitem", { name: "New Space" }).click();
  await page.keyboard.type("Evenings");
  await shot(page, "spaces-new");
  await page.keyboard.press("Enter");
  await until("the new one is open", () => page.locator(".w-space").filter({ hasText: "Evenings" }).count());
  await page.close();
}
await done("tabs");
