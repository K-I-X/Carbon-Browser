// A stand-in for the engine while the page is being built, with made-up examples. `?state=` shows how it behaves when things go
// wrong: `slow` (sources answer one by one), `first` (nothing was put into the page), `none`, `offline`, `broken`, `filtered`, `cards`.
import type { Lens } from "../../api/gen/Lens";
import type { Results } from "../../api/gen/Results";
import type { Search } from "../../api/gen/Search";
import type { SearchBoot } from "../../api/gen/SearchBoot";
import type { SearchCmd } from "../../api/gen/SearchCmd";
import type { Shortcut } from "../../api/gen/Shortcut";
import type { Suggestion } from "../../api/gen/Suggestion";
import type { Host, Incoming } from "../../bridge";
import { read, type Usual } from "../address";
import { found_for, SOURCES } from "./samples";

const state = new URLSearchParams(location.search).get("state") ?? "";
const KEY = "stand-in";
/** Kept for the tab, so that settings and hidden sites last from page to page. */
const kept = { settings: {} as SearchBoot["settings"], hidden: [] as string[], weights: {} as Record<string, number>, lenses: [] as Lens[], shortcuts: [] as Shortcut[], asked: [] as SearchCmd[], ...JSON.parse(sessionStorage.getItem(KEY) ?? "{}") };
const save = () => sessionStorage.setItem(KEY, JSON.stringify(kept));

const LENSES: Lens[] = [
  { id: "small", name: "Small sites", about: "Puts large encyclopedias and shops lower. A made-up sample.", author: "Sample Author", licence: "CC0", url: "https://lenses.example/small", text: "! name: Small sites\n$downrank=3,site=encyclopedia.example\n$boost=2,site=old-photos.example\n/archive/$boost=3\n", rules: 3, own: false, followed: true },
  { id: "papers", name: "Papers only", about: "Only documents from universities and journals. A made-up sample.", author: "Sample Author", licence: "MIT", url: "https://lenses.example/papers", text: "! name: Papers only\n$discard\n.pdf|$boost=2\n", rules: 2, own: false, followed: false },
];
const lenses = () => [...kept.lenses, ...LENSES.map((l) => ({ ...l, followed: kept.settings[`follow.${l.id}`] !== undefined ? !!kept.settings[`follow.${l.id}`] : l.followed }))];
const SHORTCUTS: Shortcut[] = ([["w", "Wikipedia", "en.wikipedia.org", "https://en.wikipedia.org/wiki/Special:Search?search=%s"], ["r", "Reddit", "www.reddit.com", "https://www.reddit.com/search?q=%s"], ["yt", "YouTube", "www.youtube.com", "https://www.youtube.com/results?search_query=%s"], ["gh", "GitHub", "github.com", "https://github.com/search?q=%s"], ["mdn", "MDN Web Docs", "developer.mozilla.org", "https://developer.mozilla.org/search?q=%s"], ["osm", "OpenStreetMap", "www.openstreetmap.org", "https://www.openstreetmap.org/search?query=%s"]] as const).map(([name, title, site, url]) => ({ name, title, site, url, own: false }));

