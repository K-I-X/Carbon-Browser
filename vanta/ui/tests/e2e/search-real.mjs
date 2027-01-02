// The results page on the real engine: node tests/e2e/search-real.mjs http://localhost:8090/
// Start that first: vanta-index serve --page --ui dist --index <an index with programmers' documents>.
import assert from "node:assert/strict";
import { browser, done, errors, until } from "./kit.mjs";

const at = process.argv[2] ?? "http://localhost:8090/", context = await browser.newContext({ viewport: { width: 1440, height: 900 } }), page = await context.newPage();
page.on("pageerror", (e) => errors.push(e.stack ?? e.message));
page.on("console", (m) => m.type() === "error" && !/Failed to load/.test(m.text()) && errors.push(m.text()));
await context.route(/^https:\/\//, (route) => route.fulfill({ contentType: "text/html", body: "<h1>Elsewhere</h1>" }));
const titles = () => page.locator("main .s-found h2").allInnerTexts(), hosts = () => page.locator("main .s-found .s-host").allInnerTexts();

await page.goto(`${at}?q=python+list`);
const first = await titles();
assert.equal(first.length, 10);
// Why: with the engine's own numbers, though the results came with the page.
await page.keyboard.press("j");
await page.keyboard.press("w");
await until("reasons", async () => (await page.locator(".s-reasons > li").count()) > 1);
const shares = await page.locator(".s-reasons > li > span:nth-child(2)").allInnerTexts();
assert.ok(shares.every((s) => /^-?\d+%$/.test(s)), shares.join());
await page.keyboard.press("Escape");
// And after coming back to them.
await page.locator("main .s-found h2 a").nth(1).click();
await page.locator("h1", { hasText: "Elsewhere" }).waitFor();
await page.goBack();
await until("the same results", async () => JSON.stringify(await titles()) === JSON.stringify(first));
await page.keyboard.press("w");
await until("reasons again", async () => (await page.locator(".s-reasons > li").count()) > 1);
await page.keyboard.press("Escape");

// A lens does what its preview said.
await page.locator(".s-tools button").last().click();
await page.getByRole("tab", { name: "Lenses" }).click();
await page.getByRole("button", { name: "New lens" }).click();
await page.locator(".s-text").fill("! name: No short notes\nnever github.com\nhigher git-scm.com 9\nhigher docs.python.org 5\n");
const moves = page.locator(".s-moves > ol").last().locator("li");
await until("a preview", async () => (await moves.count()) > 0);
const shown = await moves.evaluateAll((all) => all.filter((li) => li.dataset.how !== "out").map((li) => li.querySelector("b").textContent));
await page.screenshot({ path: process.env.SHOT ?? "/dev/null", type: "png" });
await page.getByRole("button", { name: "Keep this lens" }).click();
await page.locator(".v-toast").getByRole("button", { name: "Use now" }).click();
await page.waitForURL(/lens=/);
await page.locator(".s-found").first().waitFor();
assert.ok(!(await hosts()).includes("github.com"));
console.log("preview:", shown.slice(0, 5).join(" | "), "\nresults:", (await titles()).slice(0, 5).join(" | "));
const common = (await titles()).filter((t) => shown.includes(t));
assert.deepEqual(common, shown.filter((t) => common.includes(t)), "in the order of the preview");

// A hidden site is gone in the next search, until it is forgotten.
await page.goto(`${at}?q=python+list`);
await page.locator("main .s-found h2 a").first().focus();
const [site] = await hosts();
await page.keyboard.press("h");
await page.getByText(`${site} is hidden`).waitFor();
await page.goto(`${at}?q=python+list`);
await page.locator(".s-found").first().waitFor();
assert.ok(!(await hosts()).includes(site));
await page.locator(".s-tools button").last().click();
await page.getByRole("tab", { name: "Your sites" }).click();
await Promise.all([page.waitForEvent("load"), (async () => (await page.getByRole("button", { name: "Forget all" }).click(), await page.getByRole("button", { name: "Done" }).click()))()]);
await until("as it was", async () => JSON.stringify(await titles()) === JSON.stringify(first));

// Typing: suggestions from this computer.
await page.keyboard.press("/");
await page.keyboard.type(" comp");
await until("suggestions", async () => (await page.getByRole("option").count()) > 0);
await done("search-real");
