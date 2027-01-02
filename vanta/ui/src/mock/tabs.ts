// The stand-in's tabs, folders and splits. It keeps the same rules as `vanta-core/src/tabs`: pinned tabs first, the tabs
// of a folder together, of a split together, and the program says what the order is.
import type { ClosedItem } from "../api/gen/ClosedItem";
import type { Folder } from "../api/gen/Folder";
import type { Place } from "../api/gen/Place";
import type { Space } from "../api/gen/Space";
import type { Split } from "../api/gen/Split";
import type { Tab } from "../api/gen/Tab";
import { answer, tell } from "./link";
import { find, makeTab, newId, securityOf, world } from "./world";

const state = world.tabs;
/** The tab each Space shows. */
const actives = new Map<string, string>([[state.space, state.active!]]);
type Gone = { item: ClosedItem; tabs: Tab[]; folders: Folder[]; at: number; space?: { it: Space; at: number; active?: string; shown: boolean } };
const closed: Gone[] = [];

const folderOf = (id: string) => state.folders.find((f) => f.id === id);
const path = (id: string | null): string[] => {
  const f = id ? folderOf(id) : undefined;
  return f ? [...path(f.parent), f.id] : [];
};
const inside = (folder: string) => ({
  folders: state.folders.filter((f) => path(f.id).includes(folder)), tabs: state.tabs.filter((t) => path(t.folder).includes(folder)),
});
const splitOf = (tab: string) => state.splits.find((s) => s.tabs.includes(tab));

/** Everything in its place, whatever the command did. */
function tidy() {
  for (const t of state.tabs) if (t.pinned) t.folder = null;
  for (const s of state.splits) {
    const first = find(s.tabs[0]!);
    s.tabs = s.tabs.filter((id) => state.tabs.some((t) => t.id === id && t.space === first.space && t.folder === first.folder && t.pinned === first.pinned && !t.snoozedUntil)).slice(0, 4);
    const n = s.tabs.length;
    s.shape = n === 4 ? "grid" : n === 3 && s.shape === "grid" ? "mainLeft" : n === 2 && (s.shape === "grid" || s.shape === "mainLeft") ? "columns" : s.shape;
    const even = n === 3 && s.shape !== "mainLeft" ? [1 / 3, 2 / 3] : [0.5, 0.5], wanted = n === 2 ? 1 : 2;
    s.at = Array.from({ length: wanted }, (_, i) => Math.min(0.9, Math.max(0.1, s.at[i] ?? even[i]!)));
  }
  state.splits = state.splits.filter((s) => s.tabs.length > 1);
  const together = (tabs: Tab[], depth: number): Tab[] => {
    const groups = new Map<string, Tab[]>();
    for (const t of tabs) {
      const f = path(t.folder)[depth], key = f ?? splitOf(t.id)?.id ?? t.id;
      groups.set(key, [...(groups.get(key) ?? []), t]);
    }
    return [...groups].flatMap(([key, list]) => {
      const split = state.splits.find((s) => s.id === key);
      return folderOf(key) ? together(list, depth + 1) : split ? split.tabs.map(find) : list;
    });
  };
  const order = world.spaces.map((s) => s.id);
  state.tabs = [...Map.groupBy(state.tabs, (t) => `${order.indexOf(t.space)} ${t.pinned ? 0 : 1}`)].sort(([a], [b]) => (a < b ? -1 : 1)).flatMap(([, block]) => together(block, 0));
  const here = state.tabs.filter((t) => t.space === state.space && !t.snoozedUntil), wanted = actives.get(state.space);
  state.active = here.find((t) => t.id === wanted)?.id ?? here.toSorted((a, b) => b.lastActive - a.lastActive)[0]?.id ?? null;
  if (state.active) show(state.active);
}
function show(id: string) {
  const tab = find(id);
  state.space = tab.space;
  state.active = id;
  actives.set(tab.space, id);
  tab.snoozedUntil = null;
  tab.lastActive = Date.now();
  for (const other of splitOf(id)?.tabs ?? [id]) find(other).life = "awake";
}
export const all = () => (tidy(), tell("tabs.state", state));
/** A change inside one tab is sent alone. */
export const change = (id: string, to: Partial<Tab>) => {
  if (state.tabs.some((t) => t.id === id)) tell("tabs.tab", Object.assign(find(id), to));
};
const load = (id: string, ms = 900) => {
  change(id, { loading: true, life: "awake", trouble: undefined });
  setTimeout(() => state.tabs.some((t) => t.id === id) && change(id, { loading: false, security: securityOf(find(id).url) }), ms);
};