function check(text: string) {
  const faults: [number, string][] = [], lines = text.split(/\r?\n/);
  let rules = 0;
  const head = (name: string) => lines.map((l) => new RegExp(`^!\\s*${name}:\\s*(.+)$`, "i").exec(l)?.[1]).find(Boolean) ?? "";
  lines.forEach((line, i) => {
    if (!line.trim() || line.startsWith("!")) return;
    rules++;
    if (/^(higher|lower|never)(\s|$)/.test(line)) return void (/^(higher|lower) \S+\.\S+( ([1-9]|10))?$|^never \S+\.\S+$/.test(line.trim()) || faults.push([i + 1, "After “higher”, “lower” or “never” comes a site, like “higher example.org 3”."]));
    const options = line.includes("$") ? line.slice(line.lastIndexOf("$") + 1).split(",") : [];
    for (const o of options) if (!/^(discard|(boost|downrank)(=([1-9]|10))?|site=[\w.-]+|inurl|intitle|indescription|incontent)$/.test(o)) faults.push([i + 1, `“${o}” isn't an option. There are boost, downrank, discard, site=, inurl, intitle, indescription and incontent.`]);
  });
  if (!head("name")) faults.push([1, "A lens needs a name. Write “! name: …” in the first lines."]);
  return { name: head("name"), about: head("description"), rules, faults };
}
/** How strongly the first fitting rule of a lens moves an address, and the rule. */
function rule(text: string, url: string): [number, string] | null {
  let out: [number, string] | null = null;
  for (const line of text.split(/\r?\n/)) {
    if (!line.trim() || line.startsWith("!")) continue;
    const own = /^(higher|lower|never) (\S+?)(\/\S*)?(?: (\d+))?$/.exec(line.trim());
    if (own) {
      const { host, pathname } = new URL(url), fits = (host === own[2] || host.endsWith(`.${own[2]}`)) && pathname.startsWith(own[3] ?? "/");
      const force = own[1] === "never" ? -99 : (own[1] === "higher" ? 1 : -1) * +(own[4] ?? 1);
      if (fits && (!out || Math.abs(force) > Math.abs(out[0]))) out = [force, line];
      continue;
    }
    const at = line.lastIndexOf("$"), pattern = line.slice(0, at < 0 ? undefined : at).replace(/\|/g, ""), options = at < 0 ? [] : line.slice(at + 1).split(",");
    const site = options.find((o) => o.startsWith("site="))?.slice(5), by = options.find((o) => /^(boost|downrank|discard)/.test(o)) ?? "boost";
    const host = new URL(url).host;
    if ((site && host !== site && !host.endsWith(`.${site}`)) || (pattern && !url.includes(pattern))) continue;
    const force = by === "discard" ? -99 : (by.startsWith("boost") ? 1 : -1) * +(by.split("=")[1] ?? 1);
    if (!out || Math.abs(force) > Math.abs(out[0])) out = [force, line];
  }
  return out;
}
const lensed = (items: Results["items"], text: string) => items.map((f, i) => ({ f, i, by: rule(text, f.url) })).filter((x) => x.by?.[0] !== -99).sort((a, b) => a.i - (a.by?.[0] ?? 0) * 1.5 - (b.i - (b.by?.[0] ?? 0) * 1.5));

const off = () => (kept.settings["search.sourcesOff"] as string[] | undefined) ?? [];
function answer(search: Search): Results {
  const all = found_for(search, state === "cards"), on = (id: string) => !off().includes(id);
  all.items = all.items.filter((f) => f.sources.some(on));
  all.sources = all.sources.filter((s) => on(s.source));
  const before = all.items.length;
  const gone = (host: string) => kept.hidden.some((h: string) => host === h || host.endsWith(`.${h}`));
  if (!search.plain) {
    all.items = all.items.filter((f) => !gone(f.shown.host));
    if (all.items.length < before) all.notes.push({ kind: "hidden", what: "", count: before - all.items.length });
    const lens = lenses().find((l) => l.id === search.lens);
    if (lens) all.items = lensed(all.items, lens.text).map(({ f, by }) => ({ ...f, moved: !!by }));
  }
  if (state === "apart") all.groups.push({ kind: search.kind, after: 4, items: all.items.splice(4, 3).map((f) => ({ ...f, sources: ["broad"] })) });
  if (/kuwiat/.test(search.text)) Object.assign(all, search.asTyped ? { spelling: search.text.replace("kuwiat", "kuwait"), corrected: false } : { spelling: search.text.replace("kuwiat", "kuwait"), corrected: true });
  for (const [sign] of search.text.matchAll(/\b(inanchor|contains|feed):\S+/g)) all.notes.push({ kind: "plain", what: sign, count: 0 });
  if (search.from) all.notes.push({ kind: "undated", what: "", count: 3 });
  if (state === "none" || state === "filtered" || /^zzz/.test(search.text)) Object.assign(all, { items: [], groups: [], questions: [], related: [], about: null, personal: [], more: false, sources: all.sources.map((s) => ({ ...s, count: 0 })) });
  if (state === "offline") Object.assign(all, { items: [], groups: [], questions: [], related: [], about: null, personal: [], more: false, sources: all.sources.map((s) => (s.source === "own" ? { ...s, count: 0 } : { ...s, count: 0, trouble: "It couldn't be reached." })) });
  if (state === "silent") all.sources = all.sources.map((s, i) => (i === all.sources.length - 1 ? { ...s, count: 0, ms: 4000, trouble: "It took too long." } : s));
  return all;
}
/** What is known after each source: first the own index alone, then one more with each step. */
function steps(search: Search): Results[] {
  const all = answer(search);
  const wait = (n: number) => all.sources.map((s, i) => (i <= n ? s : { ...s, ms: null, count: 0 }));
  return all.sources.map((_, n) => {
    const has = all.sources.slice(0, n + 1).map((s) => s.source), last = n === all.sources.length - 1;
    const part = all.items.filter((f) => f.sources.some((s) => has.includes(s)));
    return last ? all : { ...all, items: part, groups: all.groups.filter((g) => g.after <= part.length && n > 0), about: n ? all.about : null, questions: [], related: [], cards: all.cards.map((c) => (n ? c : { ...c, data: null })), sources: wait(n), done: false, more: false };
  });
}

