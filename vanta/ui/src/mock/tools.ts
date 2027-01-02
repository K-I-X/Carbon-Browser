// The stand-in's engine for the Browser Tools: words found on the pretend pages, and downloads that take their time.
// `?plain` is a program that knows none of it: then no tool that needs it may be drawn.
import type { Download } from "../api/gen/Download";
import type { InPage } from "../api/gen/InPage";
import { answer, tell } from "./link";
import { find as tabOf, world } from "./world";

const MB = 1024 * 1024, asked = new URLSearchParams(location.search);

// --- find ---

const pageOf = (tab: string) => document.querySelector(`#pages > [data-tab="${tab}"] .page`);
let found: { tab: string; ranges: Range[]; at: number } | null = null;
const style = document.createElement("style");
style.textContent = "::highlight(mock-find) { background: #ffe066; color: #000; } ::highlight(mock-here) { background: #ff9632; color: #000; }";
document.head.append(style);
function show() {
  if (!found) return CSS.highlights.clear();
  CSS.highlights.set("mock-find", new Highlight(...found.ranges));
  CSS.highlights.set("mock-here", new Highlight(...found.ranges.slice(found.at - 1, found.at)));
  tell("find.state", { tab: found.tab, count: found.ranges.length, at: found.at } satisfies InPage);
}
function look(tab: string, text: string, matchCase: boolean, wholeWord: boolean) {
  const page = pageOf(tab), ranges: Range[] = [], words = text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const wanted = new RegExp(wholeWord ? `(?<![\\p{L}\\p{N}])${words}(?![\\p{L}\\p{N}])` : words, matchCase ? "gu" : "giu");
  const walk = document.createTreeWalker(page ?? document.createElement("p"), NodeFilter.SHOW_TEXT);
  while (walk.nextNode()) for (const hit of walk.currentNode.nodeValue!.matchAll(wanted)) {
    const range = new Range();
    range.setStart(walk.currentNode, hit.index);
    range.setEnd(walk.currentNode, hit.index + hit[0].length);
    ranges.push(range);
  }
  found = { tab, ranges, at: ranges.length ? 1 : 0 };
  show();
}

// --- downloads ---

const now = Date.now();
let made = 0;
const file = (name: string, from: string, total: number | null, more: Partial<Download>): Download => ({
  id: `d${++made}`, url: `https://${from}/files/${encodeURIComponent(name)}`, page: `https://${from}/`, name, path: `C:\\Users\\Me\\Downloads\\${name}`,
  state: "done", received: total ?? 0, total, speed: 0, started: now - made * 3_600_000, ended: now - made * 3_500_000, canResume: false, problem: null, missing: false, ...more,
});
let downloads: Download[] = asked.has("few") ? [] : [
  file("deep-field-original-1996.tif", "archive.example", 240 * MB, { state: "going", received: 96 * MB, speed: 6.4 * MB, started: now - 15_000, ended: null }),
  file("wide-field-camera-handbook.pdf", "handbook.example", 18.2 * MB, { state: "paused", received: 7.1 * MB, started: now - 90_000, ended: null, canResume: true }),
  file("la-palma-map.pdf", "maps.example", 2.4 * MB, {}),
  file("جدول الرحلات.xlsx", "flights.example", 48_200, {}),
  file("drizzle-4.2-setup.exe", "drizzle.example", 64 * MB, { state: "failed", received: 31 * MB, problem: "The connection broke off.", canResume: true }),
  file("charge-transfer-in-old-sensors-with-a-name-that-goes-on-for-longer-than-any-line-has-room-for-final-final-2.zip", "sensors.example", 5.9 * MB, { missing: true }),
  file("long-night-side-b.flac", "radio.example", null, { state: "cancelled" }),
];
const put = (id: string, more: Partial<Download>) => {
  downloads = downloads.map((d) => (d.id === id ? { ...d, ...more } : d));
  tell("downloads.changed", downloads.find((d) => d.id === id));
};
/** What the program does when something new comes: `stand.download()` in the console. */
export function download(name = "new-file.zip", total: number | null = 24 * MB) {
  const next = file(name, "archive.example", total, { state: "going", received: 0, speed: 8 * MB, started: Date.now(), ended: null });
  downloads = [next, ...downloads];
  tell("downloads.changed", next);
  return next.id;
}
setInterval(() => {
  for (const d of downloads) if (d.state === "going") {
    const received = Math.min(d.received + d.speed / 4, d.total ?? Infinity), done = received === d.total;
    put(d.id, { received, speed: done ? 0 : Math.max(MB, d.speed + (Math.random() - 0.5) * MB), ...(done && { state: "done", ended: Date.now() }) });
  }
}, 250);

if (!asked.has("plain")) {
  answer("tools", (c) => {
    if (c.cmd === "can") return [];
    throw new Error(`The stand-in can't do "${c.cmd}".`);
  });
  answer("find", (c) => {
    const tab = tabOf(c.tab).id;
    if (c.cmd === "start" && c.text) return look(tab, c.text, c.matchCase, c.wholeWord), null;
    if (c.cmd === "start" || c.cmd === "stop") return (found = null), show(), null;
    if (found?.tab !== tab || !found.ranges.length) return null;
    found.at = ((found.at - 1 + (c.cmd === "next" ? 1 : -1) + found.ranges.length) % found.ranges.length) + 1;
    return show(), null;
  });
  answer("downloads", (c) => {
    if (c.cmd === "list") return world.window.ghost ? [] : downloads;
    if (c.cmd === "remove") {
      const gone = downloads.filter((d) => c.ids.includes(d.id) && d.state !== "going" && d.state !== "paused").map((d) => d.id);
      downloads = downloads.filter((d) => !gone.includes(d.id));
      return tell("downloads.removed", gone), null;
    }
    const d = downloads.find((one) => one.id === c.id);
    if (!d) throw new Error("That download isn't on the list any more.");
    if (c.cmd === "pause") put(d.id, { state: "paused", speed: 0, canResume: true });
    else if (c.cmd === "resume") put(d.id, { state: "going", speed: 6 * MB, problem: null, ended: null });
    else if (c.cmd === "cancel") put(d.id, { state: "cancelled", speed: 0, ended: Date.now(), canResume: false });
    else if (d.missing) throw new Error("The file isn't where it was saved any more.");
    return null;
  });
}
Object.assign((globalThis as { stand?: object }).stand ?? {}, { download });
