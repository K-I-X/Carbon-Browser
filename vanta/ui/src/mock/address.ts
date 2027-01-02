// The stand-in's address bar: what `vanta-core/src/address` and `calc` do, in small, over made-up history.
import type { Engine } from "../api/gen/Engine";
import type { Shown } from "../api/gen/Shown";
import type { Suggestion } from "../api/gen/Suggestion";
import type { SuggestionKind } from "../api/gen/SuggestionKind";
import type { Bookmark } from "../api/gen/Bookmark";
import type { Tab } from "../api/gen/Tab";
import { on } from "../bridge";
import { answer, tell } from "./link";
import { change } from "./tabs";
import { world } from "./world";
import lists from "./lists.json";

/** address, title, how often. */
const PAGES: [string, string, number][] = [
  ["https://github.com/", "GitHub", 40], ["https://github.com/rust-lang/rust", "rust-lang/rust: a language for everyone", 9],
  ["https://en.wikipedia.org/wiki/Vantablack", "Vantablack - Wikipedia", 6], ["https://en.wikipedia.org/wiki/Otter", "Otter - Wikipedia", 3],
  ["https://ar.wikipedia.org/wiki/%D8%A7%D9%84%D9%83%D9%88%D9%8A%D8%AA", "الكويت - ويكيبيديا", 12], ["https://www.bbc.com/weather/285787", "Kuwait City - BBC Weather", 21],
  ["https://developer.mozilla.org/en-US/docs/Web/API/Popover_API", "Popover API - Web APIs | MDN", 14], ["https://doc.rust-lang.org/book/", "The Rust Programming Language", 11],
  ["http://router.lan/", "Router", 5], ["https://news.ycombinator.com/", "Hacker News", 30], ["https://www.openstreetmap.org/", "OpenStreetMap", 8],
  ["https://example.com/a/very/long/address/that/goes/on/and/on/and/does/not/fit/anywhere?with=a&few=parameters&and=more", "A page whose title is also far longer than any line it could ever be asked to fit into, and then some", 4],
];
let bookmarks: Bookmark[] = ["https://doc.rust-lang.org/book/", "https://www.openstreetmap.org/"]
  .map((url, i) => ({ id: `b${i}`, parent: "bar", title: PAGES.find((p) => p[0] === url)![1], url, icon: null, tags: [], space: null, added: i }));
const removed = new Map<string, Bookmark[]>();
answer("bookmarks", (c) => {
  if (c.cmd === "all") return bookmarks;
  let reply: unknown = null;
  if (c.cmd === "save") bookmarks = [...bookmarks.filter((b) => b.id !== c.bookmark.id), (reply = { ...c.bookmark, id: c.bookmark.id || `b${Date.now()}`, added: Date.now() }) as Bookmark];
  else if (c.cmd === "remove") removed.set((reply = `r${Date.now()}`) as string, bookmarks.filter((b) => c.ids.includes(b.id))), (bookmarks = bookmarks.filter((b) => !c.ids.includes(b.id)));
  else if (c.cmd === "putBack") bookmarks = [...bookmarks, ...(removed.get(c.removed) ?? [])];
  else throw new Error(`The stand-in can't do "${c.cmd}".`);
  tell("bookmarks.changed", null);
  return reply;
});
// A page that loads goes through the same moments as in the engine, each told after the event that brings it about.
on<Tab>("tabs.tab", ({ id, loading, stage }) => {
  const then = (next: Tab["stage"], after: number) => setTimeout(() => world.tabs.tabs.find((t) => t.id === id)?.loading === loading && change(id, { stage: next }), after);
  if (!loading) return void (stage !== "complete" && then("complete", 0));
  if (stage === "complete") then("asked", 0), then("answered", 250), then("readable", 550);
});
const KINDS = { tab: 8, bookmark: 5, history: 0 };

