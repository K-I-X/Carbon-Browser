// The window with the keyboard alone, what hides and comes back, a page's whole screen, and a panel. SHOTS=<folder> keeps pictures.
import assert from "node:assert/strict";
import { book, carry, done, middle, open, report, row, until } from "./kit.mjs";

const shot = (page, name) => process.env.SHOTS && page.screenshot({ path: `${process.env.SHOTS}/${name}.png` });
const has = (page) => page.evaluate(() => document.activeElement?.getAttribute("aria-label") ?? document.activeElement?.tagName);
const stand = (page, to) => page.evaluate((to) => globalThis.stand.window(to), to);
const command = (page, id) => page.evaluate((id) => globalThis.stand.tell("command", id), id);

for (const layout of ["vertical", "horizontal"]) {
  const page = await open(`set=tabs.layout:${layout}`), list = page.locator('[role="tree"], [role="tablist"]').first();
  assert.ok(await list.count(), "the tabs are a list with a role");

  // Every stop of Tab has a name and can be seen.
  const stops = new Set();
  for (let i = 0; i < 40; i++) {
    await page.keyboard.press("Tab");
    await page.waitForTimeout(40);
    const now = await page.evaluate(() => {
      const e = document.activeElement;
      // The stand-in's pages lie in the same document; on Windows they don't.
      if (!e?.closest("#app")) return null;
      const box = e.getBoundingClientRect(), look = getComputedStyle(e);
      const name = e.getAttribute("aria-label") ?? document.getElementById(e.getAttribute("aria-labelledby") ?? "")?.textContent ?? e.textContent;
      return { name, seen: box.width > 0 && box.height > 0 && box.right > 0 && box.left < innerWidth, ring: look.outlineStyle !== "none" || look.boxShadow !== "none" || !!e.closest(".a-bar") || (e.matches("[role=separator]") && getComputedStyle(e, "::after").opacity > 0), what: e.outerHTML.slice(0, 160) };
    });
    if (!now) {
      if (stops.size) break;
      continue;
    }
    assert.ok(now.name?.trim(), `a name: ${now.what}`);
    assert.ok(now.seen, `on the screen: ${now.name}`);
    assert.ok(now.ring, `the focus is to be seen: ${now.name}`);
    stops.add(now.name);
  }
  assert.ok(stops.size >= 8, [...stops].join(" | "));

  // Arrows go through the tabs, Enter opens, Delete closes and the next one has the keyboard.
  const first = row(page, "Long night mix");
  await first.focus();
  await page.keyboard.press(layout === "vertical" ? "ArrowDown" : "ArrowRight");
  assert.match(await page.evaluate(() => document.activeElement.dataset.name), /Flights/);
  await page.keyboard.press("Enter");
  await until("opened with Enter", async () => (await report(page)).panes[0].tab === (await book(page)).tabs.find((t) => t.title.startsWith("Flights")).id);
  await page.keyboard.press("Shift+F10");
  await until("its menu", () => page.locator(".v-menu").count());
  await page.keyboard.press("Escape");
  await until("back on the tab", async () => page.evaluate(() => document.activeElement.dataset.name?.startsWith("Flights")));
  const many = (await book(page)).tabs.length;
  await page.keyboard.press("Delete");
  await until("closed", async () => (await book(page)).tabs.length === many - 1);
  await until("the keyboard is on the next", () => page.evaluate(() => !!document.activeElement.dataset.tab));

  // Carried with the keyboard: Ctrl+Shift+arrow, letting go puts it down.
  const before = (await book(page)).tabs.map((t) => t.id);
  await row(page, "Issue 1184").focus();
  await page.keyboard.down("Control");
  await page.keyboard.down("Shift");
  await page.keyboard.press(layout === "vertical" ? "ArrowUp" : "ArrowLeft");
  await page.keyboard.up("Shift");
  await page.keyboard.up("Control");
  await until("moved", async () => (await book(page)).tabs.map((t) => t.id).join() !== before.join());

  // After the mouse the page has the keyboard; after the keyboard the bar keeps it.
  await page.waitForTimeout(700);
  await row(page, "Issue 1184").click();
  await until("the page has the keyboard", async () => (await has(page)) === "BODY");
  await page.locator('[aria-label="VANTA"]').click();
  await page.keyboard.press("Escape");
  await page.close();
}

