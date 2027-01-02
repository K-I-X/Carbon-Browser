// The Browser Tools beyond the library, in the real interface over the stand-in program: what each asks the program for,
// what it says when there is nothing, and that a program that can't do one never shows it.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { book, browser, done, open, report, until } from "./kit.mjs";

/** Nothing leaves this computer, and the computer has two voices that say nothing. */
const make = browser.newPage.bind(browser);
browser.newPage = async (wish) => {
  const page = await make({ permissions: ["clipboard-read", "clipboard-write"], ...wish });
  await page.route("https://vanta.ui/**", (r) => r.fulfill({ status: 404, body: "" }));
  await page.addInitScript(() => {
    const voice = (name, lang, localService = true) => ({ name, lang, localService, voiceURI: name, default: false });
    speechSynthesis.getVoices = () => [voice("Zira", "en-US"), voice("David", "en-US"), voice("Cloud", "en-US", false), voice("Naayf", "ar-SA")];
    globalThis.said = [];
    speechSynthesis.speak = (u) => void said.push(u);
    globalThis.SpeechSynthesisUtterance = class { constructor(text) { this.text = text; } };
    navigator.share = async (what) => void (globalThis.shared = what);
  });
  return page;
};
/** What was closed has faded out. */
const calm = (page) => until("no layer is open", async () => (await page.locator(".v-popover, .v-dialog, .v-menu").count()) === 0);
const tool = async (page, words) => {
  await calm(page);
  await page.keyboard.press("Alt+e");
  const menu = page.getByRole("dialog", { name: "Browser Tools" });
  await menu.getByLabel("Find a tool").fill(words);
  await until(words, async () => (await menu.locator("[aria-selected=true]").innerText()).toLowerCase().startsWith(words.toLowerCase()));
  await page.keyboard.press("Enter");
};
/** The last message to the program of this kind. */
const asked = (page, cmd) => page.evaluate((cmd) => stand.tools.findLast((c) => c.cmd === cmd), cmd);
const copied = (page) => page.evaluate(() => navigator.clipboard.readText());
const front = async (page) => { const b = await book(page); return b.tabs.find((t) => t.id === b.active); };
const goTo = async (page, url) => {
  const { id } = (await book(page)).tabs.find((t) => t.url.includes(url));
  await page.evaluate((id) => { stand.world.tabs.active = id; stand.tell("tabs.state", stand.world.tabs); }, id);
};

