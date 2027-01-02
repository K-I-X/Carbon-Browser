// The commands that are only a message to the program, and what a tab can be told from Ctrl+K.
import type { Folder } from "../api/gen/Folder";
import type { Tab } from "../api/gen/Tab";
import type { TabsCmd } from "../api/gen/TabsCmd";
import { call } from "../bridge";
import { focusAddress } from "../address";
import { toast } from "../controls";
import { activeTab, tabs, win } from "../state/store";
import { addCommands, type NewCommand } from "./commands";
import { readTime, times } from "./time";

const send = (cmd: TabsCmd) => call("tabs", cmd);
/** The tab it is about, or the one in front. */
const tabOf = (about?: string): Tab | undefined => (about ? tabs.value.tabs.find((t) => t.id === about) : activeTab.value);
/** In the order they stand, without the other Spaces' and the snoozed ones. */
const row = () => tabs.value.tabs.filter((t) => t.space === tabs.value.space && !t.snoozedUntil);
const activate = (tab?: Tab) => tab && send({ cmd: "activate", tab: tab.id });
const step = (by: number) => {
  const all = row(), at = all.findIndex((t) => t.id === tabs.value.active);
  return activate(all.at((at + by) % all.length));
};
/** One place further among its neighbours: the tabs in the same folder, or the pinned ones. */
function shift(by: 1 | -1) {
  const tab = activeTab.value!, near = row().filter((t) => t.folder === tab.folder && t.pinned === tab.pinned), at = near.indexOf(tab), to = at + by;
  if (to < 0 || to >= near.length) return;
  return send({ cmd: "move", tabs: [tab.id], place: { window: null, space: tab.space, folder: tab.folder, pinned: tab.pinned, before: (by < 0 ? near[to] : near[to + 1])?.id ?? null } });
}
// The sizes `vanta/src/keys.rs` goes through.
const ZOOMS = [0.25, 0.33, 0.5, 0.67, 0.75, 0.8, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2, 2.5, 3, 4, 5];
const zoom = (way: 1 | -1) => {
  const tab = activeTab.value!, to = way > 0 ? ZOOMS.find((z) => z > tab.zoom + 0.005) : ZOOMS.findLast((z) => z < tab.zoom - 0.005);
  return to && send({ cmd: "zoom", tab: tab.id, zoom: to });
};
const own = () => !!activeTab.value?.url.startsWith("vanta://") && !activeTab.value.url.startsWith("vanta://search/");
const none = () => !activeTab.value;
const noPage = () => none() || own();
const folderPath = (folder: Folder): string => {
  const parent = tabs.value.folders.find((f) => f.id === folder.parent);
  return parent ? `${folderPath(parent)} / ${folder.name}` : folder.name;
};
const titleOf = (tab?: Tab) => tab?.name || tab?.title || "this tab";
const when = new Intl.DateTimeFormat(undefined, { weekday: "short", hour: "numeric", minute: "2-digit", day: "numeric", month: "short" });

/** To settings: this tab when it is a blank one, otherwise the tab that has them, otherwise a new one. */
export function openSettings(rest = "") {
  const url = `vanta://settings${rest && `/${rest}`}`, there = row().find((t) => t.url.startsWith("vanta://settings"));
  if (there) return send({ cmd: "activate", tab: there.id }).then(() => (rest ? send({ cmd: "navigate", tab: there.id, url }) : undefined));
  return activeTab.value?.url === "vanta://newtab" ? send({ cmd: "navigate", tab: activeTab.value.id, url }) : send({ cmd: "open", url, background: false, place: null });
}

