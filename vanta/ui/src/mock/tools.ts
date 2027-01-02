// The stand-in's engine for the Browser Tools: words found on the pretend pages, downloads that take their time, pictures,
// permissions, players and processes. Its figures are made up, and only ever seen here.
// `?plain` is a program that knows neither the area `tools` nor downloads: then no tool that needs them may be drawn.
import type { Article } from "../api/gen/Article";
import type { Download } from "../api/gen/Download";
import type { Extension } from "../api/gen/Extension";
import type { InPage } from "../api/gen/InPage";
import type { Media } from "../api/gen/Media";
import type { PageMenuEntry } from "../api/gen/PageMenuEntry";
import type { Permission } from "../api/gen/Permission";
import type { PermissionKind } from "../api/gen/PermissionKind";
import type { PermissionState } from "../api/gen/PermissionState";
import type { Process } from "../api/gen/Process";
import type { Tool } from "../api/gen/Tool";
import lists from "./lists.json";
import { answer, tell } from "./link";
import { change } from "./tabs";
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

// --- everything else ---

const TOOLS: Tool[] = ["picture", "pdf", "permissions", "clear", "article", "media", "processes"];
/** What the interface asked for, so that tests can look: `stand.tools`. */
const log: unknown[] = [];
const made_ = (title: string, ending: string, total: number) => {
  const next = file(`${title.replace(/[<>:"/\\|?*]+/g, " ").trim()}.${ending}`, "", total, { page: "", url: "", started: Date.now(), ended: Date.now() });
  downloads = [next, ...downloads];
  tell("downloads.changed", next);
  return next;
};
const KINDS: PermissionKind[] = ["camera", "microphone", "location", "notifications", "clipboard", "downloads", "autoplay", "files", "fonts", "sensors", "midi", "windows"];
const siteOf = (tab: string) => new URL(tabOf(tab).url).origin, may = new Map<string, PermissionState>([["https://meridian.press notifications", "block"]]);

/** VANTA's own script, as the program evaluates it, on the pretend page. */
const article = (0, eval)(lists.article) as (root: Element) => Article | null;
function read(tab: string): Article | null {
  const page = pageOf(tab), found = page && article(page);
  return found && { ...found, url: tabOf(tab).url, blocks: [...found.blocks] };
}

let followed: string | null = null;
const player = { playing: true, at: 754, pictureInPicture: false };
const plays = (tab: string): Media | null => {
  const t = tabOf(tab), film = t.url.includes("video.example");
  return film || t.url.includes("radio.example") ? { tab, title: t.title, by: film ? "Archive channel" : "Radio Example", ...player, length: 5400, canPictureInPicture: film } : null;
};
setInterval(() => {
  if (!followed || !player.playing || !plays(followed)) return;
  player.at++;
  tell("tools.media", plays(followed));
}, 1000);

let first = true;
const process = (pid: number, kind: Process["kind"], memory: number, tabs: string[] = []): Process => ({ pid, kind, tabs, memory: memory * MB, cpu: null, canEnd: kind !== "vanta" && kind !== "interface" && kind !== "engine" });
const awake = world.tabs.tabs.filter((t) => t.life === "awake");
let list: Process[] = [
  process(4120, "vanta", 41), process(4388, "interface", 118), process(5204, "engine", 96), process(5310, "graphics", 164), process(5322, "service", 38),
  process(6000, "page", 212, awake.slice(0, 3).map((t) => t.id)), ...awake.slice(3).map((t, i) => process(6100 + i * 8, "page", 60 + ((i * 37) % 190), [t.id])),
];
const processes = () => {
  if (first) return (first = false), list;
  return list.map((p) => ({ ...p, memory: p.memory * (0.99 + Math.random() * 0.02), cpu: Math.random() < 0.6 ? 0 : Math.random() * 4 }));
};
let extensions: Extension[] = [{ id: "abcdefghijklmnopabcdefghijklmnop", name: "Dark pages", on: true }];