{ // What hides: the narrow sidebar, the hidden one, and nothing but the page.
  const page = await open('set=tabs.layout:vertical&keep={"tabs.side":"narrow"}');
  const icons = () => page.locator(".t-side .t-row .t-icon").evaluateAll((all) => all.map((i) => i.getBoundingClientRect().x));
  const shut = await icons(), hole = (await report(page)).panes[0].rect;
  for (const { w, x } of await page.locator(".t-side .t-row[data-tab]").evaluateAll((all) => all.map((r) => ({ w: r.offsetWidth, x: r.querySelector(".t-icon").getBoundingClientRect().x - r.getBoundingClientRect().x })))) assert.deepEqual([w, x], [44, 10], "a place of 44 with the icon in its middle");
  await page.mouse.move(30, 300);
  await until("open", () => page.locator(".t-side[data-lies]").count());
  const ways = [];
  for (let i = 0; i < 12; i++) ways.push(await icons()), await page.waitForTimeout(25);
  assert.ok(ways.every((w) => w.every((x, i) => Math.abs(x - shut[i]) < 0.6)), "the icons stand still");
  assert.deepEqual((await report(page)).panes[0].rect, hole, "and so does the page");
  await shot(page, "narrow-open");
  await page.mouse.move(900, 400);
  await until("shut", async () => !(await page.locator(".t-side[data-lies]").count()));

  await command(page, "tabs.hide");
  await until("gone", async () => (await report(page)).panes[0].rect.x < 10);
  await page.mouse.move(1, 400);
  await until("it comes at the edge", async () => (await page.locator(".t-side").boundingBox()).x > -2);
  await shot(page, "hidden-open");
  await page.mouse.move(900, 400);
  await until("and goes", async () => (await page.locator(".t-side").boundingBox()).x < -100);

  await command(page, "window.immersive");
  await until("only the page", async () => (({ x, y, w, h }) => !x && !y && w === 1280 && h === 800)((await report(page)).panes[0].rect));
  await page.mouse.move(600, 1);
  await until("the bar comes", async () => (await page.locator(".w-top").boundingBox()).y > -2);
  await shot(page, "immersive-bar");
  await page.mouse.move(600, 500);
  await until("the bar goes", async () => (await page.locator(".w-top").boundingBox()).y < -30);
  // With the keyboard: the address comes too.
  await command(page, "address.focus");
  await until("the address is there", async () => (await page.locator(".w-top").boundingBox()).y > -2 && (await page.evaluate(() => document.activeElement.tagName)) === "INPUT");
  await page.keyboard.press("Escape");
  await command(page, "window.immersive");
  await page.close();
}

{ // A page takes the whole window, and gives it back.
  const page = await open("set=tabs.layout:vertical"), was = (await report(page)).panes[0].rect;
  await stand(page, { fullscreen: true, pageFullscreen: true });
  await until("all of it", async () => (await report(page)).panes[0].rect.w === 1280);
  assert.equal(await page.locator(".w-top, .t-side").count(), 0);
  assert.match(await page.locator(".v-toast").textContent(), /has the whole screen/);
  await shot(page, "page-whole");
  await stand(page, { fullscreen: false, pageFullscreen: false });
  await until("as before", async () => JSON.stringify((await report(page)).panes[0].rect) === JSON.stringify(was));
  await page.close();
}

{ // A panel beside the page, and over it where there is no room.
  const page = await open("set=tabs.layout:vertical");
  const show = () => page.evaluate(async () => {
    const { addPanel, showPanel } = await import("/src/window/frame.ts");
    addPanel({ id: "probe", title: "Notes", icon: "note", body: () => "Words in a panel" });
    showPanel("probe");
  });
  await show();
  await until("the page makes room", async () => (({ x, w }) => x + w < 1280 - 340)((await report(page)).panes[0].rect));
  await shot(page, "panel");
  await page.setViewportSize({ width: 620, height: 700 });
  await until("the page keeps its place", async () => (await report(page)).panes[0].rect.w > 280);
  await shot(page, "panel-small");
  await page.keyboard.press("Escape");
  await until("closed", async () => !(await page.locator(".w-panel").count()));
  await page.close();
}

{ // Pages that are in trouble.
  const page = await open("set=tabs.layout:vertical"), set = (trouble) => page.evaluate((trouble) => {
    const { world, tell } = globalThis.stand;
    tell("tabs.tab", Object.assign(world.tabs.tabs.find((t) => t.id === world.tabs.active), { trouble }));
  }, trouble);
  await set("crashed");
  await until("it says so", () => page.getByText("This page stopped working").count());
  await until("no page is there", async () => (await report(page)).panes.length === 0);
  await shot(page, "crashed");
  await set("frozen");
  await until("it isn't answering", () => page.getByText("This page isn’t answering").count());
  await until("the page is still there", async () => (await report(page)).panes.length === 1);
  await shot(page, "frozen");
  await page.close();
}
await done("keys");
