// What Ctrl+K finds by itself: open tabs, commands, settings and Spaces.
import { computed } from "@preact/signals";
import type { Def } from "../api/gen/Def";
import type { Tab } from "../api/gen/Tab";
import { call } from "../bridge";
import { isIcon } from "../controls";
import { kept, spaces, tabs } from "../state/store";
import { attempt, defs, keep, set } from "../settings/change";
import { sectionOf } from "../settings/sections";
import { commands, run, type Ask } from "./commands";
import { folderPath, openSettings } from "./own";
import { addSource, type Entry } from "./sources";
import { worth } from "./count.ts";
import { used } from "./learn";


const site = (url: string) => url.replace(/^\w+:\/\/(www\.)?/, "").split(/[/?#]/)[0]!;
function tabEntry(tab: Tab): Entry {
  const { active, space, folders } = tabs.value, folder = folders.find((f) => f.id === tab.folder), other = tab.space !== space ? spaces.value.find((s) => s.id === tab.space) : undefined;
  const title = tab.name || tab.title || site(tab.url), isActive = tab.id === active;
  return {
    id: `tab:${tab.id}`, title, note: [site(tab.url), folder && folderPath(folder), other?.name, tab.snoozedUntil && "snoozed"].filter(Boolean).join(", "), words: tab.name ? tab.title : "",
    icon: tab.url.startsWith("vanta://") ? "dial" : "page", site: tab.icon, last: tab.lastActive, verb: isActive ? "stay here" : "switch to tab",
    run: () => call("tabs", tab.snoozedUntil ? { cmd: "snooze", tabs: [tab.id], until: null } : { cmd: "activate", tab: tab.id }),
    more: [
      ...(!isActive && active && !other && !tab.snoozedUntil ? [{ keys: "Ctrl+Enter", label: "open beside this page", run: () => beside(active, tab.id) }] : []),
      { keys: "Alt+C", label: "close it", stays: true, run: () => call("tabs", { cmd: "close", tabs: [tab.id] }) },
    ],
  };
}
/** Into the split that is on screen when there is room, otherwise a new one of two. */
function beside(active: string, tab: string) {
  const split = tabs.value.splits.find((s) => s.tabs.includes(active));
  return split?.tabs.includes(tab) ? call("tabs", { cmd: "activate", tab })
    : call("tabs", { cmd: "split", split: split && split.tabs.length < 4 ? { ...split, tabs: [...split.tabs, tab], shape: split.tabs.length === 3 ? "grid" : split.shape, at: [] } : { id: "", tabs: [active, tab], shape: "columns", at: [0.5] } });
}
const tabEntries = computed(() => tabs.value.tabs.map(tabEntry));
addSource({
  id: "tabs", name: "Open tabs", sign: "@", most: 5, entries: () => tabEntries.value,
  // The ones before this one: where a person most often wants to go back to.
  first: () => tabEntries.value.filter((e) => e.id !== `tab:${tabs.value.active}`).toSorted((a, b) => b.last! - a.last!).slice(0, 5),
});

const commandEntries = computed(() => commands.value.filter((c) => !c.quiet && c.id !== "command.open" && !c.off?.()).map((c): Entry => ({
  id: `command:${c.id}`, title: c.title, note: undefined, words: `${c.group} ${c.words ?? ""}`, icon: c.icon ?? "command", keys: c.keys[0], on: c.on?.(), learn: c.id, verb: c.on ? (c.on() ? "turn it off" : "turn it on") : c.ask ? "go on" : "do it",
  ...(c.ask ? { ask: () => c.ask!() } : { run: () => run(c.id) }),
})));
/** Until something was used more often. */
const START = ["tabs.new", "tabs.reopen", "window.ghost", "tab.snooze", "settings.open"];
addSource({
  id: "commands", name: "Commands", sign: ">", most: 6, entries: () => commandEntries.value,
  first: () => {
    const now = Date.now(), value = (e: Entry) => worth(used(), e.learn!, now) + (START.includes(e.learn!) ? 30 - START.indexOf(e.learn!) : 0);
    return commandEntries.value.filter((e) => value(e) > 0).sort((a, b) => value(b) - value(a)).slice(0, 5);
  },
});

/** A setting with a few values can be changed right there, and shows what it does while one goes through them. */
const choose = (def: Def & { kind: { type: "choice" } }): Ask => ({
  title: def.title, hint: def.description,
  items: (text) => def.kind.options.filter((o) => o.label.toLowerCase().includes(text.trim().toLowerCase())).map((o): Entry => ({
    id: o.value, title: o.label, icon: "settings", on: (kept.value[def.key] ?? def.default) === o.value, verb: "choose it",
    show: (on) => attempt(on ? { ...(/^appearance\.theme$/.test(def.key) && { "appearance.followWindows": false }), [def.key]: o.value } : null), run: () => keep({ [def.key]: o.value }, { undo: true, words: `${def.title}: ${o.label}` }),
  })),
});
const open = (def: Def) => openSettings(def.key.replace(".", "/"));
const settingEntries = computed(() => defs.value.map((def): Entry => {
  const { kind } = def, now = kept.value[def.key] ?? def.default, more = [{ keys: "Ctrl+Enter", label: "show it in the settings", run: () => open(def) }];
  const base = { id: `setting:${def.key}`, title: def.title, words: `${def.group} ${def.words} ${def.description}`, icon: sectionOf(def.section).icon, learn: def.key };
  if (kind.type === "toggle") return { ...base, note: `${sectionOf(def.section).title}, ${now ? "on" : "off"}`, on: now === true, verb: now ? "turn it off" : "turn it on", stays: true, run: () => set(def.key, now !== true), more };
  if (kind.type === "choice") return { ...base, note: `${sectionOf(def.section).title}, ${kind.options.find((o) => o.value === now)?.label ?? ""}`, verb: "choose", ask: () => choose(def as Parameters<typeof choose>[0]), more };
  return { ...base, note: sectionOf(def.section).title, verb: "open it in the settings", run: () => open(def) };
}));
addSource({ id: "settings", name: "Settings", most: 4, entries: () => settingEntries.value });

const spaceEntries = computed(() => spaces.value.filter((s) => s.id !== tabs.value.space).map((s): Entry => ({
  id: `space:${s.id}`, title: s.name, icon: isIcon(s.icon) ? s.icon : "space", color: s.color ?? undefined, learn: `space ${s.id}`, words: "space", verb: "go to this Space", run: () => call("spaces", { cmd: "switch", space: s.id }),
})));
addSource({ id: "spaces", name: "Spaces", most: 3, entries: () => spaceEntries.value, first: () => spaceEntries.value.slice(0, 4) });