let hear: (message: Incoming) => void = () => {};
const suggest = (typed: string): Suggestion[] => {
  const text = typed.trim(), low = text.toLowerCase();
  const line = (kind: Suggestion["kind"], title: string, url: string, shown = "", tab: string | null = null): Suggestion => ({ kind, title, url, shown, icon: null, tab });
  if (!text) return kept.asked.filter((c: SearchCmd) => c.cmd === "run").slice(-5).map((c: SearchCmd) => c.cmd === "run" ? line("search", c.search.text, `?q=${encodeURIComponent(c.search.text)}`) : null!);
  const bang = /^!(\S+)\s*(.*)$/.exec(text), to = bang && SHORTCUTS.find((s) => s.name === bang[1]);
  if (to) return [line("go", bang[2] ? `${to.title}: ${bang[2]}` : to.title, to.url.replace("%s", encodeURIComponent(bang[2]!)), to.site)];
  const here = [line("tab", "Plan for Saturday: Kuwait Towers", "https://notes.example/saturday", "notes.example/saturday", "t1"), line("bookmark", "Kuwait Towers, tickets", "https://www.kuwait-towers.example/tickets", "kuwait-towers.example/tickets"), line("history", "Kuwait City - Sample Encyclopedia", "https://encyclopedia.example/wiki/Kuwait_City", "encyclopedia.example/wiki/Kuwait_City")];
  return [line("search", text, `?q=${encodeURIComponent(text)}`), ...here.filter((s) => low.split(" ").every((w) => s.title.toLowerCase().includes(w)))];
};

