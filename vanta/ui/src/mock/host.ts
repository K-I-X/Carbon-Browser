// A stand-in for the Rust program, for working on the interface in an ordinary browser. Development only: `main.tsx`
// loads it only under `npm run dev`, and the build leaves it out.
import type { Boot } from "../api/gen/Boot";
import type { Place } from "../api/gen/Place";
import type { Tab } from "../api/gen/Tab";
import type { Areas, Host, Incoming } from "../bridge";

let hear: (message: Incoming) => void = () => {};
export const tell = (ev: string, data: unknown) => hear({ ev, data: structuredClone(data) });

const handlers: { [Area in keyof Areas]?: (args: Areas[Area]) => unknown } = {};
/** A feature's own stand-in: `answer("history", (c) => …)`. What it returns is the reply; throwing is an error reply. */
export function answer<Area extends keyof Areas>(area: Area, handler: (args: Areas[Area]) => unknown) {
  handlers[area] = handler as never;
}

let made = 0;
export const makeTab = (url: string, title: string, more: Partial<Tab> = {}): Tab => ({
  id: `t${++made}`, window: "w1", space: "s1", folder: null, url, title, name: null, icon: null, customIcon: null, pinned: false,
  life: "awake", loading: false, canBack: false, canForward: false, audible: false, muted: false, zoom: 1,
  security: url.startsWith("https:") ? "secure" : "local", camera: false, microphone: false, color: null,
  lastActive: Date.now(), snoozedUntil: null, ...more,
});

export const world: Boot = {
  version: "0.1.0", engine: "development", firstRun: false, settings: {},
  window: { id: "w1", ghost: false, focused: true, maximized: false, fullscreen: false, pageFullscreen: false, backdrop: false, reducedMotion: false, highContrast: false },
  tabs: { space: "s1", active: "t1", folders: [], splits: [], tabs: [makeTab("vanta://newtab", "New tab"), makeTab("https://en.wikipedia.org/wiki/Vantablack", "Vantablack")] },
};

const state = world.tabs;
const find = (id: string) => {
  const tab = state.tabs.find((t) => t.id === id);
  if (!tab) throw new Error("That tab is closed.");
  return tab;
};
const change = (id: string, to: Partial<Tab>) => tell("tabs.tab", Object.assign(find(id), to));
const all = () => tell("tabs.state", state);
const closed: Tab[] = [];

function put(tab: Tab, place: Place) {
  state.tabs = state.tabs.filter((t) => t !== tab);
  Object.assign(tab, { space: place.space ?? tab.space, folder: place.folder, pinned: place.pinned });
  const at = state.tabs.findIndex((t) => t.id === place.before);
  state.tabs.splice(at < 0 ? state.tabs.length : at, 0, tab);
}

function go(id: string, typed: string) {
  const url = typed.includes("://") ? typed : /^\S+\.\S+$/.test(typed) ? `https://${typed}` : `https://duckduckgo.com/?q=${encodeURIComponent(typed)}`;
  change(id, { url, title: url.replace(/^\w+:\/\//, ""), loading: true, canBack: true, security: url.startsWith("https:") ? "secure" : "local" });
  setTimeout(() => state.tabs.some((t) => t.id === id) && change(id, { loading: false }), 600);
}

answer("window", (c) => {
  if (c.cmd === "ready") return world;
  if (c.cmd === "toggleMaximize") world.window.maximized = !world.window.maximized;
  if (c.cmd === "toggleFullscreen") world.window.fullscreen = !world.window.fullscreen;
  if (c.cmd !== "layout") tell("window.state", world.window);
  return null;
});
answer("settings", (c) => {
  if (c.cmd === "list") return [];
  if (c.cmd === "set") world.settings[c.key] = c.value;
  tell("settings.changed", world.settings);
  return null;
});
answer("tabs", (c) => {
  switch (c.cmd) {
    case "open": {
      const tab = makeTab("vanta://newtab", "New tab");
      state.tabs.push(tab);
      if (c.place) put(tab, c.place);
      if (!c.background) state.active = tab.id;
      all();
      if (c.url) go(tab.id, c.url);
      return tab.id;
    }
    case "navigate": return go(c.tab, c.url);
    case "activate": find(c.tab); state.active = c.tab; return all();
    case "close": {
      const at = state.tabs.findIndex((t) => t.id === state.active);
      closed.push(...state.tabs.filter((t) => c.tabs.includes(t.id)));
      state.tabs = state.tabs.filter((t) => !c.tabs.includes(t.id));
      if (c.tabs.includes(state.active ?? "")) state.active = (state.tabs[at] ?? state.tabs.at(-1))?.id ?? null;
      return all();
    }
    case "reopen": {
      const tab = closed.pop();
      if (!tab) throw new Error("There is no closed tab to bring back.");
      state.tabs.push(tab);
      state.active = tab.id;
      return all();
    }
    case "move": for (const id of c.tabs) put(find(id), c.place); return all();
    case "reload": change(c.tab, { loading: true }); setTimeout(() => change(c.tab, { loading: false }), 600); return;
    case "stop": return change(c.tab, { loading: false });
    case "mute": return change(c.tab, { muted: c.on });
    case "pin": return change(c.tab, { pinned: c.on });
    case "rename": return change(c.tab, { name: c.name });
    case "setIcon": return change(c.tab, { customIcon: c.icon });
    case "zoom": return change(c.tab, { zoom: c.zoom });
    case "sleep": for (const id of c.tabs) change(id, { life: "asleep" }); return;
    case "split": state.splits = [...state.splits.filter((s) => s.id !== c.split.id), c.split]; return all();
    case "unsplit": state.splits = state.splits.filter((s) => s.id !== c.split); return all();
    case "saveFolder": {
      const folder = { ...c.folder, id: c.folder.id || `f${++made}` };
      state.folders = [...state.folders.filter((f) => f.id !== folder.id), folder];
      all();
      return folder.id;
    }
    default: throw new Error(`The stand-in can't do "${c.cmd}". Try it in the real program.`);
  }
});

export const mock: Host = {
  listen: (to) => void (hear = to),
  post: ({ id, area, args }) =>
    setTimeout(() => {
      try {
        const handler = handlers[area as keyof Areas] as ((args: unknown) => unknown) | undefined;
        if (!handler) throw new Error(`The stand-in has no "${area}".`);
        hear({ re: id, ok: structuredClone(handler(args) ?? null) });
      } catch (error) {
        hear({ re: id, err: (error as Error).message });
      }
    }),
};
