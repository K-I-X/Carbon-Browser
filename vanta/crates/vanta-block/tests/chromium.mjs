// What the rules do in a real Chromium, with the program's first set of lists. Nothing leaves the computer: every address is answered here.
//   cargo build --release -p vanta-block --example stand_in
//   node crates/vanta-block/tests/chromium.mjs <target>/release/examples/stand_in [part of a name]
import assert from "node:assert/strict";
import { execSync, spawn } from "node:child_process";
import { createInterface } from "node:readline";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const { chromium } = require(require.resolve("playwright", { paths: [execSync("npm root -g").toString().trim()] }));
const [, , stand, only = ""] = process.argv;
const program = spawn(stand, { stdio: ["pipe", "pipe", "inherit"] });
const answers = createInterface({ input: program.stdout })[Symbol.asyncIterator]();
let queue = Promise.resolve(), last;
const say = (what) => (queue = queue.then(async () => {
  program.stdin.write(JSON.stringify(what) + "\n");
  return JSON.parse((await answers.next()).value);
}));
const browser = await chromium.launch();

/** A tab as the program makes it. `site(url, request)` answers what isn't blocked: a string of HTML, an object for JSON, or null for 404. */
async function tab(site, { own = "", off = [], blocking = true } = {}) {
  await last?.unrouteAll({ behavior: "ignoreErrors" });
  await last?.context().close();
  const { watch } = await say({ do: "new", own, off });
  const context = await browser.newContext({ serviceWorkers: "block" });
  const page = (last = await context.newPage());
  const reached = [], errors = [], ids = new Map();
  page.on("pageerror", (e) => errors.push(String(e)));
  const cdp = await context.newCDPSession(page);
  await cdp.send("Page.enable");
  // Stands in for `chrome.webview`, whose messages come from the program.
  await page.exposeBinding("__post", async ({ frame }, look) => {
    const answer = await say({ do: "answer", page: page.url(), frame: frame.url(), look });
    if (answer) await frame.evaluate((data) => window.chrome.webview.hear(data), answer).catch(() => {});
  });
  const add = (source) => cdp.send("Page.addScriptToEvaluateOnNewDocument", { source });
  await add(`(() => { const post = window.__post, hear = []; window.chrome ??= {};
    window.chrome.webview = { postMessage: (m) => void post?.(m), addEventListener: (_, f) => hear.push(f), hear: (data) => hear.forEach((f) => f({ data })) }; })()`);
  const before = async (pageUrl, frame) => {
    for (const step of await say({ do: "before", page: pageUrl, frame })) {
      if (step.take) await cdp.send("Page.removeScriptToEvaluateOnNewDocument", { identifier: ids.get(step.take) });
      else ids.set(step.put, (await add(step.script)).identifier);
    }
  };
  if (blocking) {
    await add(watch);
    await before("", "");
  }
  // An address VANTA opens itself does wait.
  const goto = page.goto.bind(page);
  page.goto = async (url) => {
    if (blocking) await before(url, "");
    return goto(url);
  };
  await page.route("**/*", async (route) => {
    const request = route.request(), url = request.url(), kind = request.resourceType();
    const inside = request.isNavigationRequest() ? (request.frame() === page.mainFrame() ? "" : url) : request.frame().url();
    const top = kind === "document" && !inside ? url : page.url();
    if (blocking) {
      // Nothing waits for this, as in WebView2: a link may open before the scripts of its site are there.
      if (kind === "document") before(top, inside).catch(() => {});
      const said = await say({ do: "ask", url, page: top, frame: inside, kind });
      if (said.body) return route.fulfill({ contentType: said.mime, body: Buffer.from(said.body), headers: { "access-control-allow-origin": "*" } });
      if (said.block !== undefined) return route.fulfill({ status: 403, body: "" });
    }
    reached.push(url);
    const body = site(url, request);
    if (body === null) return route.fulfill({ status: 404, body: "" });
    if (typeof body === "string") return route.fulfill({ contentType: url.endsWith(".js") ? "text/javascript" : "text/html", body });
    return route.fulfill({ contentType: body.type ?? "application/json", body: body.type ? body.body : JSON.stringify(body), headers: body.headers ?? {} });
  });
  return { page, reached, errors };
}
const shown = (page, selector) => page.locator(selector).isVisible();
const html = (body, head = "") => `<!doctype html><html><head>${head}</head><body>${body}</body></html>`;
const PIXEL = { type: "image/gif", body: Buffer.from("R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7", "base64") };

