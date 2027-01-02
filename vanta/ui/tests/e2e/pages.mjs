// VANTA's own pages: the settings, the new tab page with what can be changed on it, and the first start. Needs `npm run dev`
// and Playwright.
import assert from "node:assert/strict";
import { done, open, until } from "./kit.mjs";

const setting = (page, key) => page.evaluate((k) => globalThis.stand.world.settings[k], key);
const goes = (page, url) => page.evaluate(async (to) => {
  const { tabs } = await import("/src/state/store.ts"), { call } = await import("/src/bridge.ts");
  await call("tabs", { cmd: "navigate", tab: tabs.value.active, url: to });
}, url);
const wears = (page) => page.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue("--page"));

// ---- The settings
let page = await open("set=tabs.layout:vertical");
await page.keyboard.press("Control+,");
const title = (words) => until(`the page “${words}”`, () => page.locator(".s-title", { hasText: words }).count());
await title("General");
await page.getByRole("button", { name: "Appearance", exact: true }).click();
await title("Appearance");

// A theme is tried by pointing, put back by leaving, kept by a click, taken back with Undo.
const before = await wears(page), glacier = page.getByRole("radio", { name: /Glacier/ });
await glacier.hover();
await until("pointing tries it on the whole window", async () => (await wears(page)) !== before);
assert.notEqual(await setting(page, "appearance.theme"), "glacier");
await page.mouse.move(5, 5);
await until("leaving puts it back", async () => (await wears(page)) === before);
await glacier.click();
await until("a click keeps it", async () => (await setting(page, "appearance.theme")) === "glacier");
await page.mouse.move(5, 5);
await page.waitForTimeout(400);
assert.notEqual(await wears(page), before);
await page.locator(".o-main").focus();
await page.keyboard.press("Control+z");
await until("Ctrl+Z takes it back", async () => (await setting(page, "appearance.theme")) === "obsidian" && (await wears(page)) === before);
// By keyboard the same.
await page.getByRole("radio", { name: /Obsidian/ }).focus();
await page.keyboard.press("ArrowRight");
await until("arrows try the next one", async () => (await wears(page)) !== before);
assert.equal(await setting(page, "appearance.theme"), "obsidian");
await page.keyboard.press("Escape");
await until("Escape puts it back", async () => (await wears(page)) === before);

// The computer takes the graphics away: the small pictures show their still ones, in the theme worn now, and live again after.
await page.evaluate(() => {
  const get = OffscreenCanvas.prototype.getContext;
  OffscreenCanvas.prototype.getContext = function (kind, ...more) {
    const made = get.call(this, kind, ...more);
    if (kind === "webgl2") globalThis.small = made.getExtension("WEBGL_lose_context");
    return made;
  };
});
await goes(page, "vanta://settings/tabs");
await goes(page, "vanta://settings/appearance");
const painted = () => page.locator("canvas.w-live").evaluateAll((all) => all.filter((c) => c.width && c.getContext("2d").getImageData(c.width >> 1, c.height >> 1, 1, 1).data[3]).length);
const live = await until("small pictures of every wallpaper", async () => (await painted()) > 3 && painted(), 15_000);
await page.evaluate(() => globalThis.small.loseContext());
await page.evaluate(async () => (await import("/src/bridge.ts")).call("settings", { cmd: "set", key: "appearance.theme", value: "glacier" }));
await until("the still ones", async () => (await painted()) === 0);
await page.evaluate(() => globalThis.small.restoreContext());
await page.evaluate(async () => (await import("/src/bridge.ts")).call("settings", { cmd: "set", key: "appearance.theme", value: "obsidian" }));
await until("and live ones again", async () => (await painted()) === live, 15_000);

// Found by another word; the page link leads to where it stands.
await page.keyboard.press("/");
await page.keyboard.type("hotkey");
await until("other words find it", () => page.locator(".s-row", { hasText: "Keyboard shortcuts" }).count());
await page.getByRole("button", { name: "Keyboard", exact: true }).last().click();
await title("Keyboard");

// A shortcut that is taken asks before it takes it away.
const row = page.locator(".s-key", { hasText: "Duplicate" });
await page.getByRole("searchbox", { name: "Find a command or a shortcut" }).or(page.getByRole("textbox", { name: "Find a command or a shortcut" })).fill("duplicate");
await until("only what fits", async () => (await page.locator(".s-key").count()) === 1);
await row.locator(".v-shortcut").first().click();
await page.keyboard.press("Control+Shift+T");
await until("it says who has it", () => row.getByRole("alert").filter({ hasText: "Reopen" }).count());
await row.getByRole("button", { name: "Use it here instead" }).click();
await until("taken over", async () => (await row.locator(".v-shortcut").first().textContent()).includes("Shift") && !(await row.getByRole("alert").count()));
await row.getByRole("button", { name: /^Reset/ }).click();
await until("and given back", async () => !(await row.locator(".v-shortcut").first().textContent()).includes("Shift"));

// A link to one setting shows that one.
await goes(page, "vanta://settings/tabs/sleepAfter");
await until("it is pointed out", () => page.locator("[data-lit]").count());

// Resetting asks first.
await goes(page, "vanta://settings/tabs");
await page.evaluate(async () => (await import("/src/bridge.ts")).call("settings", { cmd: "set", key: "tabs.sleep", value: false }));
await page.getByRole("button", { name: "Reset this page" }).click();
await until("it says what", () => page.getByRole("dialog", { name: /Reset Tabs/ }).count());
await page.getByRole("dialog").getByRole("button", { name: "Reset", exact: true }).click();
await until("reset", async () => (await setting(page, "tabs.sleep")) !== false);