/** What the program does all by itself. */
const program = (id: string, more: Omit<NewCommand, "id" | "run">): NewCommand => ({ id, ...more, run: () => call("keys", { cmd: "run", command: id }) });
const list: NewCommand[] = [
  { id: "tabs.new", icon: "plus", words: "open blank", run: () => send({ cmd: "open", url: null, background: false, place: null }) },
  { id: "tabs.close", icon: "close", off: none, run: (about) => send({ cmd: "close", tabs: [tabOf(about)!.id] }) },
  { id: "tabs.reopen", icon: "history", words: "undo closed restore", run: () => send({ cmd: "reopen", closed: null }) },
  { id: "tabs.next", icon: "next", run: () => step(1) },
  { id: "tabs.previous", icon: "previous", run: () => step(-1) },
  ...Array.from({ length: 8 }, (_, i): NewCommand => ({ id: `tabs.go${i + 1}`, quiet: true, run: () => activate(row()[i]) })),
  { id: "tabs.goLast", quiet: true, run: () => activate(row().at(-1)) },
  { id: "tabs.moveRight", icon: "right", off: none, run: () => shift(1) },
  { id: "tabs.moveLeft", icon: "left", off: none, run: () => shift(-1) },
  { id: "tabs.duplicate", icon: "copy", words: "clone copy", off: none, run: (about) => send({ cmd: "duplicate", tab: tabOf(about)!.id }) },
  { id: "tabs.pin", icon: "pin", on: () => !!activeTab.value?.pinned, off: none, run: (about) => send({ cmd: "pin", tab: tabOf(about)!.id, on: !tabOf(about)!.pinned }) },
  { id: "tabs.mute", icon: "mute", words: "sound silent volume", on: () => !!activeTab.value?.muted, off: none, run: (about) => send({ cmd: "mute", tab: tabOf(about)!.id, on: !tabOf(about)!.muted }) },
  { id: "window.new", icon: "window", run: () => call("window", { cmd: "new", ghost: false, url: null }) },
  { id: "window.ghost", icon: "ghost", words: "private incognito", run: () => call("window", { cmd: "new", ghost: true, url: null }) },
  { id: "window.close", icon: "close", words: "quit exit", run: () => call("window", { cmd: "close" }) },
  { id: "window.fullscreen", icon: "fullscreen", on: () => !!win.value?.fullscreen, run: () => call("window", { cmd: "toggleFullscreen" }) },
  { id: "page.back", icon: "back", off: () => !activeTab.value?.canBack, run: () => send({ cmd: "back", tab: activeTab.value!.id }) },
  { id: "page.forward", icon: "forward", off: () => !activeTab.value?.canForward, run: () => send({ cmd: "forward", tab: activeTab.value!.id }) },
  program("page.home", { icon: "home", off: none }),
  program("page.print", { icon: "print", words: "paper pdf", off: noPage }),
  program("page.save", { icon: "save", words: "download keep", off: noPage }),
  program("page.openFile", { icon: "folderOpen", words: "computer disk pdf picture" }),
  program("page.source", { icon: "code", words: "html", off: noPage }),
  program("page.devtools", { icon: "wrench", words: "inspect console developer", off: noPage }),
  { id: "page.reload", icon: "reload", words: "refresh", off: noPage, run: (about) => send({ cmd: "reload", tab: tabOf(about)!.id, hard: false }) },
  { id: "page.reloadHard", icon: "reload", words: "refresh cache", off: noPage, run: () => send({ cmd: "reload", tab: activeTab.value!.id, hard: true }) },
  { id: "page.zoomIn", icon: "zoomIn", words: "bigger larger", off: noPage, run: () => zoom(1) },
  { id: "page.zoomOut", icon: "zoomOut", words: "smaller", off: noPage, run: () => zoom(-1) },
  { id: "page.zoomReset", icon: "zoomOut", words: "zoom 100%", off: () => noPage() || Math.abs(activeTab.value!.zoom - 1) < 0.005, run: () => send({ cmd: "zoom", tab: activeTab.value!.id, zoom: 1 }) },
  { id: "address.focus", icon: "edit", words: "url", run: () => focusAddress() },
  { id: "address.search", icon: "search", run: () => focusAddress("? ") },
  { id: "settings.open", icon: "settings", words: "options preferences", run: () => openSettings() },
  {
    id: "tab.rename", title: "Rename this tab", group: "Tabs", icon: "rename", words: "name title", off: none,
    ask: (about) => {
      const tab = tabOf(about);
      return {
        title: "Rename this tab", text: tab?.name ?? tab?.title ?? "", hint: "A name of your own",
        items: (text) => [
          ...(text.trim() ? [{ id: "name", title: text.trim(), note: "the new name", icon: "rename" as const, verb: "rename it", run: () => send({ cmd: "rename", tab: tab!.id, name: text.trim() }) }] : []),
          ...(tab?.name ? [{ id: "own", title: tab.title, note: "the page's own title", icon: "reset" as const, verb: "use the page's title again", run: () => send({ cmd: "rename", tab: tab.id, name: null }) }] : []),
        ],
      };
    },
  },
  {
    id: "tab.folder", title: "Move this tab to a folder", group: "Tabs", icon: "folder", words: "group put", off: none,
    ask: (about) => {
      const tab = tabOf(about)!, to = (folder: string | null) => send({ cmd: "move", tabs: [tab.id], place: { window: null, space: tab.space, folder, before: null, pinned: false } });
      return {
        title: `Move “${titleOf(tab)}”`, hint: "A folder, or the name of a new one",
        items: (text) => {
          const all = tabs.value.folders.filter((f) => f.space === tab.space), name = text.trim();
          return [
            ...all.filter((f) => f.id !== tab.folder).map((f) => ({ id: f.id, title: folderPath(f), icon: "folder" as const, verb: "move it there", run: () => to(f.id) })),
            ...(name && !all.some((f) => f.name.toLowerCase() === name.toLowerCase()) ? [{ id: "new", title: name, note: "a new folder", icon: "folderAdd" as const, verb: "make the folder and move it there", run: async () => to(await call<string>("tabs", { cmd: "saveFolder", folder: { id: "", space: tab.space, parent: null, name, color: null, icon: null, collapsed: false } })) }] : []),
            ...(tab.folder && !name ? [{ id: "out", title: "Out of its folder", icon: "up" as const, verb: "take it out", run: () => to(null) }] : []),
          ];
        },
      };
    },
  },
  {
    id: "tab.snooze", title: "Snooze this tab until", group: "Tabs", icon: "clock", words: "later remind sleep", off: none,
    ask: (about) => {
      const tab = tabOf(about)!;
      const until = (at: number, title: string) => ({
        id: title, title, note: when.format(at), icon: "clock" as const, verb: "snooze it",
        run: () => send({ cmd: "snooze", tabs: [tab.id], until: at }).then(() => void toast({ text: `“${titleOf(tab)}” comes back`, note: when.format(at), icon: "clock", action: { label: "Undo", run: () => void send({ cmd: "snooze", tabs: [tab.id], until: null }) } })),
      });
      return {
        title: `Snooze “${titleOf(tab)}”`, hint: "20 min, tomorrow 9, fri 14:30",
        items: (text) => {
          const now = Date.now(), at = text.trim() ? readTime(text, now) : undefined;
          return at ? [until(at, text.trim())] : times(now).filter((t) => !text.trim() || t.title.toLowerCase().includes(text.trim().toLowerCase())).map((t) => until(t.until, t.title));
        },
      };
    },
  },
];
addCommands(list);
export { folderPath };
