// The menus of tabs, folders and the list itself. An action on one of several picked tabs is for all of them.
import type { Folder } from "../api/gen/Folder";
import type { Tab } from "../api/gen/Tab";
import { call } from "../bridge";
import { line } from "../command/commands";
import { contextMenu, IconKey, isIcon, tell, toast, type Items } from "../controls";
import { activeSplit, isOwnPage, spaces, tabs, win } from "../state/store";
import * as act from "./act";
import { Colours, askIcon } from "./pick";
import { rowsOf } from "./rows";
import { later } from "./times";

const SHAPES = [["columns", "Side by side", "split"], ["rows", "One above the other", "splitRows"], ["mainLeft", "One large, two small", "splitMain"], ["grid", "Two by two", "splitGrid"]] as const;
const folderIcon = (f: Folder) => (isIcon(f.icon) ? f.icon : "folder");

const whenItems = (ids: readonly string[]): Items => later(new Date()).map(({ label, note, until }) => ({ label, note, icon: "clock", run: () => act.snooze(ids, until, `until ${label === "In three hours" ? note : `${label.replace(/^(At|Next|This|Tomorrow)/, (w) => w.toLowerCase())}, ${note}`}`) }));

/** Every folder of the Space, nested ones set in, without those in `not`. */
function folderItems(pick: (folder: string) => void, now: string | null | undefined, not: ReadonlySet<string> = new Set()): Items {
  const all = rowsOf(tabs.value, tabs.value.space, "all").filter((r) => r.kind === "folder");
  return all.filter((r) => !not.has(r.id) && !r.path.some((f) => not.has(f.id)))
    .map((r) => ({ label: `${"   ".repeat(r.depth)}${r.folder.name}`, icon: folderIcon(r.folder), color: act.colourOf(r.folder.color), on: r.id === now ? true : undefined, run: () => pick(r.id) }));
}
const spaceItems = (run: (space: string) => void): Items => spaces.value.filter((s) => s.id !== tabs.value.space).map((s) => ({ label: s.name, icon: isIcon(s.icon) ? s.icon : "space", color: s.color ?? undefined, run: () => run(s.id) }));

const ZOOMS = [0.25, 0.33, 0.5, 0.67, 0.75, 0.8, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2, 2.5, 3, 4, 5];
function Zoom({ id }: { id: string }) {
  const zoom = tabs.value.tabs.find((t) => t.id === id)?.zoom ?? 1;
  const to = (value: number | undefined) => value && act.send({ cmd: "zoom", tab: id, zoom: value });
  return (
    <>
      <span class="t-zoom">Zoom</span>
      <IconKey icon="zoomOut" label="Smaller" size="small" onClick={() => to(ZOOMS.findLast((z) => z < zoom - 0.005))} />
      <button type="button" class="t-zoom-now" data-tip="Back to 100%" onClick={() => to(1)}>{Math.round(zoom * 100)}%</button>
      <IconKey icon="zoomIn" label="Larger" size="small" onClick={() => to(ZOOMS.find((z) => z > zoom + 0.005))} />
    </>
  );
}

