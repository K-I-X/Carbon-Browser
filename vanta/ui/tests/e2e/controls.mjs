// Every control by keyboard and mouse, in the gallery. Needs `npm run dev` and Playwright.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const { chromium } = createRequire(import.meta.url)("playwright");

const base = process.env.URL_UI ?? "http://localhost:5300/", errors = [];
const browser = await chromium.launch();
async function open(query = "only=live", wish = {}) {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, ...wish });
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("console", (m) => m.type() === "error" && !m.text().includes("404") && errors.push(m.text()));
  // Nobody else's saved file may reload the page in the middle.
  await page.routeWebSocket(/./, () => {});
  await page.addInitScript(() => {
    const stringify = JSON.stringify;
    JSON.stringify = (value, ...rest) => { if (value?.panes) window.report = value; return stringify(value, ...rest); };
  });
  await page.goto(`${base}gallery.html?${query}`);
  await page.waitForSelector(".g");
  return page;
}
const page = await open();
const key = (name) => page.getByRole("button", { name, exact: true });
const focused = () => page.evaluate(() => document.activeElement?.ariaLabel || document.activeElement?.querySelector?.(".cut")?.textContent || document.activeElement?.textContent);
const press = async (...keys) => { for (const k of keys) await page.keyboard.press(k); };
const wait = (n = 250) => page.waitForTimeout(n);
const report = () => page.evaluate(() => window.report);
const takes = (modal) => page.waitForFunction((m) => window.report?.modal === m, modal, { timeout: 2000 });
const gone = (selector) => page.waitForFunction((s) => !document.querySelector(s), selector);

// --- menu, by keyboard ---
await key("Menu").focus();
await press("Enter");
assert.equal(await focused(), "New tab", "the first line has the keyboard");
await takes(true); // a menu takes the mouse from the page
assert.equal(await key("Menu").getAttribute("aria-expanded"), "true");
await press("ArrowUp");
assert.equal(await focused(), "Clear everything", "up from the first is the last");
await press("h");
assert.equal(await focused(), "History");
await press("ArrowDown", "ArrowDown");
assert.equal(await focused(), "Extensions", "what is switched off is passed over");
await press("ArrowRight");
assert.equal(await focused(), "Reader", "right opens the submenu");
await press("ArrowDown", "ArrowRight");
assert.equal(await focused(), "Deep");
await press("ArrowLeft");
assert.equal(await focused(), "More", "left goes back to its line");
await press("Escape");
assert.equal(await focused(), "Extensions");
await press("ArrowDown");
assert.equal(await focused(), "Smaller", "a line with buttons");
await press("ArrowRight", "Enter");
assert.ok(await page.getByText("120%").isVisible(), "its buttons work and the menu stays");
await press("ArrowDown");
assert.equal(await focused(), "Find on page", "and are one line for up and down");
await press("Escape");
assert.equal(await focused(), "Menu", "the keyboard goes back");
await gone(".v-menu");
await takes(false);

// --- menu, by mouse ---
const target = page.getByRole("button", { name: "Right-click here" });
await target.click({ button: "right", position: { x: 300, y: 20 } });
const line = (name) => page.getByRole("menuitem", { name });
await press("ArrowDown");
assert.equal(await focused(), "New tab", "opened by mouse, the arrows work too");
await line("Extensions").hover();
await line("Reader").waitFor();
assert.equal(await focused(), "Extensions", "a submenu opened by pointing doesn't take the keyboard");
// Diagonally to the last line of the submenu, across the lines below.
const from = await line("Extensions").boundingBox(), to = await line("More").boundingBox();
await page.mouse.move(from.x + 150, from.y + 13);
await page.mouse.move(to.x + 10, to.y + 13, { steps: 12 });
assert.ok(await line("Reader").isVisible(), "it stays open on the way there");
await line("New tab").hover();
await wait(450);
assert.equal(await line("Reader").count(), 0, "and closes when the mouse goes elsewhere");
await page.mouse.click(1300, 700);
await gone(".v-menu");
// In the corner it turns to where there is room.
await page.evaluate(() => { const at = document.querySelector(".g-target"); at.style.cssText = "position:fixed;right:0;bottom:0;width:90px"; });
await target.click({ button: "right", position: { x: 85, y: 75 } });
await wait();
const box = await page.locator(".v-menu").boundingBox();
assert.ok(box.x >= 6 && box.x + box.width <= 1440 - 4 && box.y >= 6 && box.y + box.height <= 900, "inside the window");
await press("Escape");
assert.equal(await focused(), "Right-click here");
// Closed while it is still opening, it turns round where it is.
await key("Menu").focus();
await page.evaluate(() => { window.poses = []; const look = () => { const m = document.querySelector(".v-menu"); if (m) window.poses.push([parseFloat(m.style.scale || 1), parseFloat(m.style.opacity || 1)]); requestAnimationFrame(look); }; look(); });
await press("Enter", "Escape");
await gone(".v-menu");
const poses = await page.evaluate(() => window.poses);
assert.ok(poses.every(([scale], i) => !i || Math.abs(scale - poses[i - 1][0]) < 0.03), `no jump: ${JSON.stringify(poses)}`);
// Pressing its button again closes it and doesn't open it anew.
await key("Menu").click();
await wait();
await key("Menu").click();
await gone(".v-menu");