const decode = (text: string) => text.replace(/(?:%[89A-F][0-9A-F])+/gi, (part) => {
  try {
    const letters = decodeURIComponent(part);
    return /^[\p{L}\p{N}\p{M}]+$/u.test(letters) ? letters : part;
  } catch {
    return part;
  }
});
export function show(url: string): Shown {
  const [, scheme = "", host = "", rest = ""] = /^([\w-]+):\/\/([^/?#]*)(.*)$/s.exec(url) ?? [];
  if (!scheme) return { before: "", host: "", after: url.slice(0, 500) };
  return { before: scheme === "https" ? "" : `${scheme}://`, host: host.replace(/^.*@/, "").replace(/^www\./, ""), after: rest === "/" ? "" : decode(rest).slice(0, 500) };
}
const text = (url: string) => Object.values(show(url)).join("");

const engines = () => [...(lists.engines as Engine[]), ...((world.settings["search.engines"] ?? []) as Engine[])];
function read(typed: string): { url: string; words?: string } | null {
  const line = typed.trim(), [first = "", ...rest] = line.split(/\s+/);
  const engine = engines().find((e) => e.keyword && e.keyword.toLowerCase() === first.toLowerCase() && rest.length);
  const search = (words: string, by = engines().find((e) => e.id === world.settings["search.engine"]) ?? engines()[0]!) => ({ url: by.url.replace("%s", encodeURIComponent(words)), words });
  if (/^(javascript|vbscript):/i.test(line)) return null;
  if (engine) return search(rest.join(" "), engine);
  if (line.startsWith("?")) return search(line.slice(1).trim());
  if (/^[a-z][\w+.-]*:\/\/\S/i.test(line)) return { url: line };
  if (/^(localhost|[\w-]+\.(lan|local)|\d+\.\d+\.\d+\.\d+)(:\d+)?(\/.*)?$/i.test(line)) return { url: `http://${line}${line.includes("/") ? "" : "/"}` };
  if (/^[^\s@/]+\.(com|org|net|de|io|kw|dev|uk|press)(:\d+)?([/?#].*)?$/i.test(line)) return { url: `https://${line}${/[/?#]/.test(line) ? "" : "/"}` };
  return search(line);
}
export const opens = (typed: string) => (/^vanta:/.test(typed) ? typed : (read(typed)?.url ?? null));

const UNITS: Record<string, [string, number]> = { mm: ["in", 1 / 25.4], km: ["mi", 0.621371], kg: ["lb", 2.204623], mi: ["km", 1.609344], in: ["cm", 2.54] };
function calc(typed: string): { text: string; copy: string } | null {
  const unit = /^([\d.]+)\s*([a-z]+)$/i.exec(typed.trim()), to = unit && UNITS[unit[2]!];
  if (to) return { text: `≈ ${(+unit[1]! * to[1]).toFixed(3)} ${to[0]}`, copy: (+unit[1]! * to[1]).toFixed(3) };
  if (!/^[\d\s.+\-*/()]+$/.test(typed) || !/\d\s*[-+*/]\s*[\d(]/.test(typed)) return null;
  try {
    const sum = Number((0, eval)(typed)); // Digits and signs only, as checked above, and only in the stand-in.
    return Number.isFinite(sum) ? { text: sum.toLocaleString("en"), copy: String(sum) } : null;
  } catch {
    return null;
  }
}

function suggest(typed: string, complete: boolean) {
  const all = new Map<string, Suggestion & { worth: number }>();
  const add = (kind: SuggestionKind & keyof typeof KINDS, title: string, url: string, tab: string | null, worth: number) => {
    const old = all.get(url);
    if (old) old.worth += worth;
    else all.set(url, { kind, title, url, shown: text(url), icon: null, tab, worth: worth + KINDS[kind] });
  };
  for (const t of world.tabs.tabs) if (t.id !== world.tabs.active && t.url !== "vanta://newtab" && !t.snoozedUntil) add("tab", t.name ?? t.title, t.url, t.id, 0);
  for (const [url, title, visits] of PAGES) add(bookmarks.some((b) => b.url === url) ? "bookmark" : "history", title, url, null, visits);
  const known = [...all.values()].sort((a, b) => b.worth - a.worth), plain = ({ worth: _, ...s }: Suggestion & { worth: number }): Suggestion => s;
  const items: Suggestion[] = [], line = typed.trim().toLowerCase();
  if (!line) return { text: typed, inline: null, items: known.filter((k) => k.kind !== "tab").slice(0, 8).map(plain) };

  let inline: string | null = null;
  const familiar = complete && world.settings["search.inline"] !== false && !/\s/.test(typed) ? known.find((k) => (line.includes("/") ? k.shown : show(k.url).host).toLowerCase().startsWith(line)) : undefined;
  const go = (url: string): Suggestion => ({ kind: "go", title: known.find((k) => k.url === url)?.title ?? text(url), url, shown: text(url), icon: null, tab: null });
  if (familiar) {
    const whole = line.includes("/") ? familiar.shown : show(familiar.url).host;
    inline = whole.slice(typed.length) || null;
    items.push(go(line.includes("/") ? familiar.url : `${new URL(familiar.url).origin}/`));
  } else {
    const first = read(typed);
    if (first) items.push(first.words === undefined ? go(first.url) : { kind: "search", title: first.words, url: first.url, shown: "", icon: null, tab: null });
  }
  const sum = calc(typed);
  if (sum) items.push({ kind: "answer", title: sum.text, url: sum.copy, shown: "", icon: null, tab: null });
  const words = (read(typed)?.words ?? line).toLowerCase().split(/\s+/);
  items.push(...known.filter((k) => k.url !== items[0]?.url && words.every((w) => `${k.title} ${k.shown}`.toLowerCase().includes(w))).slice(0, 8 - items.length).map(plain));
  return { text: typed, inline, items };
}

let asked = 0;
answer("address", (c) => {
  if (c.cmd === "show") return show(c.url);
  if (c.cmd === "engines") return engines();
  const now = suggest(c.text, c.complete), mine = ++asked, words = read(c.text)?.words;
  // What a search engine would add a moment later, when it was allowed to.
  if (world.settings["search.suggest"] && words) setTimeout(() => {
    if (mine !== asked) return;
    const more = ["near me", "meaning", "2027"].map((end): Suggestion => ({ kind: "search", title: `${words} ${end}`, url: opens(`? ${words} ${end}`)!, shown: "", icon: null, tab: null }));
    tell("address.suggestions", { ...now, items: [...now.items.slice(0, 5), ...more] });
  }, 120);
  return now;
});