// A made-up video page. Its player's data has ads in the places where YouTube's has them.
const player = () => ({
  videoDetails: { videoId: "abc", title: "A film" }, streamingData: { formats: [1] },
  adPlacements: [{ adPlacementRenderer: { config: {}, renderer: { ad: 1 } } }], adSlots: [{ adSlotRenderer: { ad: 1 } }], playerAds: [{ ad: 1 }], adBreakHeartbeatParams: "Q0FB",
});
const video = (url) => {
  if (/\/player\?/.test(url)) return player();
  if (/\/get_watch\?/.test(url)) return [{ playerResponse: player() }, {}];
  return html(`<div id="sticker-layer">ad</div><div id="player">film</div><script>
    const ads = (o) => ["adPlacements", "adSlots"].filter((k) => o?.[k] !== undefined);
    const ask = { method: "POST", body: "{}" }, at = "/youtubei/v1/player?prettyPrint=false";
    const xhr = () => new Promise((done) => { const x = new XMLHttpRequest(); x.open("POST", at); x.onload = () => done(ads(JSON.parse(x.responseText))); x.send("{}"); });
    (async () => {
      const found = { first: ads(window.ytInitialPlayerResponse), title: ytInitialPlayerResponse.videoDetails.title };
      found.fetch = ads(JSON.parse(await (await fetch(at, ask)).text()));
      found.request = ads(JSON.parse(await (await fetch(new Request(at, ask))).text()));
      found.json = ads(await (await fetch(at, ask)).json());
      found.xhr = await xhr();
      found.watch = ads(JSON.parse(await (await fetch("/youtubei/v1/get_watch?prettyPrint=false", ask)).text())[0].playerResponse);
      const empty = document.body.appendChild(document.createElement("iframe"));
      found.emptyFrame = ads(empty.contentWindow.JSON.parse(await (await empty.contentWindow.fetch(at, ask)).text()));
      found.playing = (await (await fetch(at, ask)).json()).streamingData.formats.length;
      window.found = found;
    })().catch((e) => { window.found = { error: String(e) }; });
  </script>`, `<script>var ytInitialPlayerResponse = ${JSON.stringify(player())};</script>`);
};
const READ = ["first", "fetch", "request", "xhr", "emptyFrame"];
const found = (where) => where.waitForFunction(() => window.found, null, { timeout: 10000 }).then(() => where.evaluate(() => window.found));