/** Out of their splits, and the next tab is chosen before they go. */
function leave(ids: string[]) {
  if (ids.includes(state.active ?? "")) {
    const list = state.tabs.filter((t) => t.space === state.space && !t.snoozedUntil && !t.pinned || t.id === state.active), at = list.findIndex((t) => t.id === state.active);
    const beside = splitOf(state.active!)?.tabs.find((t) => !ids.includes(t));
    const next = beside ?? [...list.slice(at + 1), ...list.slice(0, at).reverse()].find((t) => !ids.includes(t.id))?.id;
    if (next) actives.set(state.space, next);
  }
  for (const s of state.splits) s.tabs = s.tabs.filter((t) => !ids.includes(t));
  state.splits = state.splits.filter((s) => s.tabs.length);
}
function put(ids: string[], place: Partial<Place>, keep = false) {
  const moving = ids.map(find), rest = state.tabs.filter((t) => !ids.includes(t.id));
  const from = state.tabs.findIndex((t) => t.id === place.before), before = from < 0 ? undefined : state.tabs.slice(from).find((t) => !ids.includes(t.id));
  const space = (place.folder && folderOf(place.folder)?.space) || place.space;
  if (!keep) for (const s of state.splits) if (!s.tabs.every((t) => ids.includes(t))) s.tabs = s.tabs.filter((t) => !ids.includes(t));
  state.splits = state.splits.filter((s) => s.tabs.length);
  const at = before ? rest.indexOf(before) : rest.length;
  state.tabs = [...rest.slice(0, at), ...moving, ...rest.slice(at)];
  for (const t of moving) if (space) t.space = space;
}
function shut(tabs: Tab[], kind: ClosedItem["kind"], title: string, more: Partial<Gone> = {}) {
  const first = tabs[0];
  if (first) closed.push({ item: { id: newId("c"), at: Date.now(), kind, title, url: first.url, icon: first.icon, tabs: tabs.length }, tabs: structuredClone(tabs), folders: [], at: state.tabs.indexOf(first), ...more });
  leave(tabs.map((t) => t.id));
  state.tabs = state.tabs.filter((t) => !tabs.includes(t));
}
export function removeSpace(id: string) {
  const space = world.spaces.find((s) => s.id === id)!;
  shut(state.tabs.filter((t) => t.space === id), "space", space.name, { folders: state.folders.filter((f) => f.space === id), space: { it: space, at: world.spaces.indexOf(space), active: actives.get(id), shown: state.space === id } });
  state.folders = state.folders.filter((f) => f.space !== id);
  world.spaces.splice(world.spaces.indexOf(space), 1);
  if (state.space === id) state.space = world.spaces[0]!.id;
}
export const switchTo = (space: string) => (state.space = space);

