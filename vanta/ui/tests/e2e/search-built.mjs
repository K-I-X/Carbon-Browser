// The built results page, served the way `vanta-index serve --page` and the program serve it: first results inside the page, strict
// headers, the rest over http. Builds into a folder of its own. Needs Playwright only.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { extname, join } from "node:path";
import { browser, done, errors, until } from "./kit.mjs";
import { serveTiles } from "./tiles.mjs";

const dir = mkdtempSync(join(tmpdir(), "vanta-search-"));
execFileSync("npx", ["vite", "build", "--outDir", dir, "--logLevel", "error"], { stdio: "inherit" });
const all = readFileSync(join(dir, "search.html"), "utf8");
assert.match(all, /<script type="module" blocking="render"/);

const source = (id, name, own) => ({ id, name, own, kinds: ["web"], on: true, sees: "", credit: "", link: "", needs: null, holds: null, filters: [] });
const found = (url, title, snippet, source) => ({ url, shown: { before: "", host: url.startsWith("http") ? new URL(url).host : "odd.example", after: "" }, title: [{ text: title, hit: false }], snippet: [{ text: snippet, hit: false }], date: null, language: null, sources: [source], visited: false, moved: false, picture: null, length: null, place: null, offer: null });
const HOSTILE = `</script><img src=x onerror="document.title='taken'">`;
const results = (search, items, done) => ({ search, spelling: null, corrected: false, items, more: false, done, notes: [{ kind: "cut", what: "word", count: 0 }, { kind: "shown", what: "sample.example", count: 0 }, { kind: "of-a-later-version", what: "x", count: 1 }], answers: [], cards: [{ kind: "holidays", title: "Kuwait, 2027", source: "", url: "", at: null, gap: null, data: { facts: [["National Day", "2027-02-25"]] } }], about: null, groups: [], questions: [], related: [], personal: [], sources: [{ source: "own", ms: 8, count: 1, trouble: null }, { source: "far", ms: done ? 300 : null, count: done ? 1 : 0, trouble: null }] });
const own = [found("https://sample.example/a", HOSTILE, "Made up. ".repeat(20), "own"), found("javascript:document.title='taken'", "A link that isn't one", "", "own"), ...Array.from({ length: 8 }, (_, i) => found(`https://sample.example/${i}`, `Sample ${i}`, "Made up. ".repeat(20), "own"))];
const place = { ...found("https://sample.example/place", "A place", "", "own"), place: { latitude: 29.37, longitude: 47.98, address: "1 Sample Street", kind: "", phone: "", hours: "" } };
const heads = { "Content-Security-Policy": "default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self' data: blob:; connect-src 'self'; worker-src 'self'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'", "Referrer-Policy": "no-referrer", "X-Content-Type-Options": "nosniff" };
const KINDS = { ".js": "text/javascript", ".mjs": "text/javascript", ".css": "text/css", ".woff2": "font/woff2", ".svg": "image/svg+xml", ".html": "text/html; charset=utf-8" };
let stream, asked = [];
const server = createServer(async (req, res) => {
  const url = new URL(req.url, "http://localhost");
  const send = (kind, body) => (res.writeHead(200, { ...heads, "Content-Type": kind }), res.end(body));
  if (url.pathname === "/events") return (stream = res), res.writeHead(200, { ...heads, "Content-Type": "text/event-stream" }).flushHeaders();
  if (url.pathname === "/call") {
    let body = "";
    for await (const part of req) body += part;
    const { area, args } = JSON.parse(body);
    asked.push(args);
    assert.equal(area, "search");
    if (args.cmd === "run") setTimeout(() => stream?.write(`data: ${JSON.stringify({ ev: "search.results", data: results(args.search, [...own, found("https://far.example/", "From far away", "", "far")], true) })}\n\n`), 200);
    return send("application/json", JSON.stringify(args.cmd === "run" ? { ok: results(args.search, own, false) } : args.cmd === "hide" ? { err: "The list couldn't be written." } : { ok: null }));
  }
  if (url.pathname === "/") {
    const maps = url.searchParams.get("kind") === "maps";
    const search = { text: url.searchParams.get("q") ?? "", kind: maps ? "maps" : "web", page: 1, asTyped: false, language: null, region: null, from: null, to: null, safe: "moderate", near: null, lens: null, plain: false, filters: {} };
    const boot = { results: url.searchParams.has("empty") ? null : results(search, maps ? [place] : own, maps), sources: [source("vanta-map", "VANTA's map", true), source("own", "VANTA", true), source("far", "Far away", false)], settings: {}, fixed: [], space: "", spaces: [], engines: [], lenses: [] };
    return send("text/html; charset=utf-8", all.replace(">null</script>", () => `>${JSON.stringify(boot).replaceAll("<", "\\u003c")}</script>`));
  }
  try {
    send(KINDS[extname(url.pathname)] ?? "application/octet-stream", readFileSync(join(dir, url.pathname)));
  } catch {
    res.writeHead(404).end();
  }
});
await new Promise((ready) => server.listen(0, ready));
const at = `http://localhost:${server.address().port}/`;