// --- dialog ---
await key("Dialog").focus();
await press("Enter");
assert.equal(await focused(), "Name");
assert.ok(await page.evaluate(() => document.getElementById("app").inert), "behind it nothing can be reached");
for (const name of ["Folder", "Rename", "Cancel", "Name"]) {
  await press("Tab");
  assert.equal(await focused(), name, "Tab stays in the dialog");
}
await press("Shift+Tab", "Shift+Tab", "Shift+Tab", "Enter");
assert.equal(await page.locator(".v-menu [role=option]").count(), 3, "a select works in a dialog");
await press("Escape");
assert.equal(await focused(), "Folder", "Escape closes only what is on top");
await page.mouse.click(20, 20);
assert.equal(await page.getByRole("dialog").count(), 1, "a click beside it doesn't throw the answer away");
await press("Escape");
await gone(".v-dialog");
assert.equal(await focused(), "Dialog");
assert.ok(!(await page.evaluate(() => document.getElementById("app").inert)));

// --- a question whose answer can't be undone ---
await key("Menu").focus();
await press("Enter", "ArrowUp", "Enter");
await page.getByRole("dialog", { name: "Clear all history?" }).waitFor();
assert.equal(await focused(), "Cancel", "the harmless answer has the keyboard");
await press("Escape");
await page.getByText('{"yes":false,"remember":false}').waitFor();
await key("Dismiss").click();

// --- toasts ---
await gone(".v-toast");
await wait(50);
const over = (await report()).over.length;
for (let i = 0; i < 2; i++) await key("Toast").click();
await key("Error").click();
await wait();
assert.equal(await page.locator(".v-toast").count(), 2, "the same message twice is one toast");
assert.ok((await report()).over.length > over, "the mouse can reach it over a page");
assert.equal(await page.getByRole("alert").count(), 1);
await page.locator(".v-toast").first().hover();
await wait(9600);
assert.equal(await page.locator(".v-toast").count(), 2, "they wait while the mouse is on them");
await key("Undo").click();
await page.getByText("They are back").waitFor();
await page.mouse.move(600, 860);
await wait(5600);
assert.equal(await page.getByText("They are back").count(), 0, "and leave by themselves");

// Thrown out with the hand, or not far enough and it comes back.
await key("Dismiss").click();
await gone(".v-toast");
await key("Toast").click();
await wait(400);
const thrown = page.locator(".v-toast"), at = await thrown.boundingBox();
const throwBy = async (by) => { await page.mouse.move(at.x + 60, at.y + 8); await page.mouse.down(); await page.mouse.move(at.x + 60 + by, at.y + 8, { steps: 4 }); await wait(120); await page.mouse.up(); await wait(450); };
await throwBy(30);
assert.ok(Math.abs((await thrown.boundingBox()).x - at.x) < 1, "it swings back");
await throwBy(160);
assert.equal(await thrown.count(), 0, "gone");

// --- tooltip ---
await page.mouse.move(700, 860);
await key("Reload").hover();
await wait(200);
assert.equal(await page.locator(".v-tip").count(), 0, "not at once");
await page.locator(".v-tip").waitFor();
assert.equal(await page.locator(".v-tip").innerText(), "ReloadCtrl R");
await key("Back").hover();
await wait(160);
assert.match(await page.locator(".v-tip").innerText(), /Back/, "the next one at once");
await page.mouse.down();
assert.equal(await page.locator(".v-tip").count(), 0, "a press takes it away");
await page.mouse.up();
await page.mouse.move(700, 860);