/** What the program does when a page's menu is asked for: `stand.menu({ link: "https://…" })`. */
export function menu(about: { link?: string; image?: string; selection?: string; editable?: boolean } = {}) {
  const one = (pick: number, name: string, label: string, more: Partial<PageMenuEntry> = {}): PageMenuEntry => ({ pick, name, label, enabled: true, on: null, entries: [], ...more }), line: PageMenuEntry = one(0, "", "", { pick: null });
  const page = [one(1, "back", "Back", { enabled: false }), one(2, "reload", "Reload"), line, one(3, "saveAs", "Save as"), one(4, "print", "Print"), line, one(5, "inspectElement", "Inspect")];
  const entries = about.link ? [one(6, "openLinkInNewWindow", "Open link in new window"), one(7, "copyLinkLocation", "Copy link")] : about.editable ? [one(8, "paste", "Paste"), one(9, "other", "Writing direction", { pick: null, entries: [one(10, "", "Left to right", { on: true }), one(11, "", "Right to left", { on: false })] })] : about.selection ? [one(12, "copy", "Copy")] : page;
  tell("tools.menu", { id: "m1", tab: world.tabs.active, x: 300, y: 300, link: null, image: null, selection: null, editable: false, ...about, entries });
}

/** The engine gives up a search that the next letter overtakes, and the program says so with an error. */
let latest = 0;
answer("find", async (c) => {
  const mine = c.cmd === "start" || c.cmd === "stop" ? ++latest : latest;
  if (c.cmd === "start") await new Promise((done) => setTimeout(done, 25));
  if (mine !== latest) throw new Error("The work ended without an answer");
  const tab = tabOf(c.tab).id;
  if (c.cmd === "start" && c.text) return look(tab, c.text, c.matchCase, c.wholeWord), null;
  if (c.cmd === "start" || c.cmd === "stop") return (found = null), show(), null;
  if (found?.tab !== tab || !found.ranges.length) return null;
  found.at = ((found.at - 1 + (c.cmd === "next" ? 1 : -1) + found.ranges.length) % found.ranges.length) + 1;
  return show(), null;
});
if (!asked.has("plain")) {
  answer("tools", (c) => {
    log.push(c);
    switch (c.cmd) {
      case "can": return [...TOOLS, ...(world.window.ghost ? [] : ["extensions" as const])];
      case "picture": return c.copy ? null : made_(tabOf(c.tab).title, "png", 640_000);
      case "pdf": return made_(tabOf(c.tab).title, "pdf", 212_000);
      case "permissions": return KINDS.map((kind): Permission => ({ kind, state: may.get(`${siteOf(c.tab)} ${kind}`) ?? "usual" }));
      case "setPermission": return may.set(`${siteOf(c.tab)} ${c.kind}`, c.state), null;
      case "clear": return new Promise((done) => setTimeout(() => done(null), 400));
      case "article": return read(c.tab);
      case "media": return (followed = c.tab), c.tab && plays(c.tab);
      case "mediaDo": {
        if (c.what === "play" || c.what === "pause") (player.playing = c.what === "play"), change(c.tab, { audible: player.playing });
        else if ("go" in c.what) player.at = c.what.go;
        else player.pictureInPicture = c.what.pictureInPicture;
        return tell("tools.media", plays(c.tab)), null;
      }
      case "processes": return processes();
      case "endProcess": {
        for (const id of list.find((p) => p.pid === c.pid)?.tabs ?? []) change(id, { trouble: "crashed" });
        return (list = list.filter((p) => p.pid !== c.pid)), null;
      }
      case "extensions": return extensions;
      case "addExtension": {
        const made: Extension = { id: "mnopabcdefghijklmnopabcdefghijkl", name: "Reading list, unpacked", on: true };
        return (extensions = [...extensions.filter((e) => e.id !== made.id), made]), made;
      }
      case "setExtension": return (extensions = extensions.map((e) => (e.id === c.id ? { ...e, on: c.on } : e))), null;
      case "removeExtension": return (extensions = extensions.filter((e) => e.id !== c.id)), null;
      case "menu": return null;
    }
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
Object.assign((globalThis as { stand?: object }).stand ?? {}, { download, menu, tools: log });