const context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
const page = await context.newPage();
page.on("pageerror", (e) => errors.push(e.message));
// A refused style, picture or script is an error on the console.
page.on("console", (m) => m.type() === "error" && !/favicon/.test(m.location().url) && errors.push(m.text()));
await page.goto(`${at}?q=sample`);
// The line under the field is there only while something lies beneath it, and no note is an empty line.
const line = () => page.evaluate(() => getComputedStyle(document.querySelector(".s-head"), "::after").opacity);
await page.locator(".s-found").first().waitFor();
assert.equal(await line(), "0");
await page.evaluate(() => scrollTo(0, 200));
await until("the line", async () => (await line()) === "1");
await page.evaluate(() => scrollTo(0, 0));
// A card that nobody was asked for says so.
assert.match(await page.locator("[data-is=card]").innerText(), /Holidays\s+Kuwait, 2027\s+Worked out here\s+National Day\s+Thu, 25 Feb 2027/);
assert.deepEqual((await page.locator(".s-note").allInnerTexts()).map((t) => t.replace(/\p{Cf}/gu, "")), ["That is longer than a search can be, so everything from word on was left out.", "You hid sample.example. You asked for it here, so it is shown this once."]);
await until("the late answer came over http", async () => (await page.getByText("From far away").count()) === 1);
assert.equal(await page.locator(".s-found h2").first().innerText(), HOSTILE, "text from outside stays text");
assert.equal(await page.title(), "sample - VANTA Search");
assert.equal(await page.locator(".s-found h2 a", { hasText: "A link that isn't one" }).getAttribute("href"), null);
assert.equal(await page.locator(".s-page img").count(), 0);

// The program couldn't do it: the results are back and the reason is said.
await page.locator(".s-more").nth(2).click();
await page.getByRole("menuitem", { name: "Hide sample.example" }).click();
await page.getByText("The list couldn't be written.").waitFor();
assert.equal(await page.locator(".s-found").count(), 11);

// The map and its worker run under the same headers.
await serveTiles(context);
await page.goto(`${at}?q=sample&kind=maps`);
await page.locator(".s-mark-on").waitFor({ timeout: 10_000 });
await until("a worker of our own draws it", () => page.workers().length > 0, 10_000);
await page.waitForTimeout(1500);
assert.equal(await page.locator(".s-map").getAttribute("data-state"), "there");

// How soon the first results are on the screen, from files on this computer. The median of ten.
const times = [];
for (let i = 0; i < 10; i++) {
  await page.goto(`${at}?q=sample+${i}`);
  await page.waitForTimeout(150);
  times.push(await page.evaluate(() => ({ paint: performance.getEntriesByName("first-contentful-paint")[0].startTime, with: document.querySelectorAll(".s-found").length })));
}
const median = times.map((t) => t.paint).sort((a, b) => a - b)[5];
console.log(`first results on the screen after ${Math.round(median)} ms`);
assert.ok(median < 200, `the first frame took ${median} ms`);
server.closeAllConnections();
server.close();
rmSync(dir, { recursive: true });
await done("search-built");
