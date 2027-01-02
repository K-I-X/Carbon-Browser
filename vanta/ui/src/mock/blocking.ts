// The stand-in's blocker: it stops nothing and counts up to made-up numbers, so that the interface has something to show.
// `?rules=loading` or `?rules=failed` for a start that goes wrong, `?noblock` for a program without it. A tab at a host with
// `harmful` in it isn't opened.
import type { BlockingState } from "../api/gen/BlockingState";
import type { BlockList } from "../api/gen/BlockList";
import type { Stopped } from "../api/gen/Stopped";
import { answer, tell } from "./link";
import { change as set } from "./settings";
import { change } from "./tabs";
import { find, world } from "./world";

const asked = new URLSearchParams(location.search), HOUR = 3_600_000, GPL = "GPL-3.0-only", EASY = "GPL-3.0-or-later (or CC BY-SA 3.0 or later)", UBLOCK = "Raymond Hill and the uBlock Origin contributors, github.com/uBlockOrigin/uAssets", AUTHORS = "The EasyList authors (https://easylist.to/)";
const list = (name: string, what: BlockList["what"], rules: number, licence: string, credit: string, fetched: number | null = Date.now() - 3 * HOUR): BlockList => ({ name, what, rules, licence, credit, fetched, failed: null });
const LISTS = [
  list("EasyList", "ads", 88412, EASY, AUTHORS), list("EasyPrivacy", "trackers", 57730, EASY, AUTHORS), list("uBlock filters", "ads", 26118, GPL, UBLOCK),
  list("uBlock filters: harmful sites", "other", 4982, GPL, UBLOCK, null), list("uBlock filters: quick fixes", "ads", 604, GPL, UBLOCK, Date.now() - 20 * 60_000),
  { ...list("Liste AR", "ads", 2140, "CC BY-SA 3.0", "The Liste AR authors, github.com/easylist/listear", Date.now() - 90 * HOUR), failed: "The server didn't answer." },
];
const ANNOYANCES = list("uBlock filters: cookie notices", "other", 21040, GPL, UBLOCK, Date.now() - HOUR);

const counts = new Map<string, Stopped>(), total: Stopped = { ads: 812, trackers: 431, other: 27 }, off = new Set<string>(), opened = new Set<string>();
const siteOf = (url: string) => (/^https?:/.test(url) ? new URL(url).hostname.replace(/^www\./, "") : null);
const kept = () => (world.settings["blocking.off"] as string[] | undefined) ?? [];
const on = (site: string) => !off.has(site) && !(world.window.ghost ? [] : kept()).some((o) => site === o || site.endsWith(`.${o}`));
const level = () => (world.settings["blocking.level"] ?? "standard") as BlockingState["level"];
const ready = () => !asked.has("rules") || (asked.get("rules") === "loading" && performance.now() > 3000);

/** What a page of this tab asked for and didn't get: `stand.stop("t6", { ads: 3 })`. */
function stop(tab: string, more: Partial<Stopped>) {
  const count = { ...(counts.get(tab) ?? { ads: 0, trackers: 0, other: 0 }) };
  for (const key of ["ads", "trackers", "other"] as const) (count[key] += more[key] ?? 0), (total[key] += more[key] ?? 0);
  counts.set(tab, count);
  tell("blocking.counted", { tab, count });
}
const seen = new Map<string, string>();
answer("blocking", (c) => {
  if (asked.has("noblock")) throw new Error('There is no "blocking".');
  switch (c.cmd) {
    case "state": {
      const tab = find(c.tab), site = siteOf(tab.url), here = `${tab.url} ${site && on(site)}`;
      if (tab.loading || seen.get(c.tab) !== here) {
        seen.set(c.tab, here);
        counts.delete(c.tab);
        const harm = !!site && /harmful/.test(site) && on(site) && level() !== "off" && !opened.has(site) && ready();
        if (harm !== !!tab.blocked) change(c.tab, { blocked: harm ? "uBlock filters: harmful sites" : undefined });
        if (harm) counts.set(c.tab, { ads: 0, trackers: 0, other: 1 });
        else if (site && on(site) && level() !== "off" && ready() && tab.url.includes("meridian")) counts.set(c.tab, { ads: 7, trackers: 4, other: 1 });
      }
      const state: BlockingState = { site, on: !site || on(site), level: level(), count: counts.get(c.tab) ?? { ads: 0, trackers: 0, other: 0 }, total: world.window.ghost ? { ads: 21, trackers: 13, other: 0 } : total, ready: ready(), failed: asked.get("rules") === "failed" ? "The file with the rules is damaged." : null };
      return state;
    }
    case "site": {
      const others = kept().filter((o) => !(c.site === o || c.site.endsWith(`.${o}`)));
      if (c.on) off.delete(c.site);
      else if (!c.lasting || world.window.ghost) off.add(c.site);
      if (!world.window.ghost) set({ "blocking.off": !c.on && c.lasting ? [...others, c.site] : others });
      for (const t of world.tabs.tabs) if (siteOf(t.url) === c.site && t.id === world.tabs.active) change(t.id, { loading: true }), setTimeout(() => change(t.id, { loading: false }), 600);
      return null;
    }
    case "open": {
      opened.add(siteOf(find(c.tab).url)!);
      return change(c.tab, { blocked: undefined }), null;
    }
    case "lists": return [...LISTS, ...(world.settings["blocking.annoyances"] ? [ANNOYANCES] : [])].map((l) => (ready() ? l : { ...l, rules: 0 }));
    case "check": return c.rules.flatMap((rule, i) => (/\$.*removeheader/.test(rule) ? [{ line: i + 1, why: "VANTA can't do “removeheader”" }] : /##\+js\(nothing/.test(rule) ? [{ line: i + 1, why: "there is no script called “nothing”" }] : []));
    case "renew": return new Promise((done) => setTimeout(() => {
      LISTS[2] = { ...LISTS[2]!, fetched: Date.now(), rules: 26131 };
      done({ new: ["uBlock filters"], failed: [{ name: "Liste AR", why: "The server didn't answer." }] });
    }, 500));
  }
});
Object.assign((globalThis as { stand?: object }).stand ?? {}, { stop });
