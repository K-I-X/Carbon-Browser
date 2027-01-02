// The results page against its stand-in. Needs `npm run dev` and Playwright.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { browser, done, errors, until, URL_UI } from "./kit.mjs";
import { MAP, serveTiles } from "./tiles.mjs";

const PAGE = `${URL_UI}search.html`;
async function open(query, { width = 1440, height = 900, ...more } = {}) {
  const context = await browser.newContext({ viewport: { width, height }, ...more }), page = await context.newPage();
  page.on("pageerror", (e) => errors.push(e.stack ?? e.message));
  page.on("console", (m) => m.type() === "error" && !/ERR_|Failed to load/.test(m.text()) && errors.push(m.text()));
  // No website is ever reached from here; each of them is this page.
  await context.route(/^https?:\/\/(?!localhost)/, (route) => route.fulfill({ contentType: "text/html", body: "<title>Elsewhere</title><h1>Elsewhere</h1>" }));
  await page.addInitScript(() => {
    globalThis.shifts = 0;
    new PerformanceObserver((list) => list.getEntries().forEach((e) => (globalThis.shifts += e.value))).observe({ type: "layout-shift", buffered: true });
  });
  await page.goto(`${PAGE}${query}`);
  await page.locator(".s-head").waitFor();
  await page.waitForTimeout(250);
  return page;
}
const titles = (page) => page.locator("main .s-found h2").allInnerTexts();
const state = (page) => page.evaluate(() => ({ url: location.search, top: scrollY, at: document.activeElement.textContent, chosen: [...document.querySelectorAll("[data-chosen]")].map((e) => e.dataset.block) }));
const asked = (page) => page.evaluate(() => JSON.parse(sessionStorage.getItem("stand-in")).asked);

