// The address bar and the new tab page's field as a person uses them: completion, keys, the mouse, an input method.
// Needs `npm run dev` and Playwright.
import assert from "node:assert/strict";
import { book, done, open, row, until } from "./kit.mjs";

const page = await open("set=tabs.layout:vertical", { permissions: ["clipboard-read", "clipboard-write"] });
const field = page.locator("[aria-label=Address]"), press = (key) => page.keyboard.press(key), type = (text, delay = 40) => page.keyboard.type(text, { delay });
/** Takes back what was typed, then gives the keyboard to the page. */
const leave = async () => (await press("Escape"), await press("Escape"), await page.waitForTimeout(80));
/** What stands in the field and what of it is selected. */
const now = () => field.evaluate((i) => [i.value, i.value.slice(i.selectionStart, i.selectionEnd)]);
const stands = (what, value, selected) => until(what, async () => JSON.stringify(await now()) === JSON.stringify([value, selected]) || now().then((n) => assert.fail(JSON.stringify(n))));
const front = async () => { const b = await book(page); return b.tabs.find((t) => t.id === b.active); };
const real = "https://meridian.press/features/ten-days-on-an-empty-patch-of-sky";

// Taking hold of it.
await press("Control+l");
await stands("Ctrl+L takes the whole address", real, real);
await press("Control+c");
assert.equal(await page.evaluate(() => navigator.clipboard.readText()), real);
await press("Escape");
await until("Escape gives the keyboard back", () => field.evaluate((i) => i !== document.activeElement));
await field.click();
await stands("the first click takes it all", real, real);
await field.click({ position: { x: 60, y: 14 } });
await stands("the second sets the cursor", real, "");

// Completion never fights.
await press("Control+l");
await type("g");
await stands("the rest stands selected", "github.com", "ithub.com");
await type("it", 120);
await stands("typing on takes over its letters", "github.com", "hub.com");
await press("Backspace");
await page.waitForTimeout(150);
await stands("deleting isn't undone", "git", "");
await press("Backspace");
await page.waitForTimeout(150);
await stands("nor is the next", "gi", "");
await type("x");
await page.waitForTimeout(150);
await stands("what fits nothing stays as typed", "gix", "");
await press("Escape");
await stands("the first Escape brings the address back", real, real);

// An input method: nothing may touch the field while it composes.

const cdp = await page.context().newCDPSession(page);
await cdp.send("Input.imeSetComposition", { text: "ك", selectionStart: 1, selectionEnd: 1 });
await cdp.send("Input.imeSetComposition", { text: "كو", selectionStart: 2, selectionEnd: 2 });
await page.waitForTimeout(200);
assert.equal((await now())[0], "كو");
await cdp.send("Input.insertText", { text: "كويت" });
await page.waitForTimeout(150);
assert.equal((await now())[0], "كويت");
assert.equal(await field.evaluate((i) => getComputedStyle(i).direction), "rtl");
await press("Escape");

// Where the keys go.
await press("Control+l");
await type("github.com/rust");
await press("Enter");
await until("Enter goes there", async () => (await front()).url.startsWith("https://github.com/rust"));
await press("Control+l");
await type("example");
await press("Control+Enter");
await until("Ctrl+Enter makes it a .com", async () => (await front()).url.startsWith("https://www.example.com"));
let count = (await book(page)).tabs.length;
await press("Control+l");
await type("two words");
await press("Alt+Enter");
await until("Alt+Enter opens a tab", async () => (await book(page)).tabs.length === count + 1 && (await front()).url.includes("two%20words"));

// The list: open tabs are switched to, and everything says where it comes from.
await press("Control+l");
await type("redshift");
const lines = page.getByRole("option"), lit = page.getByRole("option", { selected: true });
await until("the open tab is found", () => lines.filter({ hasText: "Open tab" }).count());
while (!(await lit.textContent()).includes("Open tab")) await press("ArrowDown");
assert.equal(await field.getAttribute("aria-activedescendant"), await lit.getAttribute("id"));
await press("Enter");
await until("it goes to that tab", async () => (await front()).title.startsWith("Redshift"));

// Keywords say where they lead before anything goes there.
await press("Control+l");
await type("!w");
await until("the keyword is explained", async () => (await lit.textContent()).includes("Search Wikipedia"));
await press("Enter");
await stands("it waits for the words", "!w ", "");
await type("otter");
await until("and says it again", async () => /otter.*Search Wikipedia/.test(await lit.textContent()));
await press("Enter");
await until("then it goes", async () => (await front()).url.startsWith("https://en.wikipedia.org/"));

// A sum is worked out here and copied, never sent.
await press("Control+l");
await type("12*12.5");
await lines.filter({ hasText: "150" }).click();
await until("copied", () => page.evaluate(async () => (await navigator.clipboard.readText()) === "150"));
await leave();

// What was typed waits in its tab.
await press("Control+l");
await type("half an idea");
const home = (await front()).title;
await row(page, "Long night mix").click();
await until("another tab shows its own address", async () => !(await now())[0].includes("idea"));
await row(page, home).click();
await stands("the words are still there", "half an idea", "");
await press("Control+l");
await leave();

// What the connection is.
const lock = page.locator(".a-lock");
await lock.click();
await until("it explains the connection", () => page.getByText("says nothing about who runs the site").count());
await press("Escape");
await until("and gives the keyboard back", () => lock.evaluate((l) => l === document.activeElement));

// The new tab page's field is the same one, larger.
await press("Control+t");
await until("a new tab is for typing", () => page.locator(".n-field input").evaluate((i) => i === document.activeElement));
await type("news");
await until("its glass opens", async () => (await page.locator(".n-glass").boundingBox()).height > 150);
await press("Enter");
await until("and it goes", async () => (await front()).url === "https://news.ycombinator.com/");
await page.close();
await done("address");
