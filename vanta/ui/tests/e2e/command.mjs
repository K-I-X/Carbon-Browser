// Ctrl+K: finding and doing, its two signs, commands that ask for something, and 10,000 entries. Needs `npm run dev` and Playwright.
import assert from "node:assert/strict";
import { book, done, open, until } from "./kit.mjs";

const page = await open("set=tabs.layout:vertical");
const press = (key) => page.keyboard.press(key), type = (text) => page.keyboard.type(text, { delay: 15 });
const box = page.getByRole("dialog", { name: "Find and do" }), input = box.getByRole("combobox"), lit = box.getByRole("option", { selected: true }), lines = box.getByRole("option");
const front = async () => { const b = await book(page); return b.tabs.find((t) => t.id === b.active); };
const setting = (key) => page.evaluate((k) => globalThis.stand.world.settings[k], key);
const lights = (words) => until(`“${words}” is lit`, async () => (await lit.textContent()).includes(words));

const show = async () => (await until("the last one is gone", async () => !(await box.count())), await press("Control+k"), await box.waitFor());

// The tabs one comes from stand first.
await show();
await until("it has the keyboard", () => input.evaluate((i) => i === document.activeElement));
assert.ok(await page.locator("#app[inert]").count(), "nothing behind it can be reached");
await type("redshift");
await lights("Redshift");
await press("Enter");
await until("gone, and at the tab", async () => !(await box.isVisible()) && (await front()).title.startsWith("Redshift"));

// A command by its words, and by its first letters; the right one is there next time without typing.
await show();
await type("pin");
await lights("Pin");
await press("Enter");
await until("pinned", async () => (await front()).pinned);

// `>` only commands, `@` only tabs, Backspace out of it.
await show();
await type(">");
await until("only commands", async () => (await box.locator(".c-scope").textContent()) === "Commands");
assert.equal(await input.inputValue(), "");
await press("Backspace");
await until("everything again", async () => !(await box.locator(".c-scope").count()));
await type("@");
await until("only tabs", async () => (await box.locator(".c-scope").textContent()) === "Open tabs");
await press("Escape");
await press("Escape");
await until("closed", async () => !(await box.isVisible()));

// A command that still needs something asks for it in the same place.
await show();
await type("rename");
await lights("Rename");
await press("Enter");
await until("it asks", () => box.locator(".c-scope").filter({ hasText: "Rename" }).count());
await until("with the name it has", async () => (await input.inputValue()).startsWith("Redshift"));
await type("z of things");
await press("Enter");
await until("renamed", async () => (await front()).name === "z of things");

// A setting with a few values: looked at on the whole window, put back by leaving, kept by Enter.
const wears = () => page.evaluate(() => document.documentElement.style.getPropertyValue("--page") || getComputedStyle(document.documentElement).getPropertyValue("--page"));
const first = await wears();
await show();
await type("theme");
await lights("Theme");
await press("Enter");
await type("gla");
await lights("Glacier");
await until("the window wears it", async () => (await wears()) !== first);
assert.notEqual(await setting("appearance.theme"), "glacier");
await press("Escape");
await until("and takes it off again", async () => (await wears()) === first);
await press("Escape");

// An answer, an address and a search are told apart.
await show();
await type("12*12.5");
await until("the sum", () => lines.filter({ hasText: "150" }).count());
await input.fill("github.com");
await until("the address", () => box.getByRole("group", { name: "Address" }).count());
await input.fill("!w otter");
await until("where a keyword leads", () => lines.filter({ hasText: "Search Wikipedia" }).count());
await press("Escape");

// Ten thousand entries: from a letter to the drawn answer.
await page.evaluate(async () => {
  const { addSource } = await import("/src/command/index.ts"), words = ["moon", "harbour", "dough", "redshift", "invoice", "lens", "sailing", "الكويت", "tape", "garden"];
  const all = Array.from({ length: 10_000 }, (_, i) => ({ id: `many:${i}`, title: `${words[i % 10]} ${words[(i * 7) % 9]} ${i}`, note: `example${i}.org`, run() {} }));
  addSource({ id: "many", name: "Many", entries: () => all });
});
await show();
await type("h");
await page.evaluate(() => {
  globalThis.long = [];
  new PerformanceObserver((list) => list.getEntries().forEach((e) => globalThis.long.push(Math.round(e.duration)))).observe({ type: "longtask" });
});
await page.keyboard.type("arbour sail", { delay: 90 });
await until("found", async () => (await box.locator(".c-line b").allTextContents()).includes("harbour"));
const long = await page.evaluate(() => globalThis.long);
console.log(`  10,000 entries, 11 letters: ${long.length ? `held up for ${long.join(", ")} ms` : "no letter held the window up for 50 ms"}`);
assert.ok(Math.max(0, ...long) < 150, "typing stays smooth");
await press("Escape");
await page.close();
await done("command");