function go(id: string, typed: string) {
  const url = /^[\w-]+:/.test(typed) ? typed : /^\S+\.\S+$/.test(typed) ? `https://${typed}` : `vanta://search/?q=${encodeURIComponent(typed)}`;
  const own = url.startsWith("vanta://") && !url.startsWith("vanta://search/");
  change(id, { url, title: own ? titleOf(url) : url.replace(/^\w+:\/\//, ""), icon: null, canBack: true, security: own ? "local" : "unknown" });
  if (!own) load(id);
}

/** The program calls its own pages by their first part. */
function titleOf(url: string) {
  const name = url.replace(/^vanta:\/\//, "").split("/")[0]!;
  return name === "newtab" ? "New tab" : name.charAt(0).toUpperCase() + name.slice(1);
}
answer("tabs", (c) => {
  switch (c.cmd) {
    case "open": {
      const tab = makeTab("vanta://newtab", "New tab", { space: c.place?.space ?? state.space, folder: c.place?.folder ?? null, pinned: !!c.place?.pinned, lastActive: Date.now() });
      const back = state.active;
      state.tabs.push(tab);
      if (c.place) put([tab.id], c.place);
      if (!c.background) show(tab.id);
      all();
      if (c.url) go(tab.id, c.url);
      if (back && c.background) actives.set(state.space, back);
      return tab.id;
    }
    case "navigate": return go(c.tab, c.url);
    case "activate": {
      const was = find(c.tab).life;
      show(c.tab);
      all();
      if (was === "unloaded") load(c.tab);
      return;
    }
    case "close": {
      const tabs = state.tabs.filter((t) => c.tabs.includes(t.id));
      shut(tabs, "tabs", tabs[0]?.name ?? tabs[0]?.title ?? "");
      if (!state.tabs.some((t) => t.space === state.space)) state.tabs.push(makeTab("vanta://newtab", "New tab", { space: state.space }));
      return all();
    }
    case "reopen": {
      const at = c.closed ? closed.findIndex((g) => g.item.id === c.closed) : closed.length - 1, [back] = closed.splice(at, 1);
      if (!back) throw new Error("There is nothing to bring back.");
      if (back.space) world.spaces.splice(back.space.at, 0, back.space.it), tell("spaces.changed", world.spaces);
      state.folders.push(...back.folders.filter((f) => !folderOf(f.id)));
      for (const t of back.tabs) if (t.folder && !folderOf(t.folder)) t.folder = null;
      state.tabs.splice(back.at < 0 ? state.tabs.length : back.at, 0, ...back.tabs);
      // As in the program: undo puts a Space back where it was, in the background if nobody was in it. Picked from the list, it is shown.
      if (back.space?.active) actives.set(back.space.it.id, back.space.active);
      if (!back.space || c.closed || back.space.shown) show(back.space?.active ?? back.tabs[0]!.id);
      return all();
    }
    case "duplicate": {
      const was = find(c.tab), copy = makeTab(was.url, was.title, { icon: was.icon, space: was.space, folder: was.folder, pinned: was.pinned, name: was.name });
      state.tabs.splice(state.tabs.indexOf(was) + 1, 0, copy);
      show(copy.id);
      all();
      return copy.id;
    }
    case "move":
      put(c.tabs, c.place);
      for (const t of c.tabs.map(find)) Object.assign(t, { folder: c.place.folder ?? null, pinned: !!c.place.pinned && !c.place.folder });
      return all();
    case "detach": {
      leave(c.tabs);
      state.tabs = state.tabs.filter((t) => !c.tabs.includes(t.id));
      return all();
    }
    case "back": change(c.tab, { canBack: false, canForward: true }); return load(c.tab, 300);
    case "forward": change(c.tab, { canBack: true, canForward: false }); return load(c.tab, 300);
    case "reload": return load(c.tab);
    case "stop": return change(c.tab, { loading: false });
    case "mute": return change(c.tab, { muted: c.on });
    case "pin": {
      Object.assign(find(c.tab), { pinned: c.on, folder: null });
      return all();
    }
    case "rename": return change(c.tab, { name: c.name?.trim() || null });
    case "setIcon": return change(c.tab, { customIcon: c.icon });
    case "zoom": return change(c.tab, { zoom: c.zoom });
    case "sleep":
      for (const id of c.tabs) {
        if (find(id).audible) throw new Error("This tab is playing sound, so it stays awake.");
        change(id, { life: "asleep" });
      }
      return;
    case "snooze":
      if (c.until !== null && c.until <= Date.now()) throw new Error("Pick a time that is still to come.");
      if (c.until !== null) leave(c.tabs);
      for (const id of c.tabs) Object.assign(find(id), { snoozedUntil: c.until, life: "asleep" });
      if (c.until === null) show(c.tabs[0]!);
      return all();
    case "split": {
      const split: Split = { ...c.split, id: c.split.id || newId("x") }, first = find(split.tabs[0]!), old = state.splits.find((s) => s.id === split.id);
      state.splits = state.splits.filter((s) => s !== old);
      for (const s of state.splits) s.tabs = s.tabs.filter((t) => !split.tabs.includes(t));
      state.splits = state.splits.filter((s) => s.tabs.length);
      if (old?.tabs.join() !== split.tabs.join()) {
        put(split.tabs.slice(1), { before: state.tabs[state.tabs.indexOf(first) + 1]?.id ?? null, space: first.space }, true);
        for (const t of split.tabs.map(find)) Object.assign(t, { folder: first.folder, pinned: first.pinned, snoozedUntil: null });
      }
      state.splits.push(split);
      if (!split.tabs.includes(state.active ?? "")) show(split.tabs[0]!);
      all();
      return split.id;
    }
    case "unsplit": state.splits = state.splits.filter((s) => s.id !== c.split); return all();
    case "saveFolder": {
      const folder = { ...c.folder, name: c.folder.name || "New folder", id: c.folder.id || newId("f"), space: c.folder.space || state.space }, at = state.folders.findIndex((f) => f.id === folder.id);
      if (at < 0) state.folders.push(folder);
      else state.folders[at] = folder;
      all();
      return folder.id;
    }
    case "removeFolder": {
      const { folders, tabs } = inside(c.folder), gone = folderOf(c.folder)!;
      if (c.closeTabs) {
        shut(tabs, "folder", gone.name, { folders });
        state.folders = state.folders.filter((f) => !folders.includes(f));
      } else {
        for (const x of [...state.folders.filter((f) => f.parent === gone.id)]) x.parent = gone.parent;
        for (const t of state.tabs) if (t.folder === gone.id) t.folder = gone.parent;
        state.folders = state.folders.filter((f) => f !== gone);
      }
      return all();
    }
    case "moveFolder": {
      const { folders, tabs } = inside(c.folder), moved = folderOf(c.folder)!;
      if (folders.some((f) => f.id === c.place.folder)) throw new Error("A folder can't go inside itself.");
      const space = (c.place.folder && folderOf(c.place.folder)?.space) || c.place.space || moved.space;
      put(tabs.map((t) => t.id), { ...c.place, folder: null, space });
      for (const f of folders) f.space = space;
      moved.parent = c.place.folder;
      state.folders = [...state.folders.filter((f) => f !== moved), moved];
      return all();
    }
    case "closed": return closed.map((g) => g.item).toReversed();
    case "duplicates": return [...Map.groupBy(state.tabs.filter((t) => !t.snoozedUntil && t.url !== "vanta://newtab"), (t) => t.url).values()].filter((g) => g.length > 1).map((g) => g.toSorted((a, b) => b.lastActive - a.lastActive).map((t) => t.id));
  }
});
tidy();

// Snoozed tabs come back by themselves.
setInterval(() => {
  const due = state.tabs.filter((t) => t.snoozedUntil && t.snoozedUntil <= Date.now());
  for (const t of due) t.snoozedUntil = null;
  if (due.length) all();
}, 1000);