const tests = {
  async "a video page like YouTube's has its ads without the blocker"() {
    const { page } = await tab(video, { blocking: false });
    await page.goto("https://www.youtube.com/watch?v=abc");
    const data = await found(page);
    for (const key of [...READ, "json", "watch"]) assert.deepEqual(data[key], ["adPlacements", "adSlots"], key);
  },
  async "and none with it, on a typed address, a link, a reload and back"() {
    const { page, errors } = await tab((url) => (url.includes("youtube") ? video(url) : html('<a href="https://www.youtube.com/watch?v=abc">film</a>')));
    const clean = async (how) => {
      const data = await found(page);
      assert.equal(data.error, undefined, how);
      for (const key of [...READ, "json"]) assert.deepEqual(data[key], [], `${how}: ${key}`);
      // uBlock Origin itself takes only these out of this answer in Chromium. If this fails, its lists have got better.
      assert.deepEqual(data.watch, ["adPlacements"]);
      assert.deepEqual([data.title, data.playing], ["A film", 1], how);
      await page.locator("#sticker-layer").waitFor({ state: "hidden", timeout: 2000 });
      assert.equal(await shown(page, "#player"), true, how);
    };
    await page.goto("https://www.youtube.com/watch?v=abc");
    await clean("typed");
    await page.reload();
    await clean("reload");
    await page.goto("https://blog.test/");
    assert.equal(await page.evaluate(() => JSON.parse('{"adPlacements":1}').adPlacements), 1, "other sites keep their own data");
    await page.click("a");
    await clean("link");
    await page.goto("https://blog.test/");
    await page.goBack();
    await clean("back");
    assert.deepEqual(errors, []);
  },
  async "nor on the phone's page, the music page and in a film inside another page"() {
    for (const host of ["m.youtube.com", "music.youtube.com"]) {
      const { page } = await tab(video);
      await page.goto(`https://${host}/watch?v=abc`);
      const data = await found(page);
      for (const key of READ) assert.deepEqual(data[key], [], `${host}: ${key}`);
    }
    for (const host of ["www.youtube.com", "www.youtube-nocookie.com"]) {
      const { page } = await tab((url) => (url.includes("youtube") ? video(url) : html(`<iframe src="https://${host}/embed/abc"></iframe>`)));
      await page.goto("https://blog.test/");
      await page.waitForFunction(() => document.querySelector("iframe"));
      const frame = page.frames().find((f) => f.url().includes(host));
      const data = await found(frame);
      for (const key of READ) assert.deepEqual(data[key], [], `in a frame, ${host}: ${key}`);
    }
  },
  async "a site that was switched off gets everything"() {
    const { page } = await tab(video, { off: ["youtube.com"] });
    await page.goto("https://www.youtube.com/watch?v=abc");
    assert.deepEqual((await found(page)).first, ["adPlacements", "adSlots"]);
    assert.equal(await shown(page, "#sticker-layer"), true);
  },
  async "boxes are hidden: at once, later, in frames, on strict sites, and not where only the general rules are off"() {
    const own = "##.made-up-ad\n##div[data-made-up]\nvideo.test##.own-ad\n@@||video.test^$generichide\nnews.test#@#.made-up-ad";
    const boxes = '<div class="made-up-ad">1</div><div data-made-up>2</div><div class="own-ad">3</div><p>text</p>';
    const strict = { type: "text/html", body: html(boxes), headers: { "content-security-policy": "default-src 'none'; style-src 'self'" } };
    const { page, errors } = await tab((url) => (url.includes("strict") ? strict : html(boxes + (url.includes("outer") ? '<iframe src="https://inner.test/"></iframe>' : ""))), { own });
    const see = async (where) => [await shown(where, ".made-up-ad"), await shown(where, "[data-made-up]"), await shown(where, ".own-ad"), await shown(where, "p")];
    for (const [url, wanted] of [["https://blog.test/", [false, false, true, true]], ["https://strict.test/", [false, false, true, true]], ["https://video.test/", [true, true, false, true]], ["https://news.test/", [true, false, true, true]]]) {
      await page.goto(url);
      await page.waitForTimeout(300);
      assert.deepEqual(await see(page), wanted, url);
    }
    await page.goto("https://outer.test/");
    await page.waitForTimeout(300);
    assert.deepEqual(await see(page.frames()[1]), [false, false, true, true]);
    // Later, by a change of class, and when the page sets its own sheets.
    await page.evaluate(() => {
      document.adoptedStyleSheets = [];
      document.body.insertAdjacentHTML("beforeend", '<section><div class="later"><div class="made-up-ad">4</div></div></section>');
    });
    await page.waitForTimeout(300);
    assert.equal(await shown(page, ".later .made-up-ad"), false);
    assert.deepEqual(errors, []);
  },
  async "boxes are found by their text, and posts that only use the word stay"() {
    const own = "feed.test##article:has(span:has-text(/^Sponsored$/))\nfeed.test##.item:not(:has-text(good)):has(> em, > u:has-text(\"Ad, by\"))\nfeed.test##nav:has(h5:has-text(Ad)) > a\nfeed.test##.tag:has-text(Ad):upward(section)\nfeed.test##.lock:remove-class(lock)\nfeed.test##.gone:remove()\n" +
      "feed.test##.badge:matches-css(position: fixed)\nfeed.test##b:matches-attr(\"/^data-[a-z]{3}$/\"=\"/ad/\") + i\nfeed.test##:xpath(//h4[contains(text(),\"Promoted\")]/..)\nfeed.test##.tall:style(height: 5px !important)";
    const post = (id, label) => `<article id="${id}"><span>${label}</span><p>We were sponsored once. Sponsored</p></article>`;
    const { page, errors } = await tab(() => html(`${post("ad", "Sponsored")}${post("post", "Anna")}<section id="s"><div class="tag">Ad</div></section><div class="lock" id="l">x</div><div class="gone">x</div>
      <div class="badge" id="b1" style="position:fixed">x</div><div class="badge" id="b2">y</div><b data-abc="ad">x</b><i id="i1">x</i><b data-abcd="ad">x</b><i id="i2">x</i><div id="x"><h4>Promoted</h4></div><div class="tall" id="t">x</div>
      <div class="item" id="n1"><u>Ad, by</u></div><div class="item" id="n2"><u>Ad, by</u> good</div><div class="item" id="n3"><u>by</u></div><nav><h5>Ad</h5><a id="n4">x</a></nav><nav><h5>Go</h5><a id="n5">x</a></nav>`), { own });
    await page.goto("https://feed.test/");
    await page.waitForTimeout(400);
    const seen = {};
    for (const id of ["ad", "post", "s", "b1", "b2", "i1", "i2", "x", "n1", "n2", "n3", "n4", "n5"]) seen[id] = await shown(page, `#${id}`);
    assert.deepEqual(seen, { ad: false, post: true, s: false, b1: false, b2: true, i1: false, i2: true, x: false, n1: false, n2: true, n3: true, n4: false, n5: true });
    assert.deepEqual([await page.locator(".lock").count(), await page.locator(".gone").count(), (await page.locator("#t").boundingBox()).height], [0, 0, 5]);
    await page.evaluate((later) => document.body.insertAdjacentHTML("beforeend", later), post("later", "Sponsored"));
    await page.waitForTimeout(400);
    assert.equal(await shown(page, "#later"), false);
    assert.deepEqual(errors, []);
  },
  async "a form whose fields are named like the parts of an element stops nothing"() {
    const own = "##.made-up-ad\nform.test##.buy:has-text(Ad)";
    const body = `<form class="search"><input name="classList"><input name="id"><input name="style"><input name="getAttribute"></form>
      <form class="buy" id="buy">Ad<input name="style"></form><div class="made-up-ad">1</div><p>text</p>`;
    const { page, errors } = await tab(() => html(body), { own });
    await page.goto("https://form.test/");
    await page.waitForTimeout(400);
    assert.deepEqual([await shown(page, ".made-up-ad"), await shown(page, ".buy"), await shown(page, "p")], [false, false, true]);
    assert.deepEqual(errors, []);
  },
  async "a box or picture that the page uses again for something else comes back"() {
    const own = "list.test##.post:has-text(Sponsored)\nlist.test##.card:matches-css(display: flex)";
    const { page } = await tab((url) => (url.endsWith("/photo.gif") ? PIXEL : html(`<div class="post" id="a" style="display:block">Sponsored</div><div class="post" id="b">Sponsored</div>
      <div class="card" style="display:flex">card</div><img id="slot" src="https://pagead2.googlesyndication.com/pagead/x.gif" width="300" height="250">`)), { own });
    await page.goto("https://list.test/");
    await page.waitForTimeout(400);
    const see = async () => [await shown(page, "#a"), await shown(page, "#b"), await shown(page, ".card"), await shown(page, "#slot")];
    assert.deepEqual(await see(), [false, false, false, false]);
    await page.evaluate(() => {
      a.textContent = "A friend";
      b.textContent = "Still Sponsored";
      slot.src = "/photo.gif";
    });
    await page.waitForTimeout(500);
    assert.deepEqual(await see(), [true, false, false, true]);
    assert.equal(await page.evaluate(() => a.style.cssText), "display: block;");
  },
  async "a page's own styles don't win, also when it sets them later or writes itself anew"() {
    const own = "##.made-up-ad\nvideo.test##.own-ad\n@@||video.test^$generichide";
    const { page } = await tab((url) => html(`<main id="main"><div class="${url.includes("video") ? "own-ad" : "made-up-ad"}">1</div><p>text</p></main>`,
      "<style>#main div[class] { display: block !important }</style>"), { own });
    for (const [host, box] of [["blog.test", ".made-up-ad"], ["video.test", ".own-ad"]]) {
      await page.goto(`https://${host}/`);
      await page.waitForTimeout(400);
      assert.deepEqual([await shown(page, box), await shown(page, "p")], [false, true], host);
      await page.evaluate(() => {
        document.adoptedStyleSheets = [new CSSStyleSheet()];
        document.body.append(document.createElement("hr"));
      });
      await page.waitForTimeout(300);
      assert.equal(await shown(page, box), false, `${host}, later`);
    }
    await page.goto("https://blog.test/");
    await page.evaluate(() => {
      const frame = document.body.appendChild(document.createElement("iframe"));
      for (const where of [frame.contentDocument, document]) {
        where.open();
        where.write('<div class="made-up-ad">1</div><p>text</p><iframe></iframe>');
        where.close();
      }
    });
    await page.waitForTimeout(400);
    for (const frame of page.frames().slice(0, 1)) assert.deepEqual([await shown(frame, ".made-up-ad"), await shown(frame, "p")], [false, true], "written anew");
  },
  async "a page sees nothing new in its window"() {
    const names = () => Object.getOwnPropertyNames(window).filter((n) => !["chrome", "__post", "one", "nobody"].includes(n)).sort();
    const seen = [];
    for (const blocking of [false, true]) {
      const { page } = await tab(() => html('<div class="made-up-ad">1</div>'), { blocking, own: "##.made-up-ad\nblog.test##+js(set, one, 1)\nblog.test##+js(aopr, nobody)" });
      await page.goto("https://blog.test/");
      await page.waitForTimeout(200);
      seen.push(await page.evaluate(names));
    }
    assert.deepEqual(seen[1], seen[0]);
  },
  async "blocked addresses are never reached, stand-ins keep the page whole, and holes close"() {
    const { page, reached } = await tab((url) => {
      if (url.endsWith("/photo.gif")) return PIXEL;
      if (url.includes("blog.test")) return html(`<img id="photo" src="/photo.gif" width="50" height="50"><img id="adimg" src="https://pagead2.googlesyndication.com/pagead/x.gif" width="300" height="250">
        <iframe id="ad" src="https://googleads.g.doubleclick.net/pagead/ads?x" width="300" height="250"></iframe><iframe id="ok" src="https://film.test/"></iframe>
        <script src="https://www.google-analytics.com/analytics.js"></script>
        <script>window.left = 0; ga("create", "x"); ga("send", "event", { hitCallback: () => window.left = 1 });</script>`);
      return html("film");
    });
    await page.goto("https://blog.test/");
    await page.waitForTimeout(500);
    assert.deepEqual(reached.filter((u) => !/^https:\/\/(blog|film)\.test\//.test(u)), []);
    assert.equal(await page.evaluate(() => window.left), 1, "the page's own code after the tracker ran");
    assert.deepEqual([await shown(page, "#photo"), await shown(page, "#adimg"), await shown(page, "#ad"), await shown(page, "#ok")], [true, false, false, true]);
    const count = await say({ do: "count" });
    assert.equal(count.ads + count.trackers, 3);
  },
  async "what it costs a page"() {
    const list = Array.from({ length: 5000 }, (_, i) => `<div class="row r${i}" id="i${i}"><span class="a${i % 50}">x</span></div>`).join("");
    const frames = '<iframe src="https://inside.test/"></iframe>'.repeat(20);
    for (const [name, body] of [["10,000 elements with 5,000 names", list], ["20 small frames of another site", frames], ["one line of text", "text"]]) {
      const times = {};
      for (const blocking of [false, true]) {
        const { page } = await tab((url) => html(url.includes("inside") ? "text" : body), { blocking });
        const cdp = await page.context().newCDPSession(page);
        await cdp.send("Performance.enable");
        const all = [];
        for (let n = 0; n < 15; n++) {
          await page.goto("about:blank");
          const busy = async () => (await cdp.send("Performance.getMetrics")).metrics.find((m) => m.name === "TaskDuration").value;
          const before = await busy();
          await page.goto(`https://site.test/${n}`);
          await page.waitForTimeout(300);
          all.push((await busy()) - before);
        }
        times[blocking ? "with" : "without"] = Math.round(all.sort((a, b) => a - b)[7] * 1000);
      }
      console.log(`    ${name}: ${times.without} ms of work without, ${times.with} ms with`);
    }
  },
};

let failed = 0;
for (const [name, test] of Object.entries(tests).filter(([name]) => name.includes(only))) {
  try {
    await test();
    console.log("ok  ", name);
  } catch (error) {
    failed++;
    console.log("FAIL", name, "\n", error.message);
  }
}
await browser.close();
program.stdin.end();
process.exit(failed ? 1 : 0);