{ // Results, and the keyboard.
  const page = await open("?q=kuwait+towers");
  const all = await titles(page);
  assert.ok(all.length >= 9);
  assert.equal(await page.title(), "kuwait towers - VANTA Search");
  // A title can look like an address, but the place for the real one is VANTA's.
  const fake = page.locator(".s-found").filter({ hasText: "kuwait-towers.example: official tickets" });
  assert.match(await fake.locator(".s-host").innerText(), /login\.attacker\.example$/);
  assert.ok(await page.locator(".s-found").first().locator("a[rel=noreferrer]").count());

  await page.keyboard.press("j");
  assert.equal((await state(page)).at, all[0]);
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("j");
  await page.keyboard.press("k");
  assert.equal((await state(page)).at, all[1]);
  await page.keyboard.press("x");
  for (let i = 0; i < 6; i++) await page.keyboard.press("j");
  await page.keyboard.press("x");
  const before = await state(page);
  assert.equal(before.chosen.length, 2);
  assert.ok(before.top > 100, "the page follows the keyboard");

  // Away and back: the same place, the same choice, the same result under the keyboard.
  await page.keyboard.press("Enter");
  await page.locator("h1", { hasText: "Elsewhere" }).waitFor();
  await page.goBack();
  await page.locator(".s-found").first().waitFor();
  await until("everything is as it was", async () => assert.deepEqual(await state(page), before) ?? true);
  assert.deepEqual(await titles(page), all);
  assert.equal(await page.locator(".s-tray li:not(.s-room)").count(), 2);

  await page.keyboard.press("/");
  assert.equal(await page.evaluate(() => document.activeElement.id), "s-words");
  await page.keyboard.press("Escape");
  await page.keyboard.press("?");
  await page.getByRole("dialog", { name: "Keys" }).waitFor();
  await page.keyboard.press("Escape");
  await page.context().close();
}
{ // The field: suggestions of every kind, by keyboard, and another search.
  const page = await open("?q=weather");
  await page.locator("#s-words").fill("kuwait");
  await page.getByRole("option").nth(5).waitFor();
  const offers = await page.getByRole("option").allInnerTexts();
  assert.ok(offers.some((o) => o.includes("encyclopedia.example")) && offers.some((o) => o.includes("kuwait towers height")), offers.join());
  await page.keyboard.press("ArrowDown");
  assert.equal(await page.locator("#s-words").getAttribute("aria-activedescendant"), await page.getByRole("option", { selected: true }).getAttribute("id"));
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("Enter");
  await page.waitForURL(/\?q=kuwait$/);
  assert.equal(await page.locator("#s-words").inputValue(), "kuwait");
  // Typing and then nothing: what was asked stands there again.
  await page.locator("#s-words").fill("some");
  await page.keyboard.press("Escape");
  assert.equal(await page.locator("#s-words").inputValue(), "kuwait");
  // A shortcut says where it goes before it goes there.
  await page.locator("#s-words").fill("!w otters");
  await page.getByRole("option", { name: /Wikipedia: otters/ }).waitFor();
  await page.context().close();
}
{ // Kinds and filters are addresses, so back undoes them one by one.
  const page = await open("?q=kuwait+towers");
  await page.getByRole("button", { name: /^Date/ }).click();
  await page.getByRole("option", { name: "Past week" }).click();
  await page.waitForURL(/7d/);
  assert.match(await page.locator(".s-filter[data-on]").innerText(), /Past week/);
  await page.getByRole("button", { name: /^Date/ }).click();
  await page.getByRole("option", { name: "Your own dates" }).click();
  await page.locator(".s-date").first().fill("2026-11-05");
  await page.locator(".s-date").nth(1).fill("2026-11-01");
  assert.equal(await page.getByRole("button", { name: "Use these dates" }).isDisabled(), true);
  await page.locator(".s-date").nth(1).fill("2026-12-01");
  await page.getByRole("button", { name: "Use these dates" }).click();
  await page.waitForURL(/2026-11-05/);
  assert.match(await page.locator(".s-filter[data-on]").innerText(), /5 Nov 2026 to 1 Dec 2026/);
  await page.goBack();
  await page.waitForURL(/7d/);
  await page.getByRole("link", { name: "Reset filters" }).click();
  await page.waitForURL((url) => !url.search.includes("7d"));
  await page.getByRole("link", { name: "News", exact: true }).click();
  await page.locator(".s-kinds [aria-current]", { hasText: "News" }).waitFor();
  await page.context().close();
}
{ // Slow sources: what is there stays where it is, and the page says who is still being asked.
  const page = await open("?q=kuwait+towers&state=slow");
  await page.locator(".s-found").first().waitFor();
  const place = () => page.locator(".s-found").evaluateAll((all) => Object.fromEntries(all.slice(0, 4).map((e) => [e.dataset.block, e.getBoundingClientRect().top])));
  assert.match(await page.getByRole("status").innerText(), /Still asking/);
  const first = await place();
  await until("all have answered", async () => !/Still asking/.test(await page.getByRole("status").innerText()), 6000);
  const last = await place();
  for (const url of Object.keys(first)) assert.equal(last[url], first[url], `${url} moved`);
  assert.ok((await page.evaluate(() => shifts)) < 0.001, `it shifted by ${await page.evaluate(() => shifts)}`);
  await page.getByRole("button", { name: "Put them in order" }).click();
  assert.equal(await page.getByRole("button", { name: "Put them in order" }).count(), 0);
  await page.context().close();
}
{ // Nothing in the page yet, one source silent, nothing found, everything away, and the engine itself broken.
  const first = await open("?q=kuwait+towers&state=first");
  await until("results come later", async () => (await titles(first)).length > 8, 5000);
  const silent = await open("?q=kuwait+towers&state=silent");
  assert.match(await silent.getByRole("status").innerText(), /Sample Forums\u2069 didn't answer/);
  assert.ok((await titles(silent)).length);
  const none = await open("?q=%22kuwait+towers%22+site%3Aa.example&state=none&after=7d");
  await none.getByRole("heading", { name: /Nothing found for/ }).waitFor();
  await none.getByRole("button", { name: /Search without the quotation marks/ }).click();
  await none.waitForURL((url) => url.searchParams.get("q") === "kuwait towers a.example");
  const away = await open("?q=kuwait+towers&state=offline");
  await away.getByRole("heading", { name: "No source could be reached" }).waitFor();
  assert.ok(await away.getByRole("link", { name: "Bing" }).getAttribute("href"));
  const broken = await open("?q=kuwait+towers&state=broken");
  await broken.getByRole("alert").filter({ hasText: "The index couldn't be opened" }).waitFor();
  await broken.getByRole("button", { name: "Search again" }).click();
  for (const page of [first, silent, none, away, broken]) await page.context().close();
}
{ // Spelling: said, and one click away from what was typed.
  const page = await open("?q=kuwiat+towers");
  assert.match(await page.locator(".s-spelling").innerText(), /Showing results for .*kuwait towers/);
  await page.locator(".s-spelling a").click();
  await page.waitForURL(/typed/);
  assert.match(await page.locator(".s-spelling").innerText(), /Did you mean/);
  await page.context().close();
}
{ // What one can do with a result: hide its site with undo, weigh it, see why, judge, compare, keep.
  const page = await open("?q=kuwait+towers"), all = await titles(page);
  const menu = async (n, name) => (await page.locator(".s-found .s-more").nth(n).click(), page.getByRole("menuitem", { name, exact: true }).click());
  await page.locator(".s-found h2 a").nth(1).focus();
  await page.keyboard.press("h");
  await until("its results are gone", async () => (await titles(page)).length === all.length - 1);
  assert.equal((await state(page)).at, all[2], "the keyboard goes on with the next result");
  await page.getByRole("button", { name: "Undo" }).click();
  assert.deepEqual(await titles(page), all, "undo brings them to the very same places");
  await until("the program knows", async () => assert.deepEqual((await asked(page)).filter((a) => a.cmd === "hide").map((a) => a.hide), [true, false]) ?? true);

  await menu(0, "Show kuwait-towers.example higher");
  await page.locator(".v-toast", { hasText: "From the next search on." }).getByRole("button", { name: "Undo" }).click();
  await until("the weight is as before", async () => assert.deepEqual((await asked(page)).filter((a) => a.cmd === "weigh").map((a) => a.weight), [1, 0]) ?? true);

  await page.locator(".s-found h2 a").nth(0).focus();
  await page.keyboard.press("w");
  const why = page.getByRole("dialog", { name: "Why it is here" });
  await why.getByText("Your words are in the title").waitFor();
  assert.match(await why.innerText(), /42%[^]*-6%/);
  await page.keyboard.press("Escape");

  await menu(2, "Say what you think");
  await page.getByText("It is out of date").click();
  assert.match(await page.getByRole("dialog").innerText(), /stays on this computer/);
  await page.getByRole("button", { name: "Keep it" }).click();
  await until("it is kept", async () => (await asked(page)).some((a) => a.cmd === "judge" && !a.good && a.note === "old"));

  for (const n of [0, 2, 4]) await page.locator(".s-axis [role=checkbox], .s-axis input").nth(n).click();
  await page.getByRole("button", { name: "Compare side by side" }).click();
  await until("three go side by side", async () => (await asked(page)).find((a) => a.cmd === "compare")?.urls.length === 3);
  await page.getByRole("button", { name: "Save this search" }).click();
  await page.getByRole("menuitem", { name: "Night sky" }).click();
  await page.getByText("Saved to Night sky").waitFor();
  const saved = (await asked(page)).find((a) => a.cmd === "save");
  assert.deepEqual([saved.space, saved.search.text], ["night", "kuwait towers"]);
  await page.context().close();
}
{ // Signs of the search language nobody knows are named, and one's own rules can be left out once.
  const page = await open("?q=kuwait+towers+inanchor%3Avisit");
  assert.match(await page.locator(".s-top").innerText(), /inanchor:visit.* isn't a search sign/);
  await page.getByRole("link", { name: "Show without them" }).click();
  await page.waitForURL(/rules=0/);
  await page.getByText("Shown without your rules.").waitFor();
  await page.getByRole("link", { name: "Use them again" }).click();
  await page.waitForURL((url) => !url.search.includes("rules"));
  await page.context().close();
}
{ // Pictures: a large view beside the wall, by keyboard too, and back to where one was.
  const page = await open("?q=towers&kind=images");
  const tile = page.locator(".s-tile a");
  const rows = await page.locator(".s-wall > ul").evaluate((ul) => {
    const ends = new Map();
    for (const t of ul.children) ends.set(t.offsetTop, t.getBoundingClientRect().right);
    return [...ends.values()].map((end) => ul.getBoundingClientRect().right - end);
  });
  assert.ok(rows.length > 4 && rows.slice(0, -1).every((gap) => gap >= 0 && gap < 1.5), `full rows are as wide as the wall: ${rows}`);
  await tile.nth(9).focus();
  const top = (await tile.nth(9).boundingBox()).y;
  await page.keyboard.press("Enter");
  const large = page.getByRole("region", { name: /^Picture:/ });
  await large.waitFor();
  await page.waitForTimeout(200);
  assert.ok(Math.abs((await tile.nth(9).boundingBox()).y - top) < 2, "what was picked stays under the eye");
  assert.match(await large.innerText(), /By\s+N. Muster|Licence/);
  const name = await large.getAttribute("aria-label");
  await page.keyboard.press("ArrowRight");
  assert.notEqual(await large.getAttribute("aria-label"), name);
  const kept = await large.getAttribute("aria-label");
  await large.getByRole("link", { name: "Open the page" }).click();
  await page.locator("h1", { hasText: "Elsewhere" }).waitFor();
  await page.goBack();
  await until("the same picture is open again", async () => (await page.locator(".s-large").getAttribute("aria-label")) === kept);
  await page.keyboard.press("Escape");
  assert.equal(await large.count(), 0);
  assert.equal(await page.evaluate(() => document.activeElement.closest(".s-tile") !== null), true);
  await page.keyboard.press("ArrowDown");
  assert.equal(await page.evaluate(() => document.activeElement.closest(".s-tile") !== null), true);
  await page.goto(`${PAGE}?q=kuwait+towers`);
  await page.locator(".s-strip a").nth(2).click();
  await page.locator(".s-large").waitFor();
  await page.context().close();
}
{ // Questions open in place, and are still open after coming back. A card keeps the room it was given.
  const page = await open("?q=kuwait+towers");
  await page.getByRole("button", { name: "Can one eat in the towers?" }).click();
  await page.getByText("turns once in thirty minutes").waitFor();
  await page.locator(".s-source a").first().click();
  await page.locator("h1", { hasText: "Elsewhere" }).waitFor();
  await page.goBack();
  await page.getByText("turns once in thirty minutes").waitFor();
  await page.goto(`${PAGE}?q=kuwait+weather&state=slow`);
  const box = async () => (await page.locator("[data-card=weather]").boundingBox()).height;
  const waiting = await box();
  await page.getByText("Feels like").waitFor();
  assert.equal(await box(), waiting);
  assert.ok((await page.evaluate(() => shifts)) < 0.001);
  await page.goto(`${PAGE}?q=currency`);
  await page.getByLabel("Amount").fill("10");
  await page.locator(".s-change output", { hasText: "32.55" }).waitFor();
  await page.getByRole("button", { name: "The other way round" }).click();
  await page.locator(".s-change output", { hasText: "3.0725" }).waitFor();
  await page.goto(`${PAGE}?q=${encodeURIComponent("12*(3+4)")}`);
  assert.equal(await page.locator(".s-sum output").innerText(), "84");
  await page.context().close();
}
{ // Places: the same numbers in the list and on the map, which is asked for only here, and the list alone when it can't be had.
  const page = await open("?q=coffee"), asked = [];
  page.on("request", (r) => r.url().endsWith(".pmtiles") && asked.push(r.url()));
  await page.waitForTimeout(300);
  assert.deepEqual(asked, [], "no map is fetched for other kinds");
  await serveTiles(page.context());
  await page.goto(`${PAGE}?q=coffee&kind=maps`);
  const marks = page.locator(".s-mark-on");
  await until("every place has its mark", async () => (await marks.count()) === 5, 10_000);
  await until("the map has streets", () => asked.length > 4, 10_000);
  await page.keyboard.press("j");
  await page.keyboard.press("j");
  await until("its mark is lit", async () => (await page.locator(".s-mark-on[data-on]").innerText()) === "2");
  await page.getByRole("button", { name: "4. The Example Library" }).click();
  assert.match(await page.locator(".s-place[data-viewed]").innerText(), /The Example Library/);
  await page.getByRole("button", { name: "With buildings" }).click();
  assert.equal(await page.getByRole("button", { name: "With buildings" }).getAttribute("aria-pressed"), "true");
  assert.match(await page.locator(".s-credit").innerText(), /OpenStreetMap/);
  const { x, y, width, height } = await page.locator(".s-chart").boundingBox();
  await page.mouse.move(x + width / 2, y + height / 2);
  await page.mouse.down();
  await page.mouse.move(x + width / 2 + 90, y + height / 2 + 40, { steps: 6 });
  await page.mouse.up();
  await page.getByRole("button", { name: "Search this area" }).click();
  await page.waitForURL(/near=29\.\d\d(,|%2C)4[78]\.\d\d(&|$)/);

  // Where this computer is goes no further than to a kilometre, and only after a click.
  await page.context().grantPermissions(["geolocation"]);
  await page.context().setGeolocation({ latitude: 29.376123, longitude: 47.977456, accuracy: 40 });
  await page.getByRole("button", { name: /^Near/ }).click();
  await page.getByRole("button", { name: "Where I am now" }).click();
  await page.getByText("Windows knows it to about 40 m").waitFor();
  await page.waitForURL(/near=29\.38(,|%2C)47\.98/);

  await page.context().unroute(MAP);
  await page.context().route(MAP, (route) => route.abort());
  await page.goto(`${PAGE}?q=coffee&kind=maps`);
  await page.getByText("The map couldn't be loaded.").waitFor({ timeout: 10_000 });
  assert.equal(await page.locator(".s-place").count(), 5);
  await page.evaluate(() => sessionStorage.setItem("stand-in", JSON.stringify({ settings: { "search.sourcesOff": ["vanta-map"] } })));
  await page.reload();
  await page.getByText("The map itself is switched off").waitFor();
  assert.equal(await page.locator(".s-map").count(), 0);
  // Prices are written as in the country, with when they were seen.
  await page.goto(`${PAGE}?q=towers&kind=shopping`);
  assert.match(await page.locator(".s-offer").first().innerText(), /KWD\s12\.500[^]*Price seen yesterday/);
  assert.match(await page.locator(".s-offer").last().innerText(), /doesn't say when it saw/);
  await page.context().close();
}
{ // Settings count at once, and the results are asked for anew when the dialog closes.
  const page = await open("?q=kuwait+towers"), all = await titles(page), dialog = page.locator(".v-sheet"), part = (name) => dialog.getByRole("tab", { name }).click();
  const settings = async (name) => (await page.locator(".s-tools").getByRole("button", { name: "Search settings" }).click(), name && (await part(name)));
  const done = async () => (await Promise.all([page.waitForEvent("load"), dialog.getByRole("button", { name: "Done" }).click()]), await page.locator(".s-found").first().waitFor());
  await settings();
  await dialog.getByRole("radio", { name: "العربية" }).click();
  await until("the page turns", () => page.evaluate(() => document.documentElement.dir === "rtl" && document.documentElement.lang === "ar"));
  await dialog.getByRole("radio", { name: "English" }).click();
  await dialog.getByRole("switch", { name: "Open results in a new tab" }).click();
  // Arrow keys go through the sections.
  await dialog.getByRole("tab", { name: "Results" }).focus();
  await page.keyboard.press("ArrowDown");
  assert.equal(await dialog.getByRole("tab", { selected: true }).innerText(), "Your sites");

  const add = dialog.getByRole("textbox", { name: "Add a site" });
  await add.fill("no site");
  await page.keyboard.press("Enter");
  await dialog.getByText("Write a site, like example.org.").waitFor();
  await add.fill("https://www.architecture.example/archive?x=1");
  await page.keyboard.press("Enter");
  await dialog.getByRole("combobox", { name: "architecture.example" }).click();
  await page.getByRole("option", { name: "Hidden" }).click();
  await done();
  assert.equal(await page.locator(".s-found").first().locator("h2 a").getAttribute("target"), "_blank");
  assert.ok(all.some((t) => t.startsWith("A water tower")) && !(await titles(page)).some((t) => t.startsWith("A water tower")));
  await page.getByText("1 result from a site you hid was left out.").waitFor();
  await settings("Your sites");
  await dialog.getByRole("button", { name: "Forget all" }).click();
  await dialog.getByText("No site stands higher").waitFor();
  await page.locator(".v-toast").getByRole("button", { name: "Undo" }).click();
  assert.equal(await dialog.getByRole("combobox", { name: "architecture.example" }).innerText(), "Hidden");
  await dialog.getByRole("button", { name: "Forget all" }).click();

  // A lens: wrong lines are named, its real effect is shown before it is kept, and it does just that.
  await part("Lenses");
  await dialog.getByRole("button", { name: "New lens" }).click();
  const text = dialog.getByRole("textbox", { name: "Rules, one in a line" });
  await text.fill("! name: Old pictures\nhigher old-photos.example 9\nnever architecture.example\nhigher");
  await dialog.getByRole("button", { name: "Line 4" }).click();
  assert.equal(await text.evaluate((e) => e.value.slice(e.selectionStart, e.selectionEnd)), "higher");
  assert.equal(await dialog.getByRole("button", { name: "Keep this lens" }).isDisabled(), true);
  await text.fill("! name: Old pictures\nhigher old-photos.example 9\nnever architecture.example\n");
  const moves = dialog.locator(".s-moves > ol").last().locator("li");
  await until("the effect is there", async () => /higher old-photos/.test(await moves.first().innerText()));
  assert.match(await moves.last().innerText(), /A water tower[^]*Left out/);
  const shown = (await moves.locator("b").allInnerTexts()).slice(0, -1);
  // Closing by accident loses nothing.
  await Promise.all([page.waitForEvent("load"), page.keyboard.press("Escape")]);
  await page.locator(".s-found").first().waitFor();
  await settings("Lenses");
  assert.match(await text.inputValue(), /higher old-photos/);
  await dialog.getByRole("button", { name: "Keep this lens" }).click();
  await page.locator(".v-toast", { hasText: "Old pictures is kept" }).getByRole("button", { name: "Use now" }).click();
  await page.waitForURL(/lens=/);
  await page.locator(".s-found").first().waitFor();
  assert.deepEqual((await titles(page)).slice(0, shown.length), shown);

  // In and out again gives the same bytes.
  await settings("Lenses");
  const given = "! name: From a file\r\n! author: Somebody\n$boost=2,site=old-photos.example\n";
  await dialog.locator("input[type=file]").setInputFiles({ name: "x.goggle", mimeType: "text/plain", buffer: Buffer.from(given) });
  await dialog.getByRole("button", { name: "Keep this lens" }).click();
  const [file] = await Promise.all([page.waitForEvent("download"), (async () => {
    await dialog.getByRole("button", { name: "More: From a file" }).click();
    await page.getByRole("menuitem", { name: "Save it as a file" }).click();
  })()]);
  assert.equal(file.suggestedFilename(), "From a file.goggle");
  assert.equal(await readFile(await file.path(), "utf8"), given);

  // Shortcuts: found by name or site, and one's own.
  await part("Shortcuts");
  await dialog.getByPlaceholder("Find a shortcut or a site").fill("wikipedia");
  await until("only that one", async () => (await dialog.locator(".s-bangs > li").count()) === 1);
  await dialog.getByPlaceholder("Find a shortcut or a site").fill("");
  await dialog.getByRole("button", { name: "A shortcut of your own" }).click();
  await dialog.getByRole("textbox", { name: "Name" }).fill("!lib");
  await dialog.getByRole("textbox", { name: "Address" }).fill("http://library.example/?q=%s");
  assert.equal(await dialog.getByRole("button", { name: "Keep this shortcut" }).isDisabled(), true);
  await dialog.getByRole("textbox", { name: "Address" }).fill("https://library.example/?q=%s");
  await dialog.getByRole("button", { name: "Keep this shortcut" }).click();
  await until("it stands first", async () => /^!lib\s+library\.example/.test(await dialog.locator(".s-bangs > li").first().innerText()));
  await dialog.getByRole("button", { name: "Remove: !lib" }).click();
  await page.locator(".v-toast", { hasText: "!lib is removed" }).getByRole("button", { name: "Undo" }).click();
  await until("it is back", async () => (await dialog.getByText("!lib", { exact: true }).count()) === 1);

  // Sources: what each gets to see, and its switch.
  await part("Sources");
  assert.match(await dialog.locator(".s-one").first().innerText(), /VANTA's index[^]*Nothing leaves this computer[^]*Always on/);
  assert.equal(await dialog.getByRole("switch", { name: "A web search service" }).isDisabled(), true);
  await dialog.getByRole("switch", { name: "Sample Atlas" }).click();
  await done();
  assert.ok(!(await page.locator(".s-heard").innerText()).includes("Sample Atlas"));
  await page.goto(`${PAGE}?q=towers&state=managed`);
  await settings();
  await dialog.getByText("Set by whoever manages this computer").first().waitFor();
  await page.context().close();
}
{ // Arabic: the whole page turns, each piece of text keeps its own direction, and nothing sticks out at any width.
  const page = await open(`?q=${encodeURIComponent("أبراج الكويت")}`);
  assert.deepEqual(await page.evaluate(() => [document.documentElement.dir, document.documentElement.lang]), ["rtl", "ar"]);
  const from = await page.locator(".s-from").first().boundingBox(), title = await page.locator(".s-found h2").first().boundingBox();
  assert.ok(from.x > title.x, "the sites stand on the right");
  assert.equal(await page.locator(".s-found h2", { hasText: "Sample Encyclopedia" }).evaluate((e) => getComputedStyle(e).direction), "ltr");
  for (const width of [400, 620, 760, 900, 1180, 1920, 3840]) {
    for (const query of ["?q=أبراج الكويت", "?q=kuwait towers"]) {
      await page.setViewportSize({ width, height: 900 });
      await page.goto(`${PAGE}${query}`);
      await page.locator(".s-found").first().waitFor();
      assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), `${query} is too wide at ${width}`);
    }
  }
  await page.context().close();
}
await done("search");
