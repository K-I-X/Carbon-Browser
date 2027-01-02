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
await press("Delete");
await stands("Delete takes only the rest", "git", "");
await until("and Enter means what is left", () => page.locator("[role=option]").first().innerText().then((t) => /search/i.test(t)));
await press("Backspace");
await type("t", 0);
await press("Delete");
await page.waitForTimeout(150);
await stands("a completion that was still on its way stays away", "git", "");
await press("Control+a");
await type("gith");
await press("Backspace");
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
// The scale shows what the engine reports, and the star keeps a page where the new tab page shows it.
{
  const page = await open("set=appearance.newTab:productive"), scale = page.getByRole("progressbar", { name: "Loading the page" });
  assert.equal(await scale.count(), 0, "nothing is loading");
  await page.evaluate(() => {
    globalThis.said = [];
    new MutationObserver(() => {
      const words = document.querySelector(".a-bar .loading")?.getAttribute("aria-valuetext");
      if (words && words !== globalThis.said.at(-1)) globalThis.said.push(words);
    }).observe(document.querySelector(".a-bar"), { subtree: true, childList: true, attributes: true });
  });
  await page.keyboard.press("Control+r");
  const all = ["Waiting for the site", "The page is arriving", "Readable, still loading", "Loaded"];
  await until("every moment, in order", async () => (await page.evaluate(() => globalThis.said)).slice(-4).join() === all.join());
  await until("it leaves when the page is there", async () => !(await scale.count()));
  const star = page.getByRole("button", { name: "Bookmark this page" }), gone = page.getByRole("button", { name: "Take the bookmark away" });
  await star.click();
  await until("starred", () => gone.count());
  await gone.click();
  await until("taken away", () => star.count());
  await page.getByRole("button", { name: "Undo" }).click();
  await until("and back", () => gone.count());
  await page.keyboard.press("Control+t");
  const kept = page.getByRole("navigation", { name: "Favourites" }).getByRole("button", { name: /^Ten days/ });
  await until("it stands on the new tab page", () => kept.count());
  await kept.click({ button: "right" });
  await page.getByRole("menuitem", { name: "Take the star away" }).click();
  await until("and goes from there", async () => !(await kept.count()));
  await page.getByRole("navigation", { name: "Favourites" }).getByRole("button", { name: /^OpenStreetMap/ }).click();
  await until("a click goes there", () => page.evaluate(async () => (await import("/src/state/store.ts")).activeTab.value.url.includes("openstreetmap")));
  await page.close();
}

await done("address");