/** `where` the tabs are decides what the ones after this one are called. */
export function tabItems(id: string, where: "side" | "top" | "grid"): Items {
  const ids = act.meant(id), all = ids.flatMap((i) => act.tabOf(i) ?? []), first = act.tabOf(id);
  if (!first) return [];
  const many = ids.length > 1, n = act.count(ids.length), web = all.filter((t) => !isOwnPage(t.url));
  const list = tabs.value.tabs.filter((t) => t.space === first.space && t.snoozedUntil === null), loose = list.filter((t) => !t.pinned);
  const others = loose.filter((t) => !ids.includes(t.id)), behind = loose.slice(loose.findLastIndex((t) => ids.includes(t.id)) + 1);
  const pinned = all.every((t) => t.pinned), muted = all.every((t) => t.muted), folder = all.every((t) => t.folder === first.folder) ? first.folder : undefined;
  const split = tabs.value.splits.find((s) => s.tabs.includes(id)), front = activeSplit.value?.tabs ?? [tabs.value.active ?? ""], out = ids.filter((i) => !front.includes(i));
  const room = out.length > 0 && front.length + out.length <= 4 && !pinned, twice = copies(first);
  const moveTo = (place: Parameters<typeof act.move>[1]) => (act.move(ids, place), act.pickNone());
  return [
    !many && web.length > 0 && { label: first.loading ? "Stop loading" : "Reload", icon: first.loading ? "stop" : "reload", run: () => act.send(first.loading ? { cmd: "stop", tab: id } : { cmd: "reload", tab: id, hard: false }) },
    many && web.length > 0 && { label: `Reload ${n}`, icon: "reload", run: () => web.forEach((t) => act.send({ cmd: "reload", tab: t.id, hard: false })) },
    !many && { label: "Duplicate", icon: "copy", run: () => act.send({ cmd: "duplicate", tab: id }) },
    { label: pinned ? "Unpin" : many ? `Pin ${n}` : "Pin", icon: "pin", run: () => (act.pin(ids, !pinned), act.pickNone()) },
    web.length > 0 && { label: muted ? "Unmute" : many ? `Mute ${n}` : "Mute", icon: muted ? "sound" : "mute", run: () => act.mute(ids, !muted) },
    "-",
    !many && { label: "Rename", icon: "rename", keys: "F2", run: () => void (act.renaming.value = id) },
    !many && { label: "Change icon…", icon: "image", run: () => askIcon("Pick an icon for this tab", first.customIcon, "Use the site’s own", (icon) => act.send({ cmd: "setIcon", tab: id, icon })) },
    { label: many ? `Move ${n} to a folder` : "Move to a folder", icon: "folder", items: () => [
      { label: "New folder", icon: "folderAdd", run: () => tell(act.newFolder(ids, folder ?? null)) },
      "-",
      ...folderItems((to) => to !== folder && moveTo({ folder: to }), folder),
      "-",
      all.some((t) => t.folder) && { label: "Take out of the folder", icon: "up", run: () => moveTo({}) },
    ] },
    room && { label: many ? `Open ${n} beside this page` : "Open beside this page", icon: "split", items: () => SHAPES.filter(([shape]) => {
      const k = front.length + out.length;
      return k === 4 ? shape === "grid" : shape !== "grid" && (k === 3 || shape !== "mainLeft");
    }).map(([shape, label, icon]) => ({ label, icon, run: () => (act.splitWith(out, shape), act.pickNone()) })) },
    split && { label: "Split screen", icon: "split", items: () => splitItems(split.id, id) },
    spaces.value.length > 1 && !win.value?.ghost && { label: "Move to another Space", icon: "space", items: () => spaceItems((space) => moveTo({ space })) },
    list.length > ids.length && { label: many ? `Move ${n} to a new window` : "Move to a new window", icon: "window", run: () => act.send({ cmd: "detach", tabs: ids, x: null, y: null }) },
    "-",
    web.length > 0 && { label: many ? `Let ${n} sleep` : "Let it sleep", icon: "sleep", off: all.every((t) => t.life !== "awake" || act.isShown(t.id)), run: () => act.sleep(web.filter((t) => t.life === "awake" && !act.isShown(t.id)).map((t) => t.id)) },
    { label: many ? `Put ${n} away until` : "Put away until", icon: "clock", items: () => whenItems(ids) },
    !many && web.length > 0 && { label: "Zoom", row: <Zoom id={id} /> },
    "-",
    twice.length > 0 && !many && { label: `Close ${twice.length === 1 ? "the other copy" : `${twice.length} other copies`}`, run: () => act.close(twice) },
    others.length > 0 && { label: "Close other tabs", run: () => act.close(others.map((t) => t.id)) },
    behind.length > 0 && !pinned && where !== "grid" && { label: where === "side" ? "Close tabs below" : "Close tabs to the right", run: () => act.close(behind.map((t) => t.id)) },
    { ...line("tabs.reopen"), label: "Bring back closed tab", icon: "undo", off: !act.closed.value.length, run: () => act.reopen() },
    { label: many ? `Close ${n}` : "Close", icon: "close", keys: many ? undefined : (line("tabs.close") || undefined)?.keys, run: () => act.close(ids) },
  ];
}
/** Other tabs with the same page. */
const copies = (tab: Tab) => tabs.value.tabs.filter((t) => t.id !== tab.id && t.space === tab.space && t.url === tab.url && t.snoozedUntil === null && !isOwnPage(t.url)).map((t) => t.id);

/** What can be done with a split, for the page `tab` in it. */
export function splitItems(id: string, tab: string): Items {
  const split = tabs.value.splits.find((s) => s.id === id);
  if (!split) return [];
  const n = split.tabs.length, at = split.tabs.indexOf(tab);
  return [
    ...SHAPES.filter(([shape]) => (n === 4 ? shape === "grid" : n === 3 ? shape !== "grid" : shape === "columns" || shape === "rows"))
      .map(([shape, label, icon]) => ({ label, icon, one: true, on: split.shape === shape, run: () => split.shape !== shape && act.reshape(split, shape) })),
    "-",
    ...split.tabs.flatMap((other, i) => (other === tab ? [] : [{ label: n === 2 ? "Swap the pages" : `Swap with “${act.nameOf(act.tabOf(other)!)}”`, icon: (i > at ? "next" : "previous") as "next", run: () => act.swap(split, tab, other) }])),
    "-",
    { label: "Take this page out", icon: "external", run: () => act.leaveSplit(split, tab) },
    { label: "End split screen", icon: "stop", run: () => act.unsplit(split.id) },
  ];
}

