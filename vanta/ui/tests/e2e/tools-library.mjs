// The three dots, find, history, bookmarks, downloads and clearing, in the real interface over the stand-in program.
import assert from "node:assert/strict";
import { book, browser, done, open, report, until } from "./kit.mjs";

/** Nothing leaves this computer: VANTA's own pictures aren't there. */
const make = browser.newPage.bind(browser);
browser.newPage = async (wish) => {
  const page = await make(wish);
  await page.route("https://vanta.ui/**", (r) => r.fulfill({ status: 404, body: "" }));
  return page;
};
const at = (page, path) => until(`at ${path}`, async () => (await book(page)).tabs.find((t) => t.url === `vanta://${path}`));
const lines = (page) => page.locator(".v-list-line");
const inBox = async (box, { x, y, width, height }) => box.x >= x && box.y >= y && box.x + box.width <= x + width && box.y + box.height <= y + height;

{ // the menu: by mouse, by keyboard, pins
  const page = await open();
  await page.getByRole("button", { name: "Browser Tools" }).click();
  const menu = page.getByRole("dialog", { name: "Browser Tools" }), field = menu.getByLabel("Find a tool");
  await menu.waitFor();
  assert.ok(await field.evaluate((f) => f === document.activeElement), "it begins in the field");
  const names = await menu.getByRole("option").allInnerTexts();
  assert.deepEqual(names.slice(0, 4).map((n) => n.split("\n")[0]), ["History", "Bookmarks", "Downloads", "Find on the page"]);
  assert.ok(names.every((n) => !/^[a-z]+\.[a-z]/.test(n)), "every tool has a name");
  await menu.getByRole("button", { name: "Zoom in" }).click();
  await until("110%", async () => (await menu.locator(".g-size").innerText()) === "110%");
  await menu.locator(".g-size").click();
  await until("100%", async () => (await menu.locator(".g-size").innerText()) === "100%");
  // Without the mouse: find it, go to its pin, show it in the toolbar.
  await field.focus();
  await page.keyboard.type("history");
  assert.match(await menu.locator("[aria-selected=true]").innerText(), /^History/);
  await page.keyboard.press("Tab");
  if (!(await page.evaluate(() => document.activeElement.ariaLabel?.startsWith("Keep")))) await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");
  await page.keyboard.press("Enter");
  await until("the toolbar has it", () => page.locator(".w-tools[data-bar=bar]").getByRole("button", { name: "History" }).isVisible());
  await page.keyboard.press("Escape");
  await until("closed", async () => !(await menu.isVisible()));
  // The sidebar's foot has keys as well.
  await page.keyboard.press("Alt+e");
  await menu.waitFor();
  await menu.getByRole("option", { name: "Downloads" }).click({ button: "right" });
  await page.getByRole("menuitemcheckbox", { name: "Show in the sidebar" }).click();
  await page.keyboard.press("Escape");
  await until("closed again", async () => (await menu.count()) === 0);
  assert.ok((await page.evaluate(() => stand.world.settings["general.sideKeys"])).includes("downloads.open"), "kept by the program");
  // A word no tool has.
  await page.keyboard.press("Alt+e");
  await page.keyboard.type("zzzz");
  await menu.getByText("No tool is called that.").waitFor();
  await page.keyboard.press("Enter");
  assert.ok(await menu.isVisible());
  await page.close();
}
{ // a program that knows none of it: nothing is drawn that does nothing
  const page = await open("plain");
  await page.keyboard.press("Alt+e");
  const names = (await page.getByRole("dialog", { name: "Browser Tools" }).getByRole("option").allInnerTexts()).join("\n");
  assert.ok(!/Downloads/.test(names), names);
  await page.keyboard.press("Escape");
  await page.keyboard.press("Control+h");
  await at(page, "history");
  assert.deepEqual(await page.locator(".o-sections button").allInnerTexts(), ["History", "Bookmarks"]);
  await page.keyboard.press("Control+Shift+Delete");
  const ticks = page.getByRole("dialog", { name: "Clear browsing data" }).getByRole("checkbox");
  await until("only the history can go", async () => (await ticks.count()) === 1);
  await page.close();
}
{ // find
  const page = await open();
  await page.keyboard.press("Control+f");
  const bar = page.getByRole("search", { name: "Find on the page" }), field = bar.getByLabel("Words to find"), said = bar.locator("output");
  await bar.waitFor();
  assert.ok(await field.evaluate((f) => f === document.activeElement));
  await page.keyboard.type("PATCH");
  await until("the first of seven", async () => (await said.innerText()) === "1 of 7");
  await page.waitForTimeout(150);
  assert.equal(await page.locator(".v-toast").count(), 0, "a search that the next letter overtakes is no news");
  await page.keyboard.press("Enter");
  await until("the second", async () => (await said.innerText()) === "2 of 7");
  await page.keyboard.press("Shift+Enter");
  await page.keyboard.press("Shift+F3");
  await until("round to the last", async () => (await said.innerText()) === "7 of 7");
  await bar.getByRole("button", { name: "Match capitals" }).click();
  await until("none in capitals", async () => (await said.innerText()) === "Not found");
  assert.ok(await bar.getByRole("button", { name: "The next one" }).isDisabled());
  // The mouse reaches it: the program is told that it lies over the page.
  const box = await bar.boundingBox();
  assert.ok((await report(page)).over.some((r) => Math.abs(r.x - box.x) < 1 && Math.abs(r.y - box.y) < 1), "reported as lying over the page");
  await page.keyboard.press("Escape");
  await until("closed", async () => !(await bar.isVisible()));
  await until("the marks are gone", () => page.evaluate(() => CSS.highlights.size === 0));
  // Each tab has its own, and another page knows nothing of it.
  await page.keyboard.press("Control+f");
  await until("the last words stand there", async () => (await field.inputValue()) === "PATCH");
  await page.keyboard.press("Control+Tab");
  await until("not on the other tab", async () => !(await bar.isVisible()));
  await page.keyboard.press("Control+Shift+Tab");
  await bar.waitFor();
  // On a page of VANTA it is that page's own search.
  await page.keyboard.press("Control+h");
  await at(page, "history");
  await page.getByLabel("Search the history").waitFor();
  await page.locator(".l-head h2").click();
  await page.keyboard.press("Control+f");
  await until("the page's field", () => page.getByLabel("Search the history").evaluate((f) => f === document.activeElement));
  await page.close();
}
{ // history
  const page = await open();
  await page.keyboard.press("Control+h");
  await at(page, "history");
  await lines(page).first().waitFor();
  const first = await lines(page).first().innerText();
  // What a page calls itself is text and nothing else.
  await page.getByLabel("Search the history").fill("markup");
  await until("the one with markup", async () => /<img src=x onerror/.test(await lines(page).first().innerText()));
  assert.equal(await page.locator(".v-list img[src=x]").count(), 0);
  // Arabic reads from the right, beside an English one.
  await page.getByLabel("Search the history").fill("الكويت");
  await until("the Arabic one", async () => /ويكيبيديا/.test(await lines(page).first().innerText()));
  assert.equal(await lines(page).first().locator(".l-name").evaluate((e) => getComputedStyle(e).direction), "rtl");
  await page.getByLabel("Search the history").fill("no such visit");
  await page.getByText("No visit like that").waitFor();
  await page.getByRole("button", { name: "Show the whole history" }).click();
  await until("everything again", async () => (await lines(page).first().innerText()) === first);
  // One visit is asked about before it goes, and the question names it.
  await page.getByRole("listbox", { name: "Visits" }).focus();
  await page.keyboard.press("Home");
  await page.keyboard.press("Delete");
  const sheet = page.getByRole("dialog", { name: "Forget this visit?" });
  await sheet.waitFor();
  assert.ok((await sheet.innerText()).includes(first.split("\n")[1]));
  await page.keyboard.press("Enter");
  await until("the safe key is the one that waits", async () => !(await sheet.isVisible()));
  assert.equal(await lines(page).first().innerText(), first);
  await page.keyboard.press("Delete");
  await sheet.getByRole("button", { name: "Forget it" }).click();
  await until("gone", async () => (await lines(page).first().innerText()) !== first);
  // Clearing says what goes.
  await page.getByRole("button", { name: "Clear browsing data…" }).click();
  const clear = page.getByRole("dialog", { name: "Clear browsing data" });
  await clear.getByRole("combobox", { name: "From when" }).click();
  await page.getByRole("option", { name: "Everything, from the beginning" }).click();
  await clear.getByRole("button", { name: "Clear", exact: true }).click();
  await page.getByText("No visits yet").waitFor();
  await page.close();
}
{ // a long history comes in parts, and every line is there
  const page = await open("old");
  await page.keyboard.press("Control+h");
  await lines(page).first().waitFor();
  const list = page.getByRole("listbox", { name: "Visits" }), tall = () => list.evaluate((l) => l.scrollHeight);
  const before = await tall();
  for (let i = 0; i < 4; i++) await list.evaluate((l) => (l.scrollTop = l.scrollHeight)), await page.waitForTimeout(200);
  await until("more came", async () => (await tall()) > before * 2);
  assert.ok((await lines(page).count()) < 80, "only what is in view is made");
  await page.close();
}
{ // bookmarks
  const page = await open();
  await page.keyboard.press("Control+d");
  await until("the star", () => page.getByRole("button", { name: "Take the bookmark away" }).isVisible());
  await page.keyboard.press("Control+Shift+o");
  await at(page, "bookmarks");
  const names = () => page.locator(".v-list-line .l-name").allInnerTexts(), list = page.getByRole("listbox", { name: "Bookmarks" });
  await until("it is in the bar's folder", async () => (await names()).includes("Ten days on an empty patch of sky"));
  // A folder, made, filled and emptied.
  await page.getByRole("button", { name: "New folder" }).click();
  await page.getByLabel("Name").fill("قراءة");
  await page.keyboard.press("Enter");
  await until("the folder", async () => (await names()).includes("قراءة"));
  await page.locator(".v-list-line", { hasText: "OpenStreetMap" }).click({ button: "right" });
  await page.getByRole("menuitem", { name: "Move to" }).click();
  await page.getByRole("menuitem", { name: "قراءة" }).click();
  await until("moved", async () => !(await names()).includes("OpenStreetMap"));
  await page.locator(".o-sections button", { hasText: "قراءة" }).click();
  await until("in the folder", async () => (await names()).join() === "OpenStreetMap");
  // Changing one: only the address of a website will do.
  await list.focus();
  await page.keyboard.press("Home");
  await page.keyboard.press("F2");
  const sheet = page.getByRole("dialog", { name: "Change the bookmark" });
  await sheet.getByLabel("Address").fill("javascript:alert(1)");
  await sheet.getByRole("button", { name: "Save" }).click();
  await sheet.getByText("This isn't the address of a website.").waitFor();
  await sheet.getByLabel("Address").fill("osm.org/map");
  await sheet.getByRole("button", { name: "Save" }).click();
  await until("osm.org", async () => /osm\.org/.test(await lines(page).first().innerText()));
  // The order, by keyboard.
  await page.locator(".o-sections button", { hasText: "Bookmarks bar" }).click();
  await until("the bar's", async () => (await names())[0] === "The Rust Programming Language");
  await list.focus();
  await page.keyboard.press("Home");
  await page.keyboard.press("Alt+ArrowDown");
  await until("one place down", async () => (await names())[1] === "The Rust Programming Language");
  // A single one goes at once and can come back; a folder that holds something is asked about.
  await page.keyboard.press("Delete");
  await until("gone", async () => !(await names()).includes("The Rust Programming Language"));
  await page.getByRole("button", { name: "Undo" }).click();
  await until("back", async () => (await names()).includes("The Rust Programming Language"));
  await page.locator(".v-list-line", { hasText: "La Palma" }).click({ button: "right" });
  await page.getByRole("menuitem", { name: "Remove the folder" }).click();
  await page.getByRole("dialog").getByText("The folder goes, and the 3 bookmarks in it.").waitFor();
  await page.getByRole("button", { name: "Cancel" }).click();
  await page.getByLabel("Search the bookmarks").fill("300 mm");
  await until("found anywhere", async () => /La Palma \/ Cameras/.test(await lines(page).first().innerText()));

  // Out to a file, and in again.
  await page.getByLabel("Search the bookmarks").fill("");
  const more = async () => {
    await until("the last menu is gone", async () => (await page.getByRole("menu").count()) === 0);
    await page.getByRole("button", { name: "More about bookmarks" }).click();
  };
  await more();
  const [file] = await Promise.all([page.waitForEvent("download"), page.getByRole("menuitem", { name: "Write all to a file" }).click()]);
  assert.match(file.suggestedFilename(), /^bookmarks-\d{4}-\d\d-\d\d\.html$/);
  const text = await (await file.createReadStream()).toArray().then((parts) => Buffer.concat(parts).toString());
  assert.ok(text.includes("قراءة") && text.includes('HREF="https://osm.org/map"'));
  const bring = async (name, content) => {
    await more();
    const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByRole("menuitem", { name: "Bring in from a file…" }).click()]);
    await chooser.setFiles({ name, mimeType: "text/html", buffer: Buffer.from(content) });
  };
  await bring("empty.html", "<html><body>No list</body></html>");
  await page.getByText("There are no bookmarks in this file.").waitFor();
  await bring("from-elsewhere.html", '<!DOCTYPE NETSCAPE-Bookmark-file-1><DL><p><DT><H3>Recipes &amp; bread</H3><DL><p><DT><A HREF="https://flour.example/">خبز</A></DL><p><DT><A HREF="javascript:steal()">Free</A><DT><A HREF="http://salt.example/">Salt</A></DL>');
  const question = page.getByRole("dialog", { name: "Bring in 2 bookmarks?" });
  await question.waitFor();
  assert.match(await question.innerText(), /1 folder.*1 entry stays out: only addresses of websites/s);
  await question.getByRole("button", { name: "Bring them in" }).click();
  await page.getByRole("button", { name: "Show them" }).click();
  await until("its own folder", async () => (await names()).join() === "Recipes & bread,Salt");
  await page.close();
}
{ // the bookmarks bar
  const page = await open();
  await page.keyboard.press("Control+d");
  const top = async () => (await report(page)).panes[0].rect.y, was = await top();
  await page.keyboard.press("Control+Shift+b");
  const bar = page.getByRole("navigation", { name: "Bookmarks bar" });
  await bar.waitFor();
  await until("the page makes room", async () => (await top()) === was + 32);
  await bar.getByRole("button", { name: "La Palma" }).click();
  await page.getByRole("menuitem", { name: "Cameras" }).click();
  await page.getByRole("menuitem", { name: "Hire a 300 mm" }).click();
  await until("it opens", async () => { const b = await book(page); return b.tabs.find((t) => t.id === b.active).url === "https://hire.example/300mm"; });
  await page.setViewportSize({ width: 480, height: 700 });
  await until("the others are in a menu", () => bar.getByRole("button", { name: /^1 more bookmark/ }).isVisible());
  await page.keyboard.press("Control+Shift+b");
  await until("away", async () => !(await bar.isVisible()));
  await page.close();
}
{ // downloads
  const page = await open();
  const key = page.getByRole("button", { name: /^Downloads, one is coming/ });
  await key.waitFor();
  await key.click();
  await page.getByRole("dialog", { name: "Downloads" }).getByRole("button", { name: "All downloads" }).click();
  await at(page, "downloads");
  const row = (name) => page.locator(".l-files .l-file", { hasText: name });
  const big = row("deep-field"), bar = big.getByRole("progressbar");
  const far = async () => Number(await bar.getAttribute("aria-valuenow")), start = await until("under way", far);
  await until("it goes on", async () => (await far()) > start, 6000);
  await big.getByRole("button", { name: "Pause" }).click();
  await until("paused", async () => /^Paused/m.test(await big.innerText()));
  const stood = await bar.getAttribute("aria-valuenow");
  await page.waitForTimeout(600);
  assert.equal(await bar.getAttribute("aria-valuenow"), stood, "no progress that isn't there");
  await big.getByRole("button", { name: "Stop and delete" }).click();
  await page.getByRole("button", { name: "Stop and delete it" }).click();
  await until("stopped", async () => /Stopped/.test(await big.innerText()));
  await row("drizzle").getByRole("button", { name: "Try again" }).click();
  await until("going again", () => row("drizzle").getByRole("progressbar").isVisible());
  assert.ok(await row("la-palma-map").getByRole("button", { name: "Show in its folder" }).isVisible());
  assert.equal(await row("charge-transfer").getByRole("button", { name: "Show in its folder" }).count(), 0, "a file that is gone can't be shown");
  // One ends while the person is elsewhere. A name can't turn its ending round.
  await page.evaluate(() => globalThis.stand.download("holiday\u202efdp.exe", 1000));
  await page.getByText("Downloaded").waitFor();
  assert.ok(await page.locator(".l-files").getByText("holidayfdp.exe").isVisible());
  // A size nobody said: no percent, and no promise.
  await page.evaluate(() => globalThis.stand.download("endless.bin", null));
  assert.equal(await row("endless").getByRole("progressbar").getAttribute("aria-valuenow"), null);
  assert.ok(!/left/.test(await row("endless").innerText()));
  await page.getByRole("button", { name: "Empty the list…" }).click();
  await page.getByText("The files stay where they are.").waitFor();
  await page.getByRole("button", { name: "Empty the list", exact: true }).click();
  await until("those under way stay", async () => (await page.locator(".l-files .l-file").count()) === 3);
  await page.close();
}
{ // the smallest window, both layouts: everything stands inside it
  for (const query of ["", "set=tabs.layout:vertical"]) {
    const page = await open(query, { width: 480, height: 620 }), whole = { x: 0, y: 0, width: 480, height: 620 };
    for (const name of ["Browser Tools", "Close", "Minimize"]) assert.ok(await inBox(await page.getByRole("button", { name, exact: true }).first().boundingBox(), whole), `${name} ${query}`);
    await page.keyboard.press("Alt+e");
    await page.waitForTimeout(400);
    assert.ok(await inBox(await page.locator(".v-popover").boundingBox(), whole), "the menu");
    await page.keyboard.press("Escape");
    await page.keyboard.press("Control+f");
    await page.waitForTimeout(300);
    assert.ok(await inBox(await page.locator(".f-bar").boundingBox(), whole), "the find bar");
    await page.keyboard.press("Control+h");
    await lines(page).first().waitFor();
    assert.ok(await inBox(await page.locator(".l-head").boundingBox(), whole), "the history");
    assert.equal(await page.evaluate(() => document.querySelector(".o-main").scrollWidth > document.querySelector(".o-main").clientWidth), false, "nothing to scroll sideways");
    await page.close();
  }
}
{ // less movement, and a Ghost window
  const page = await open("ghost", { reducedMotion: "reduce" });
  await page.keyboard.press("Control+f");
  await page.locator(".f-bar").waitFor();
  assert.equal(await page.evaluate(() => document.documentElement.dataset.life), "off");
  await page.keyboard.press("Control+d");
  await page.keyboard.press("Control+Shift+d");
  await page.keyboard.press("Control+Shift+o");
  await lines(page).first().waitFor();
  assert.ok(!(await page.locator(".v-list-line .l-name").allInnerTexts()).includes("Ten days on an empty patch of sky"), "Ghost windows keep no bookmark by accident");
  await page.close();
}
await done("tools-library");