{ // a program that can do none of it
  const page = await open("plain");
  await page.keyboard.press("Alt+e");
  const names = await page.getByRole("dialog", { name: "Browser Tools" }).getByRole("option").allInnerTexts();
  for (const no of ["Reader", "screenshot", "PDF", "Picture in picture", "may do", "Task manager", "Extensions", "Read aloud"]) assert.ok(!names.some((n) => n.includes(no)), `${no} is drawn and does nothing`);
  for (const yes of ["Copy link", "QR code", "Translate", "Calculator", "What is playing"]) assert.ok(names.some((n) => n.includes(yes)), yes);
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: "Secure connection" }).click();
  assert.equal(await page.getByRole("group", { name: "What this site may do" }).count(), 0);
  await page.keyboard.press("Escape");
  // Nor is a shortcut offered for something nobody does.
  await page.keyboard.press("Control+Comma");
  await page.getByRole("button", { name: "Keyboard", exact: true }).click();
  await page.getByLabel("Find a command or a shortcut").fill("reader");
  await page.getByText("No command fits.").waitFor();
  await page.close();
}
{ // giving a page to somebody
  const page = await open(), url = (await front(page)).url;
  await tool(page, "Copy link");
  await until("the address", async () => (await copied(page)) === url);
  await tool(page, "Share");
  await until("Windows was asked", () => page.evaluate((url) => globalThis.shared?.url === url, url));
  await tool(page, "QR code");
  const code = page.getByRole("img", { name: `QR code for ${url}` });
  await code.waitFor();
  await page.getByRole("button", { name: "Copy as a picture" }).click();
  await until("a picture", () => page.evaluate(async () => (await navigator.clipboard.read())[0].types.includes("image/png")));
  await page.keyboard.press("Escape");
  // Nothing goes to Google before the person has read that it does.
  await tool(page, "Translate");
  const sheet = page.getByRole("dialog", { name: "Translate this page" }), before = (await book(page)).tabs.length;
  assert.match(await sheet.innerText(), /The address of this page goes to Google/);
  await page.keyboard.press("Enter");
  await until("Cancel waits", async () => !(await sheet.isVisible()));
  assert.equal((await book(page)).tabs.length, before);
  await tool(page, "Translate");
  await sheet.getByRole("combobox", { name: "Into" }).click();
  await page.getByRole("option", { name: "Arabic" }).click();
  await sheet.getByRole("button", { name: "Send it to Google" }).click();
  await until("a new tab", async () => (await front(page)).url === `https://translate.google.com/translate?sl=auto&tl=ar&u=${encodeURIComponent(url)}`);
  // None of it makes sense on VANTA's own pages.
  await page.keyboard.press("Control+h");
  await until("history", async () => (await front(page)).url === "vanta://history");
  await page.keyboard.press("Alt+e");
  for (const name of ["Copy link", "QR code", "Reader mode", "Save as PDF"]) assert.equal(await page.getByRole("option", { name }).getAttribute("aria-disabled"), "true", name);
  await page.close();
}
{ // pictures and PDF
  const page = await open(), { id } = await front(page);
  await calm(page);
  await page.keyboard.press("Control+Shift+x");
  await page.getByRole("button", { name: "The whole page" }).click();
  await page.getByText("Screenshot saved").waitFor();
  assert.deepEqual(await asked(page, "picture"), { cmd: "picture", tab: id, of: "whole", copy: false });
  await calm(page);
  await page.keyboard.press("Control+Shift+x");
  await page.getByRole("radio", { name: "Copy" }).click();
  await page.getByRole("button", { name: "A part of it…" }).click();
  const part = page.getByRole("application");
  await part.waitFor();
  const pane = (await report(page)).panes[0].rect, x = pane.x + 100, y = pane.y + 50;
  await until("the mouse reaches it, not the page", async () => (await report(page)).over.some((r) => r.w === pane.w && r.h === pane.h));
  await page.mouse.move(x + 200, y + 120);
  await page.mouse.down();
  await page.mouse.move(x, y, { steps: 4 });
  await page.mouse.up();
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("Control+Shift+ArrowDown");
  await page.getByRole("button", { name: "Copy this part" }).click();
  await page.getByText("Screenshot copied").waitFor();
  assert.deepEqual((await asked(page, "picture")).of, { part: { x: x + 10, y, w: 200, h: 121 } });
  assert.equal(await part.count(), 0);
  // Changed one's mind.
  await calm(page);
  await page.keyboard.press("Control+Shift+x");
  await page.getByRole("button", { name: "A part of it…" }).click();
  await part.waitFor();
  await page.keyboard.press("Escape");
  await until("gone", async () => (await part.count()) === 0);
  await tool(page, "Save as PDF");
  await page.getByText("Saved as PDF").waitFor();
  await page.keyboard.press("Control+j");
  await page.locator(".l-files").getByText("Ten days on an empty patch of sky.pdf").waitFor();
  await page.close();
}
{ // the calculator
  const page = await open();
  await tool(page, "Calculator");
  const field = page.getByLabel("Sum or units"), is = page.locator(".g-sum output");
  await page.keyboard.type("12 * 8");
  await until("96", async () => (await is.innerText()) === "96");
  await page.keyboard.press("Enter");
  await until("goes on with it", async () => (await field.inputValue()) === "96");
  await field.fill("12 apples");
  await until("no answer is made up", async () => /isn't a whole sum/.test(await is.innerText()));
  await page.getByRole("list", { name: "Worked out before" }).getByText("12 * 8").click();
  assert.equal(await field.inputValue(), "96");
  await page.close();
}
{ // permissions
  const page = await open();
  await page.getByRole("button", { name: "Secure connection" }).click();
  const may = page.getByRole("group", { name: "What this site may do" });
  await may.waitFor();
  assert.equal(await may.getByRole("combobox", { name: "Notifications" }).innerText(), "Block");
  assert.equal(await may.getByRole("combobox").count(), 4);
  await may.getByRole("button", { name: "Everything else" }).click();
  assert.equal(await may.getByRole("combobox").count(), 12);
  await may.getByRole("combobox", { name: "Camera" }).click();
  await page.getByRole("option", { name: "Block" }).click();
  await until("kept", async () => (await may.getByRole("combobox", { name: "Camera" }).innerText()) === "Block");
  assert.equal((await asked(page, "setPermission")).kind, "camera");
  await page.close();
}
{ // clearing what the engine keeps
  const page = await open();
  await page.keyboard.press("Control+Shift+Delete");
  const sheet = page.getByRole("dialog", { name: "Clear browsing data" });
  await sheet.getByRole("checkbox", { name: /^History/ }).click();
  await sheet.getByRole("checkbox", { name: /^Saved passwords/ }).click();
  assert.match(await sheet.innerText(), /Make sure you know them/);
  assert.match(await sheet.innerText(), /All of them, however old/, "the engine has no dates for what websites may do");
  await sheet.getByRole("button", { name: "Clear", exact: true }).click();
  await page.getByText("Cleared").waitFor();
  const { what, from } = await asked(page, "clear");
  assert.deepEqual(what, ["cookies", "cache", "passwords"]);
  assert.ok(Math.abs(Date.now() - 3_600_000 - from) < 60_000, "the last hour");
  await page.close();
}
{ // passwords and forms: two switches, and nothing that shows what the engine keeps
  const page = await open();
  await tool(page, "Passwords and forms");
  const save = page.getByRole("switch", { name: "Offer to save passwords" });
  await save.waitFor();
  assert.deepEqual([await save.getAttribute("aria-checked"), await page.getByRole("switch", { name: "Remember what you type into forms" }).getAttribute("aria-checked")], ["false", "true"]);
  await save.click();
  await until("the program keeps it", () => page.evaluate(() => stand.world.settings["privacy.passwords"] === true));
  await page.close();
}
{ // accessibility is a page of the settings
  const page = await open();
  await tool(page, "Accessibility");
  await until("its page", async () => (await front(page)).url.startsWith("vanta://settings/accessibility"));
  await page.getByRole("combobox", { name: "Movement" }).or(page.getByText("Movement", { exact: true })).first().waitFor();
  await page.close();
}
{ // reader, and the voice
  const page = await open();
  await page.keyboard.press("F9");
  const reader = page.locator(".r-page"), said = () => page.evaluate(() => said.length);
  await reader.waitFor();
  assert.equal(await reader.locator("h1").innerText(), "Ten days on an empty patch of sky");
  assert.equal(await reader.locator("[data-at]").count(), 6, "without the menu of the page and its title");
  const size = () => reader.locator("p[data-at]").first().evaluate((p) => parseFloat(getComputedStyle(p).fontSize)), was = await size();
  await reader.getByRole("button", { name: "Larger text" }).click();
  assert.ok((await size()) > was);
  await page.keyboard.press("Control+Shift+u");
  await until("it speaks", async () => (await said()) === 1);
  await page.evaluate(() => said[0].onend());
  await until("the next paragraph", async () => (await said()) === 2 && (await reader.locator("[data-now]").getAttribute("data-at")) === "1");
  assert.deepEqual(await page.evaluate(() => [said[1].voice.name, said[1].rate]), ["Zira", 1]);
  await reader.getByRole("combobox", { name: "Voice" }).click();
  assert.deepEqual(await page.getByRole("option").allInnerTexts(), ["Zira", "David"], "no voice that sends the words away, none of another language");
  await page.keyboard.press("Escape");
  await reader.getByRole("button", { name: "Pause" }).click();
  await reader.getByRole("button", { name: "Go on reading" }).waitFor();
  // Words are looked for in the page, so the reader makes way.
  await page.keyboard.press("F9");
  await until("left", async () => (await reader.count()) === 0);
  assert.equal(await page.evaluate(() => { said[1].onend(); return said.length; }), 2, "a voice that was stopped doesn't go on");
  // Another page in the same tab isn't this article.
  await page.keyboard.press("F9");
  await reader.waitFor();
  await page.keyboard.press("Control+l");
  await page.keyboard.type("flour.example/");
  await page.keyboard.press("Enter");
  await until("the other page", async () => (await reader.count()) === 0);
  await page.close();
}
{ // an Arabic page reads from the right and has an Arabic voice; a page without an article says so
  const page = await open(), { id } = await front(page);
  const fill = (html) => page.evaluate(([id, html]) => void (document.querySelector(`#pages > [data-tab="${id}"] .page`).innerHTML = html), [id, html]);
  await fill(`<div lang="ar" dir="rtl"><h1>ثعالب الماء</h1>${`<p>${"تنام ثعالب الماء على ظهورها وتمسك بعضها بأيدي بعض. ".repeat(6)}</p>`.repeat(3)}</div>`);
  await page.keyboard.press("Control+Shift+u");
  await until("it speaks", () => page.evaluate(() => said.length === 1));
  assert.equal(await page.evaluate(() => said[0].voice.name), "Naayf");
  assert.deepEqual(await page.locator(".r-words").evaluate((e) => [getComputedStyle(e).direction, e.lang, e.querySelector("h1").textContent]), ["rtl", "ar", "ثعالب الماء"]);
  assert.ok(await page.locator(".r-words .second bdi").last().evaluate((e) => { const at = (n) => { const r = new Range(); r.selectNodeContents(n); return r.getBoundingClientRect().x; }; return at(e.firstChild) < at(e.lastChild); }), "English words keep their order: 1 min, not min 1");
  await page.keyboard.press("Escape");
  await fill("<h1>Sign in</h1><input>");
  await page.keyboard.press("F9");
  await page.getByText("There is no article on this page.").waitFor();
  assert.equal(await page.locator(".r-page").count(), 0);
  await page.close();
}
{ // the shortcuts everybody knows, and the same commands in both menus and Ctrl+K
  const page = await open("few"), keys = await page.evaluate(async () => {
    const { command } = await import("/src/command/commands.ts");
    return Object.fromEntries(["tabs.new", "tabs.close", "tabs.reopen", "page.star", "history.open", "downloads.open", "page.find", "page.print", "bookmarks.bar", "tools.tasks", "page.devtools", "address.focus"].map((id) => [id, command(id)?.keys[0]]));
  });
  assert.deepEqual(Object.values(keys), ["Ctrl+T", "Ctrl+W", "Ctrl+Shift+T", "Ctrl+D", "Ctrl+H", "Ctrl+J", "Ctrl+F", "Ctrl+P", "Ctrl+Shift+B", "Shift+Escape", "F12", "Ctrl+L"]);
  await goTo(page, "wikipedia");
  await page.locator(".w-bar").getByText("en.wikipedia.org").first().waitFor();
  await page.keyboard.press("Control+l");
  await until("the whole address, selected", () => page.evaluate(() => { const e = document.activeElement; return e.value?.slice(e.selectionStart, e.selectionEnd) === "https://en.wikipedia.org/wiki/Vantablack"; }));
  await page.keyboard.press("Escape");
  // The keyboard goes back to the page a moment later. No hand is faster.
  await page.waitForTimeout(200);
  await page.keyboard.press("Control+k");
  await page.keyboard.type("screenshot");
  await page.getByText("Take a screenshot").first().waitFor();
  await page.close();
}
{ // what the reader's script makes of real pages: run as the program runs it
  const page = await browser.newPage(), script = await readFile(new URL("../../../crates/vanta-core/src/tools/article.js", import.meta.url), "utf8");
  const read = async (html) => (await page.setContent(html), page.evaluate(`(${script})(document)`));
  const text = "An otter sleeps on its back and holds on to another one, so that neither drifts away in the night. ".repeat(3);
  const news = await read(`<html lang=en><head><title>Otters | The Paper</title><meta name=author content="N. Salem"></head><body><nav><ul>${"<li><a href=#>A section of the paper with a long name</a></li>".repeat(30)}</ul></nav>
    <main><article><header><p>World</p><h1>Otters hold hands</h1></header><div><p>${text}</p><p style="display:none">${text} hidden</p><h2>At night</h2><ul><li>One</li><li>Two <b>bold</b></li></ul><blockquote><p>So they sleep.</p></blockquote><pre>let a = 1;\n  a += 1;</pre><p>${text}</p></div></article></main>
    <aside><p>${text} subscribe now</p></aside><footer><p>${text} footer</p></footer></body></html>`);
  assert.deepEqual([news.title, news.by, news.language, news.rightToLeft], ["Otters hold hands", "N. Salem", "en", false]);
  assert.deepEqual(news.blocks.map((b) => b.kind), ["text", "heading", "item", "item", "quote", "code", "text"]);
  assert.equal(news.blocks[5].text, "let a = 1;\n  a += 1;");
  assert.ok(!JSON.stringify(news).match(/hidden|subscribe|footer|section of the paper/));
  const arabic = await read(`<html lang=ar dir=rtl><body><h1>ثعالب الماء</h1><div>${"تنام ثعالب الماء على ظهورها وتمسك بعضها بأيدي بعض. ".repeat(6)}<br><br>${"ثم تستيقظ في الصباح وتبحث عن الطعام في البحر. ".repeat(6)}</div></body></html>`);
  assert.deepEqual([arabic.title, arabic.rightToLeft, arabic.language, arabic.blocks.length], ["ثعالب الماء", true, "ar", 2]);
  assert.equal(await read("<ul>" + "<li><a href=#>Only links here and nothing to read at all</a></li>".repeat(50) + "</ul>"), null);
  assert.equal(await read(""), null);
  // A page that tries to be more than it is.
  const huge = await read(`<main>${`<p>${"word ".repeat(6000)}</p>`.repeat(3)}${`<p>${text}</p>`.repeat(2500)}</main>`);
  assert.ok(huge.blocks.length <= 2000 && huge.blocks.every((b) => b.text.length <= 20_000));

  const media = await readFile(new URL("../../../crates/vanta-core/src/tools/media.js", import.meta.url), "utf8");
  await page.setContent("<title>A film</title>");
  assert.equal(await page.evaluate(`(${media})(null)`), null);
  const state = await page.evaluate(`(async () => {
    const wav = (seconds) => { const n = 8000 * seconds, b = new DataView(new ArrayBuffer(44 + n)), w = (at, t) => [...t].forEach((c, i) => b.setUint8(at + i, c.charCodeAt(0))); w(0, "RIFF"); b.setUint32(4, 36 + n, true); w(8, "WAVEfmt "); b.setUint32(16, 16, true); b.setUint16(20, 1, true); b.setUint16(22, 1, true); b.setUint32(24, 8000, true); b.setUint32(28, 8000, true); b.setUint16(32, 1, true); b.setUint16(34, 8, true); w(36, "data"); b.setUint32(40, n, true); return URL.createObjectURL(new Blob([b.buffer], { type: "audio/wav" })); };
    const a = new Audio(wav(20)); document.body.append(a); await new Promise((r) => (a.oncanplaythrough = r));
    const look = ${media}; look({ go: 12 }); await new Promise((r) => (a.onseeked = r)); return look("pause");
  })()`);
  // A signal of a second isn't music.
  assert.equal(await page.evaluate(`(async () => { const a = document.querySelector("audio"); Object.defineProperty(a, "duration", { value: 1.5 }); return (${media})(null); })()`), null);
  assert.deepEqual([state.title, state.playing, Math.round(state.at), Math.round(state.length), state.canPictureInPicture], ["A film", false, 12, 20, false]);
  await page.close();
}
{ // what is playing
  const page = await open();
  await tool(page, "What is playing");
  const box = page.getByRole("dialog", { name: "What is playing" });
  await box.getByText("Long night mix, side B").waitFor();
  await until("it goes on", async () => /12:3[5-9]/.test(await box.innerText()));
  await box.getByRole("button", { name: "Pause" }).click();
  await box.getByRole("button", { name: "Play" }).waitFor();
  await page.keyboard.press("Escape");
  await until("nobody is followed any more", async () => (await asked(page, "media")).tab === null);
  await tool(page, "Picture in picture");
  await page.getByText("There is no film on this page that can leave it.").waitFor();
  await goTo(page, "video.example");
  await tool(page, "Picture in picture");
  await until("asked for", async () => (await asked(page, "mediaDo"))?.what.pictureInPicture === true);
  await page.close();
}
{ // the task manager
  const page = await open();
  await page.keyboard.press("Shift+Escape");
  const rows = page.locator(".k-table tbody tr");
  await until("every process", async () => (await rows.count()) > 10);
  const sizes = async () => (await rows.locator("td:nth-child(2)").allInnerTexts()).map(parseFloat), now = await sizes();
  assert.deepEqual(now, [...now].sort((a, b) => b - a), "the largest first");
  assert.ok((await rows.locator("td:nth-child(3)").allInnerTexts()).every((t) => t === ""), "no processor figure before there is one");
  await until("measured twice", async () => /%/.test(await rows.first().locator("td:nth-child(3)").innerText()), 5000);
  const shared = rows.filter({ hasText: "3 tabs share it" }), vanta = rows.filter({ hasText: /^VANTA\d/ });
  assert.equal(await vanta.getByRole("button").count(), 0, "VANTA itself can't be ended here");
  await shared.getByRole("button").click();
  await page.getByRole("dialog").getByText(/“Inbox \(4\), This week, Night crew” stop/).waitFor();
  await page.getByRole("button", { name: "End it" }).click();
  await until("gone", async () => (await shared.count()) === 0);
  await page.close();
}
{ // extensions
  const page = await open();
  await tool(page, "Extensions");
  await page.getByRole("button", { name: "Add from a folder…" }).click();
  await page.getByText("Reading list, unpacked").first().waitFor();
  await page.getByRole("switch", { name: "Dark pages" }).click();
  await until("off", async () => (await page.getByRole("switch", { name: "Dark pages" }).getAttribute("aria-checked")) === "false");
  await page.locator(".k-list li", { hasText: "Dark pages" }).getByRole("button", { name: "Remove…" }).click();
  await page.getByRole("button", { name: "Remove it" }).click();
  await until("one left", async () => (await page.locator(".k-list li").count()) === 1);
  await page.close();
  const ghost = await open("ghost");
  await ghost.keyboard.press("Alt+e");
  assert.equal(await ghost.getByRole("option", { name: "Extensions" }).count(), 0, "the engine runs none there");
  await ghost.close();
}
{ // the menu of a page
  const page = await open(), menu = page.getByRole("menu", { name: "Page" }), ask = async (about) => (await calm(page), page.evaluate((about) => stand.menu(about), about));
  const names = async () => (await menu.getByRole("menuitem").allInnerTexts()).map((t) => t.split("\n")[0]);
  await ask({ link: "https://flour.example/" });
  await menu.waitFor();
  assert.deepEqual(await names(), ["Open link in a new tab", "Open link in a new window", "Open link in a Ghost window", "QR code for this link", "Copy link"]);
  await menu.getByText("Copy link").click();
  await until("the engine hears which", async () => (await asked(page, "menu"))?.pick === 7);
  await ask({ selection: "  salt &\n flour " });
  await menu.getByText("Search for “salt & flour”").click();
  await until("searched", async () => (await front(page)).url.includes("salt"));
  assert.equal((await asked(page, "menu")).pick, null, "the engine hears that none of its own was picked");
  await ask({ link: "javascript:alert(1)" });
  await until("no way to open it", async () => (await names()).join() === "Open link in new window,Copy link");
  await page.keyboard.press("Escape");
  await ask({ editable: true, selection: "secret" });
  await until("nothing that is typed is searched for", async () => (await names()).join() === "Paste,Writing direction");
  await page.close();
}
{ // small windows, tabs at the side, right to left text
  const page = await open("set=tabs.layout:vertical", { width: 480, height: 620 });
  const fits = async (name, what) => {
    await page.waitForTimeout(350);
    const b = await page.locator(what).first().boundingBox();
    assert.ok(b.x >= 0 && b.y >= 0 && b.x + b.width <= 480 && b.y + b.height <= 620, `${name} ${JSON.stringify(b)}`);
  };
  for (const name of ["QR code", "Calculator", "What this site may do", "Take a screenshot", "What is playing"]) {
    await tool(page, name);
    await fits(name, ".v-popover");
    await page.keyboard.press("Escape");
  }
  await page.keyboard.press("F9");
  await fits("Reader", ".r-page");
  await fits("Leave", ".r-bar > :last-child");
  assert.equal(await page.locator(".r-words").evaluate((e) => e.scrollWidth > e.clientWidth), false);
  await page.keyboard.press("Escape");
  await page.keyboard.press("Shift+Escape");
  await page.locator(".k-table tbody tr").first().waitFor();
  assert.equal(await page.locator(".k-page").evaluate((e) => e.scrollWidth > e.clientWidth), false);
  await page.close();
}
await done("tools-page");
