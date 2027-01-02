// What the window and its tabs can do by name: shortcuts, menus, Ctrl+K and the toolbar all find it here.
import { signal } from "@preact/signals";
import { addCommands, line } from "../command/commands";
import { tell, toast, type Items } from "../controls";
import { call } from "../bridge";
import { set } from "../settings";
import { activeSplit, isOwnPage, spaces, tabs } from "../state/store";
import * as act from "../tabs/act";
import { backItems } from "../tabs/menus";
import { leaveOverview } from "../tabs/Overview";
import { atTop, immersive, overview, side, sideNow, type SideState } from "./frame";
import { editSpace } from "./Spaces";

/** Opens the menu behind the V, from the keyboard. The V puts it here. */
export const logo: { open?: () => void } = {};
/** The field that finds a tab, in the list at the side. */
export const filtering = signal(false);

const toSide = () => (atTop.value ? set("tabs.layout", "vertical") : undefined);
async function arrange(to: SideState | "top") {
  if (to === "top") return void set("tabs.layout", "horizontal");
  await toSide();
  side.set(to);
}
const isAt = (what: SideState | "top") => (what === "top" ? atTop.value : !atTop.value && (side.value === what || (what === "narrow" && side.value === "pinned")));

async function closeCopies() {
  const groups = await call<string[][], "tabs">("tabs", { cmd: "duplicates" }), extra = groups.flatMap((g) => g.slice(1)).filter((id) => act.tabOf(id)?.space === tabs.value.space);
  if (extra.length) act.close(extra, `Closed ${extra.length} ${extra.length === 1 ? "copy" : "copies"}`);
  else toast("No page is open twice");
}
const restful = () => tabs.value.tabs.filter((t) => t.space === tabs.value.space && t.life === "awake" && !act.isShown(t.id) && !t.audible && !isOwnPage(t.url)).map((t) => t.id);

addCommands([
  { id: "tabs.overview", title: "All tabs", group: "Tabs", icon: "grid", words: "overview grid expose", on: () => overview.value, run: () => void (overview.value ? leaveOverview() : (overview.value = true)) },
  { id: "tabs.search", title: "Find a tab", group: "Tabs", icon: "filter", words: "search filter", run: () => void (atTop.value || sideNow.value !== "wide" ? (overview.value = true) : (filtering.value = true)) },
  { id: "tabs.split", title: "Split screen", group: "Tabs", icon: "split", words: "side by side two", on: () => !!activeSplit.value, off: () => !tabs.value.active, run: () => act.toggleSplit() },
  { id: "tabs.vertical", title: "Tabs at the side", group: "Tabs", icon: "tabsSide", words: "vertical sidebar top layout", on: () => !atTop.value, run: () => void set("tabs.layout", atTop.value ? "vertical" : "horizontal") },
  { id: "tabs.narrow", title: "Narrow sidebar", group: "Tabs", icon: "sidebar", words: "rail icons collapse compact", on: () => isAt("narrow"), off: () => atTop.value, run: () => side.set(isAt("narrow") ? "wide" : "narrow") },
  { id: "tabs.hide", title: "Hide the sidebar", group: "Tabs", icon: "eyeOff", words: "tabs collapse", on: () => isAt("hidden"), off: () => atTop.value, run: () => side.set(isAt("hidden") ? "wide" : "hidden") },
  { id: "tabs.newFolder", title: "New folder", group: "Tabs", icon: "folderAdd", words: "group", run: () => act.newFolder([...act.picked.value]) },
  { id: "tabs.closeCopies", title: "Close pages that are open twice", group: "Tabs", icon: "copy", words: "duplicates", run: closeCopies },
  { id: "tabs.restOthers", title: "Let all other tabs sleep", group: "Tabs", icon: "sleep", words: "memory suspend", off: () => !restful().length, run: () => act.sleep(restful()) },
  { id: "window.immersive", title: "Only the page", group: "Window", icon: "monitor", words: "immersive hide bars clean focus", on: () => immersive.value, run: () => {
    immersive.set(!immersive.value);
    if (immersive.value) toast({ text: "Only the page", note: "The bars come when the mouse is at the top edge", name: "immersive", action: { label: "Undo", run: () => immersive.set(false) } });
  } },
  { id: "menu.open", title: "VANTA’s menu", group: "Window", icon: "menu", quiet: true, run: () => logo.open?.() },
  { id: "spaces.next", title: "Next Space", group: "Spaces", icon: "next", off: () => spaces.value.length < 2, run: () => act.stepSpace(1) },
  { id: "spaces.previous", title: "Previous Space", group: "Spaces", icon: "previous", off: () => spaces.value.length < 2, run: () => act.stepSpace(-1) },
  { id: "spaces.new", title: "New Space", group: "Spaces", icon: "space", run: () => editSpace() },
]);

const layoutItems = (): Items => {
  const one = (label: string, icon: "tabsTop", what: SideState | "top") => ({ label, icon, one: true, on: isAt(what), run: () => tell(arrange(what)) });
  return [one("Along the top", "tabsTop", "top"), one("At the side", "tabsSide" as "tabsTop", "wide"), one("At the side, icons only", "sidebar" as "tabsTop", "narrow"), one("Hidden until pointed at", "eyeOff" as "tabsTop", "hidden")];
};

/** VANTA's menu, in groups. A feature adds the ids of its commands: `addToMenu("library", "downloads.open")`. */
const groups = signal<Record<"new" | "library" | "page" | "vanta", string[]>>({
  new: ["tabs.new", "window.new", "window.ghost"],
  library: ["tabs.overview"],
  page: ["page.find", "page.print", "page.save", "window.immersive", "window.fullscreen"],
  vanta: ["command.open", "settings.open"],
});
export const addToMenu = (group: "new" | "library" | "page" | "vanta", ...ids: string[]) => void (groups.value = { ...groups.value, [group]: [...groups.value[group].filter((id) => !ids.includes(id)), ...ids] });
export const menuItems = (): Items => [
  ...groups.value.new.map((id) => line(id)), "-",
  ...groups.value.library.map((id) => line(id)), ...backItems(), "-",
  { label: "Tabs", icon: "tab", items: layoutItems }, ...groups.value.page.map((id) => line(id)), "-",
  ...groups.value.vanta.map((id) => line(id)), "-",
  line("window.close"),
];