// Pages that don't exist say so.
await goes(page, "vanta://nothing");
await until("no such page", () => page.getByText("There is no such page").count());
await page.close();

// ---- The new tab page
page = await open("set=tabs.layout:vertical,appearance.newTab:productive");
await page.keyboard.press("Control+t");
const widgets = page.locator(".n-widget"), order = () => widgets.evaluateAll((all) => all.map((w) => w.dataset.id));
await until("its widgets", async () => (await order()).join() === "closed,spaces");
// Moved by keyboard, from the widget's own menu.
await widgets.first().click({ button: "right" });
await page.getByRole("menuitem", { name: "Move" }).click();
await page.keyboard.press("ArrowRight");
await page.keyboard.press("Enter");
await until("moved", async () => (await order()).join() === "spaces,closed");
assert.deepEqual(await setting(page, "appearance.widgets"), ["spaces small", "closed wide"]);
// Another size, and away with one; Undo brings it back.
await widgets.last().click({ button: "right" });
await page.getByRole("menuitemradio", { name: "Small" }).click();
await until("smaller", async () => (await setting(page, "appearance.widgets"))[1] === "closed small");
await widgets.last().click({ button: "right" });
await page.getByRole("menuitem", { name: "Take away" }).click();
await until("gone", async () => (await order()).join() === "spaces");
await page.getByRole("button", { name: "Undo" }).last().click();
await until("back", async () => (await order()).length === 2);

// What was typed is still there after looking at another tab.
await page.getByRole("combobox", { name: /Search or type an address/ }).or(page.locator(".n-field input")).first().fill("half a thought");
await page.keyboard.press("Control+Tab");
await page.waitForTimeout(300);
await page.keyboard.press("Control+Shift+Tab");
await until("what was typed stays", async () => (await page.locator(".n-field input").last().inputValue()) === "half a thought" && (await page.locator(".n-field input").last().isVisible()));
await page.locator(".n-field input").last().fill("");

// Changing the page: looked at by pointing, kept by a click, Escape closes and gives the keyboard back.
const change = page.getByRole("button", { name: "Change this page" });
await change.click();
const panel = page.getByRole("dialog", { name: "Change this page" }), dress = await wears(page);
await page.waitForTimeout(500);
assert.equal(await wears(page), dress, "opening the panel under the mouse tries nothing");
await panel.getByRole("radio", { name: "This page" }).click();
await panel.getByRole("radio", { name: /^Minimal/ }).hover();
await until("tried", async () => !(await widgets.count()));
await page.mouse.move(700, 30);
await until("put back", async () => (await widgets.count()) === 2);
await panel.getByRole("radio", { name: "Layout", exact: true }).click();
const sideWide = () => page.locator(".t-side").evaluate((e) => e.getBoundingClientRect().width);
await panel.getByRole("radio", { name: /^Narrow/ }).hover();
await until("only the icons, as long as it is pointed at", async () => (await sideWide()) < 80);
await page.mouse.move(700, 30);
await until("and wide again", async () => (await sideWide()) > 200);
await panel.getByRole("radio", { name: /^Narrow/ }).click();
await page.mouse.move(700, 30);
await until("kept", async () => (await sideWide()) < 80 && (await panel.getByRole("radio", { name: /^Narrow/ }).getAttribute("aria-checked")) === "true");
await page.getByRole("button", { name: "Undo" }).last().click();
await until("and taken back", async () => (await sideWide()) > 200 && (await panel.getByRole("radio", { name: /^Sidebar/ }).getAttribute("aria-checked")) === "true");
await panel.getByRole("radio", { name: /^Along the top/ }).hover();
await until("the whole window tries it", () => page.locator(".t-strip").count());
await panel.getByRole("radio", { name: /^Along the top/ }).click();
await until("kept", async () => (await setting(page, "tabs.layout")) === "horizontal");
await panel.getByRole("radio", { name: "Wallpaper", exact: true }).click();
await panel.getByRole("radio", { name: /^Aurora/ }).click();
await until("another wallpaper", async () => (await setting(page, "appearance.wallpaper")) === "aurora");
await page.keyboard.press("Escape");
await until("closed", async () => !(await panel.count()));
await until("the keyboard is where it was", () => change.evaluate((b) => b === document.activeElement));
// From Ctrl+K too, wherever one is.
await page.evaluate(async () => (await import("/src/command/index.ts")).run("tabs.previous"));
await page.evaluate(async () => (await import("/src/command/index.ts")).run("newtab.change"));
await until("open again, on a new tab", () => panel.count());
await page.close();

// ---- The first start: after the film, by keyboard alone, and each step a saved choice
page = await open("first&set=tabs.layout:vertical");
const sheet = page.getByRole("dialog"), heading = (words) => until(words, () => sheet.getByRole("heading", { name: words }).isVisible(), 15_000);
await heading("Welcome to VANTA");
await until("the keyboard is on Begin", () => page.evaluate(() => document.activeElement?.textContent === "Begin"), 15_000);
await page.keyboard.press("Enter");
await heading("Where do you want your tabs?");
await sheet.getByRole("radio", { name: /^Along the top/ }).click();
await until("saved at once", async () => (await setting(page, "tabs.layout")) === "horizontal");
await sheet.getByRole("button", { name: "Next" }).click();
await heading("Which metal?");
await sheet.getByRole("radio", { name: /^Royal/ }).click();
await until("saved too", async () => (await setting(page, "appearance.theme")) === "royal");
for (const next of ["What lies behind a new tab?", "What do you want to search with?", "That's all"]) {
  await sheet.getByRole("button", { name: "Next" }).click();
  await heading(next);
}
await sheet.getByRole("button", { name: "Start browsing" }).click();
await until("and the window is free", async () => !(await sheet.count()));
await page.close();

await done("pages");