export function folderMenu(folder: Folder): Items {
  const rows = rowsOf(tabs.value, folder.space, "all"), row = rows.find((r) => r.id === folder.id), held = row?.tabs ?? [], n = held.length;
  const save = (more: Partial<Folder>) => act.saveFolder({ ...folder, ...more }), ids = held.map((t) => t.id);
  const go = (place: { folder?: string | null; space?: string }) => act.send({ cmd: "moveFolder", folder: folder.id, place: { window: null, space: null, folder: null, before: null, pinned: false, ...place } });
  return [
    { label: "New tab in this folder", icon: "plus", run: () => act.open(null, { folder: folder.id }) },
    { label: "New folder in it", icon: "folderAdd", run: () => tell(act.newFolder([], folder.id)) },
    "-",
    { label: "Rename", icon: "rename", keys: "F2", run: () => void (act.renaming.value = folder.id) },
    { label: "Colour", row: <Colours value={folder.color} onPick={(color) => save({ color })} /> },
    { label: "Change icon…", icon: "image", run: () => askIcon("Pick an icon for this folder", folder.icon, "Use the plain folder", (icon) => save({ icon })) },
    { label: "Move to a folder", icon: "folder", items: () => [
      folder.parent !== null && { label: "Out of its folder", icon: "up", run: () => go({}) }, "-",
      ...folderItems((to) => go({ folder: to }), folder.parent, new Set([folder.id])),
    ] },
    spaces.value.length > 1 && !win.value?.ghost && { label: "Move to another Space", icon: "space", items: () => spaceItems((space) => go({ space })) },
    "-",
    n > 0 && { label: "Let its tabs sleep", icon: "sleep", run: () => act.sleep(held.filter((t) => t.life === "awake" && !act.isShown(t.id) && !t.audible && !isOwnPage(t.url)).map((t) => t.id)) },
    n > 0 && { label: "Put its tabs away until", icon: "clock", items: () => whenItems(ids) },
    "-",
    { label: n ? "Remove folder, keep its tabs" : "Remove folder", icon: "folder", run: () => act.removeFolder(folder, false) },
    n > 0 && { label: `Close folder and ${act.count(n)}`, icon: "close", run: () => act.removeFolder(folder, true) },
  ];
}

/** What closed or was put away, to bring back. */
export function backItems(): Items {
  const { value: gone } = act.closed, { value: put } = act.snoozed, until = (t: number) => new Date(t).toLocaleString(undefined, { weekday: "short", hour: "numeric", minute: "2-digit" });
  return [
    { label: "Closed", icon: "undo", off: !gone.length, items: () => gone.slice(0, 20).map((c) => ({
      label: c.title || c.url, icon: c.kind === "folder" ? "folder" : c.kind === "space" ? "space" : c.kind === "window" ? "window" : "page", note: c.tabs > 1 ? act.count(c.tabs) : undefined, run: () => act.reopen(c.id),
    })) },
    put.length > 0 && { label: "Put away", icon: "clock", items: () => put.map((t) => ({ label: act.nameOf(t), icon: "page", note: until(t.snoozedUntil!), run: () => act.send({ cmd: "snooze", tabs: [t.id], until: null }) })) },
  ];
}
function closeCopies() {
  tell(call<string[][], "tabs">("tabs", { cmd: "duplicates" }).then((groups) => {
    const extra = groups.flatMap((g) => g.slice(1)).filter((id) => act.tabOf(id)?.space === tabs.value.space);
    if (extra.length) act.close(extra, `Closed ${extra.length} ${extra.length === 1 ? "copy" : "copies"}`);
    else toast("No page is open twice");
  }));
}
/** The empty part of the list. */
export const listItems = (): Items => [
  line("tabs.new"),
  { label: "New folder", icon: "folderAdd", run: () => tell(act.newFolder()) },
  "-",
  ...backItems(),
  "-",
  { label: "Close pages that are open twice", run: closeCopies },
  { label: "Let all other tabs sleep", icon: "sleep", run: () => act.sleep(tabs.value.tabs.filter((t) => t.space === tabs.value.space && t.life === "awake" && !act.isShown(t.id) && !t.audible && !isOwnPage(t.url)).map((t) => t.id)) },
  "-",
  line("tabs.overview"), line("tabs.vertical"), line("tabs.narrow"),
];

export const tabMenu = (e: MouseEvent, id: string, where: "side" | "top" | "grid") => contextMenu(e, tabItems(id, where), "Tab");
