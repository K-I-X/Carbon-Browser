// The stand-in's history and bookmarks: a few weeks of visits, and a small tree of folders.
import type { Bookmark } from "../api/gen/Bookmark";
import type { Visit } from "../api/gen/Visit";
import { answer, tell } from "./link";
import { world } from "./world";

const DAY = 86_400_000;
const SEEN: [string, string][] = [
  ["https://github.com/rust-lang/rust", "rust-lang/rust: a language for everyone"], ["https://en.wikipedia.org/wiki/Vantablack", "Vantablack - Wikipedia"], ["https://www.bbc.com/weather/285787", "Kuwait City - BBC Weather"],
  ["https://ar.wikipedia.org/wiki/%D8%A7%D9%84%D9%83%D9%88%D9%8A%D8%AA", "الكويت - ويكيبيديا"], ["https://news.ycombinator.com/", "Hacker News"], ["https://doc.rust-lang.org/book/", "The Rust Programming Language"],
  ["http://router.lan/", "Router"], ["https://developer.mozilla.org/en-US/docs/Web/API/Popover_API", "Popover API - Web APIs | MDN"], ["https://markup.example/", "<img src=x onerror=alert(1)> & <b>bold</b>"],
];
let visits: Visit[] = [];
// `?old` is a history of years, for how a long one feels.
const many = new URLSearchParams(location.search).has("old") ? 20_000 : 90;
for (let i = 0, at = Date.now() - 4 * 60_000; i < many; i++, at -= (i % 7 === 6 ? 9 : 0.4) * 3_600_000) {
  const [url, title] = SEEN[(i * 5 + (i >> 3)) % SEEN.length]!, tab = world.tabs.tabs[i % world.tabs.tabs.length]!;
  visits.push(i % 3 || !/^https?:/.test(tab.url) ? { id: many - i, url, title, icon: null, at } : { id: many - i, url: tab.url, title: tab.title, icon: tab.icon, at });
}
answer("history", (c) => {
  if (c.cmd === "delete") return (visits = visits.filter((v) => !c.visits.includes(v.id))), null;
  if (c.cmd === "clear") return (visits = visits.filter((v) => v.at < c.from || (c.to !== null && v.at >= c.to))), null;
  const words = c.cmd === "search" ? c.text.toLowerCase().split(/\s+/).filter(Boolean) : [], after = c.after;
  const fit = visits.filter((v) => words.every((w) => `${v.title} ${decodeURI(v.url)}`.toLowerCase().includes(w))), from = after ? fit.findIndex((v) => v.at < after.at || (v.at === after.at && v.id < after.id)) : 0;
  return from < 0 ? [] : fit.slice(from, from + Math.min(c.limit, 500));
});

const one = (id: string, parent: string | null, title: string, url: string | null, icon: string | null = null): Bookmark => ({ id, parent, title, url, icon, tags: [], space: null, added: Date.now() - 20 * DAY });
const icon = (part: string) => world.tabs.tabs.find((t) => t.url.includes(part))?.icon ?? null;
export let bookmarks: Bookmark[] = [
  one("bar", null, "Bookmarks bar", null), one("other", null, "Other bookmarks", null),
  one("b0", "bar", "The Rust Programming Language", "https://doc.rust-lang.org/book/"), one("b1", "bar", "OpenStreetMap", "https://www.openstreetmap.org/"),
  one("bf1", "bar", "La Palma", null), one("b2", "bf1", "Flights, 12 March", "https://flights.example/spc", icon("flights")), one("b3", "bf1", "Roque de los Muchachos, tonight", "https://weather.example/roque", icon("weather")),
  one("bf2", "bf1", "Cameras", null), one("b4", "bf2", "Hire a 300 mm f/2.8", "https://hire.example/300mm", icon("hire")),
  one("b5", "other", "الكويت - ويكيبيديا", "https://ar.wikipedia.org/wiki/%D8%A7%D9%84%D9%83%D9%88%D9%8A%D8%AA"), one("b6", "other", "Dough hydration table", "https://bread.example/hydration", icon("bread")),
];
const removed = new Map<string, Bookmark[]>();
let made = 0;
answer("bookmarks", (c) => {
  let reply: unknown = null;
  const into = (ids: string[], id: string): boolean => !!id && (ids.includes(id) || into(ids, bookmarks.find((b) => b.id === id)?.parent ?? ""));
  if (c.cmd === "all") return bookmarks;
  if (c.cmd === "save") {
    const old = bookmarks.find((b) => b.id === c.bookmark.id), parent = bookmarks.some((b) => b.id === c.bookmark.parent) ? c.bookmark.parent : "other";
    const next = (reply = old ? { ...c.bookmark, parent: old.parent, added: old.added } : { ...c.bookmark, parent, id: `bn${++made}`, added: Date.now() }) as Bookmark;
    bookmarks = old ? bookmarks.map((b) => (b === old ? next : b)) : [...bookmarks, next];
  } else if (c.cmd === "move") {
    if (into(c.ids, c.parent)) throw new Error("A folder can't go into itself.");
    const moved = c.ids.map((id) => ({ ...bookmarks.find((b) => b.id === id)!, parent: c.parent })), rest = bookmarks.filter((b) => !c.ids.includes(b.id)), at = rest.findIndex((b) => b.id === c.before);
    bookmarks = rest.toSpliced(at < 0 ? rest.length : at, 0, ...moved);
  } else if (c.cmd === "remove") {
    const gone = bookmarks.filter((b) => b.parent && into(c.ids, b.id));
    removed.set((reply = `r${++made}`) as string, gone);
    bookmarks = bookmarks.filter((b) => !gone.includes(b));
  } else bookmarks = [...bookmarks, ...(removed.get(c.removed) ?? [])];
  tell("bookmarks.changed", null);
  return reply;
});