const say = (re: number, ok: unknown, after = 15) => setTimeout(() => hear({ re, ok }), after);
let timers: number[] = [];
function run(search: Search): Results | null {
  for (const t of timers) clearTimeout(t);
  if (state !== "slow" && state !== "first") return answer(search);
  const all = steps(search);
  timers = all.slice(1).map((r, i) => window.setTimeout(() => hear({ ev: "search.results", data: r }), 500 + i * 700));
  return all[0]!;
}
const handlers: { [C in SearchCmd["cmd"]]?: (args: Extract<SearchCmd, { cmd: C }>) => unknown } = {
  run: ({ search }) => run(search),
  suggest: ({ text }) => {
    const words = text.trim();
    if (words.length > 1 && !words.startsWith("!")) setTimeout(() => hear({ ev: "address.suggestions", data: { text, inline: null, items: ["towers", "towers height", "weather", "airport"].map((w) => ({ kind: "search", title: `${words} ${w}`, url: `?q=${encodeURIComponent(`${words} ${w}`)}`, shown: "", icon: null, tab: null })) } }), 120);
    return { text, inline: null, items: suggest(text) };
  },
  sources: () => SOURCES.map((s) => ({ ...s, on: s.on && !off().includes(s.id) })),
  hide: ({ domain, hide }) => {
    const before = kept.weights[domain] ?? 0;
    kept.hidden = [...kept.hidden.filter((h: string) => h !== domain), ...(hide ? [domain] : [])];
    return before;
  },
  hidden: () => kept.hidden,
  weigh: ({ domain, weight }) => {
    const before = kept.weights[domain] ?? 0;
    weight ? (kept.weights[domain] = weight) : delete kept.weights[domain];
    return before;
  },
  weighed: () => Object.entries(kept.weights).map(([domain, weight]) => ({ domain, weight })),
  why: ({ url }) => [{ text: "Your words are in the title", share: 0.42, by: null }, { text: "They stand close together in the text", share: 0.21, by: null }, { text: "Many good pages link to this site", share: 0.18, by: null }, { text: "Changed in the last week", share: 0.09, by: null }, ...(url.includes("forum") ? [{ text: "You show this site higher", share: 0.1, by: "you" }] : []), { text: "The page is long", share: -0.06, by: null }],
  save: () => "s1", unsave: () => null, saved: () => [], judge: () => null, compare: () => null, show: () => null, bookmark: () => null, stop: () => null,
  set: ({ key, value }) => (value === null ? delete kept.settings[key] : (kept.settings[key] = value), null),
  lenses: () => lenses(),
  checkLens: ({ text }) => check(text),
  tryLens: ({ text }) => {
    const items = found_for(read(location.search)).items, after = lensed(items, text);
    return [...after.map(({ f, i, by }, to) => ({ url: f.url, from: i + 1, to: to + 1, rule: by?.[1] ?? null })), ...items.flatMap((f, i) => (after.some((a) => a.f === f) ? [] : [{ url: f.url, from: i + 1, to: null, rule: rule(text, f.url)?.[1] ?? "$discard" }]))];
  },
  saveLens: ({ id, text }) => {
    const { name, about, rules } = check(text), lens: Lens = { id: id ?? `own${Date.now()}`, name, about, author: "", licence: "", url: "", text, rules, own: true, followed: true };
    kept.lenses = [...kept.lenses.filter((l: Lens) => l.id !== lens.id), lens];
    return lens;
  },
  fetchLens: ({ url }) => {
    const text = `! name: Fetched sample\n! description: As if it came from ${new URL(url).host}\n! author: Sample Author\n! license: CC0-1.0\nhigher architecture.example 4\n`;
    kept.lenses = [...kept.lenses, { ...LENSES[1]!, id: url, name: "Fetched sample", about: `As if it came from ${new URL(url).host}`, url, text, rules: 1, followed: true }];
    return kept.lenses.at(-1);
  },
  followLens: ({ id, follow }) => ((kept.settings[`follow.${id}`] = follow), null),
  removeLens: ({ id }) => ((kept.lenses = kept.lenses.filter((l: Lens) => l.id !== id)), null),
  shortcuts: ({ text }) => [...kept.shortcuts, ...SHORTCUTS].filter((s) => `!${s.name} ${s.title} ${s.site}`.toLowerCase().includes(text.trim().toLowerCase())),
  saveShortcut: ({ shortcut, was }) => ((kept.shortcuts = [...kept.shortcuts.filter((s: Shortcut) => s.name !== was && s.name !== shortcut.name), { ...shortcut, own: true }]), null),
  removeShortcut: ({ name }) => ((kept.shortcuts = kept.shortcuts.filter((s: Shortcut) => s.name !== name)), null),
};
const host: Host = {
  listen: (to) => void (hear = to),
  post({ id, args }) {
    const cmd = args as SearchCmd, handler = handlers[cmd.cmd] as ((args: SearchCmd) => unknown) | undefined;
    kept.asked.push(cmd);
    if (state === "broken" && cmd.cmd === "run") return void setTimeout(() => hear({ re: id, err: "The index couldn't be opened. Start VANTA again; if that doesn't help, it will be fetched anew." }), 15);
    if (!handler) return void setTimeout(() => hear({ re: id, err: "The stand-in can't do that." }), 15);
    say(id, handler(cmd));
    save();
  },
};
export const standIn = {
  host,
  boot(): SearchBoot {
    const text = (key: string) => (typeof kept.settings[key] === "string" && kept.settings[key] ? (kept.settings[key] as string) : null);
    const usual: Usual = { language: text("search.language"), region: text("search.region"), near: text("search.near"), safe: (text("search.safe") as Usual["safe"]) ?? "moderate" };
    const search = read(location.search, usual);
    const theme = new URLSearchParams(location.search).get("theme"), managed = state === "managed";
    return {
      results: !search.text || state === "first" || state === "broken" ? null : run(search), sources: handlers.sources!({ cmd: "sources" }) as SearchBoot["sources"],
      settings: { ...kept.settings, ...(theme && { "appearance.theme": theme }), ...(new URLSearchParams(location.search).has("calm") && { "appearance.life": "off" }) }, fixed: managed ? ["search.safe"] : [], space: "work", spaces: [["work", "Work"], ["night", "Night sky"], ["home", "البيت"]],
      engines: [["google", "Google", "https://www.google.com/search?q=%s"], ["bing", "Bing", "https://www.bing.com/search?q=%s"], ["brave", "Brave Search", "https://search.brave.com/search?q=%s"], ["duckduckgo", "DuckDuckGo", "https://duckduckgo.com/?q=%s"]].map(([id, name, url]) => ({ id: id!, name: name!, url: url!, keyword: "", suggest: "", builtIn: true })),
      lenses: lenses().filter((l) => l.followed || l.own).map((l) => ({ ...l, text: "" })),
    };
  },
};