// --- select, slider, choice, switch ---
const time = page.getByRole("combobox", { name: "Sleep tabs out of use" });
await time.focus();
await press("4", "5");
assert.match(await time.innerText(), /45 minutes/, "letters choose without opening");
await press("ArrowDown");
assert.equal(await focused(), "45 minutes", "it opens on what is chosen");
await press("End", "Enter");
assert.match(await time.innerText(), /200 minutes/);
const slider = page.getByRole("slider", { name: "See-through" });
const now = () => slider.getAttribute("aria-valuenow");
await slider.focus();
for (const [k, value] of [["ArrowRight", "36"], ["PageUp", "46"], ["Home", "0"], ["ArrowLeft", "0"], ["End", "100"], ["PageDown", "90"]]) {
  await press(k);
  assert.equal(await now(), value, k);
}
assert.equal(await slider.getAttribute("aria-valuetext"), "90%");
const track = await slider.boundingBox();
await page.mouse.move(track.x + 20, track.y + 20);
await page.mouse.down();
await page.mouse.move(track.x + track.width / 2, track.y + 200);
assert.equal(await now(), "50", "it follows the mouse, also off the scale");
await page.mouse.up();
await page.getByRole("radio", { name: "Full" }).focus();
await press("ArrowRight", "ArrowRight");
await page.waitForFunction(() => document.documentElement.dataset.life === "off", null, { timeout: 2000 });
await press("Home");
await page.getByRole("switch", { name: "Follow the site's colour" }).focus();
await press("Space");
assert.equal(await page.getByRole("switch", { name: "Follow the site's colour" }).getAttribute("aria-checked"), "false");

// --- shortcut, field ---
const shortcut = page.getByRole("button", { name: /^New tab/ });
await shortcut.focus();
await press("Enter", "Control+Shift+K");
assert.match(await shortcut.innerText(), /Ctrl Shift K/);
const home = page.getByRole("textbox", { name: "Home page" });
await home.fill("nowhere");
await press("Enter");
assert.equal(await home.getAttribute("aria-invalid"), "true");
assert.ok(await page.getByText("An address has a dot").isVisible());

// --- the long list ---
const list = page.getByRole("listbox", { name: "History" });
await list.scrollIntoViewIfNeeded();
assert.ok((await page.getByRole("option").count()) < 40, "only what is seen exists");
await list.focus();
await press("End");
const active = () => page.evaluate(() => document.getElementById(document.activeElement.getAttribute("aria-activedescendant"))?.textContent);
assert.match(await active(), /^4999\./);
await press("Home");
assert.match(await active(), /^1\./, "a heading can't be picked");
await press("1", "2", "0", "0");
await press("PageDown", "Enter");
assert.ok(await page.locator(".v-toast").count());

// --- looks ---
assert.equal(await page.evaluate(() => document.querySelectorAll("img:not([alt])").length), 0);
for (const [query, wish] of [["only=live&accessibility.contrast=more", {}], ["only=live", { forcedColors: "active" }], ["only=live&theme=glacier", { deviceScaleFactor: 2 }], ["only=states&accessibility.motion=less", {}], ["only=live", { viewport: { width: 480, height: 600 } }]]) {
  const other = await open(query, wish);
  assert.ok(await other.evaluate(() => document.querySelector(".g").scrollWidth <= innerWidth), `nothing sticks out: ${query}`);
  if (wish.viewport) {
    await other.getByRole("button", { name: "Menu", exact: true }).click();
    await other.getByRole("menuitem", { name: "Extensions" }).click();
    await other.waitForTimeout(250);
    for (const b of await other.locator(".v-menu").all()) {
      const r = await b.boundingBox();
      assert.ok(r.x >= 0 && r.x + r.width <= 480 && r.y >= 0 && r.y + r.height <= 600, "menus fit a small window");
    }
  }
  await other.close();
}

// --- no flash at the start: the first frame that shows anything is in the chosen theme ---
const start = await browser.newPage();
await start.addInitScript(() => {
  window.seen = [];
  const look = () => { if (document.querySelector("#app > *")) window.seen.push(getComputedStyle(document.documentElement).getPropertyValue("--bg").trim()); if (window.seen.length < 30) requestAnimationFrame(look); };
  requestAnimationFrame(look);
});
await start.goto(`${base}gallery.html?only=states&theme=glacier`);
await start.waitForFunction(() => window.seen.length >= 30);
assert.equal(new Set(await start.evaluate(() => window.seen)).size, 1, `one theme from the first frame: ${await start.evaluate(() => window.seen)}`);

assert.deepEqual(errors, []);
await browser.close();
console.log("controls: ok");
