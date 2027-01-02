// What can be done to tabs, folders and Spaces, in the words of the window. Everything is a message to the program; what it
// made of it comes back as an event.
import { computed, signal } from "@preact/signals";
import type { ClosedItem } from "../api/gen/ClosedItem";
import type { Folder } from "../api/gen/Folder";
import type { Place } from "../api/gen/Place";
import type { Split } from "../api/gen/Split";
import type { SplitShape } from "../api/gen/SplitShape";
import type { Tab } from "../api/gen/Tab";
import type { TabsCmd } from "../api/gen/TabsCmd";
import { call } from "../bridge";
import { tell, toast } from "../controls";
import { activeSplit, activeTab, spaces, tabs, win } from "../state/store";
import { even } from "../window/split";

export const send = (args: TabsCmd) => tell(call("tabs", args));
export const nameOf = (tab: Tab) => tab.name ?? (tab.title || tab.url.replace(/^https?:\/\/(www\.)?/, "") || "Untitled");
export const tabOf = (id: string) => tabs.peek().tabs.find((t) => t.id === id);
export const isShown = (id: string) => (activeSplit.peek()?.tabs ?? [tabs.peek().active]).includes(id);
export const count = (n: number, what = "tab") => `${n} ${what}${n === 1 ? "" : "s"}`;
const at = (more: Partial<Place> = {}): Place => ({ window: null, space: null, folder: null, before: null, pinned: false, ...more });

// --- several at once ---

/** The tabs picked with Ctrl and Shift, besides the one in front. Empty most of the time. */
export const picked = signal<ReadonlySet<string>>(new Set());
/** Where a selection with Shift starts. */
export const anchor: { id: string | null } = { id: null };
export const pickNone = () => void (picked.value.size && (picked.value = new Set()));
export function pick(ids: readonly string[], on = true) {
  const next = new Set(picked.value);
  // The tab in front is where a selection starts, as in a list of files.
  if (!next.size && on && tabs.value.active) next.add(tabs.value.active);
  for (const id of ids) on ? next.add(id) : next.delete(id);
  picked.value = next.size > 1 || !on ? next : new Set(ids.length ? next : []);
}
/** What an action on this tab is about: all the picked ones when it is one of them. In the order of the list. */
export const meant = (id: string) => (picked.value.has(id) ? tabs.value.tabs.filter((t) => picked.value.has(t.id)).map((t) => t.id) : [id]);
// Tabs that are gone, or in another Space now, aren't picked any more.
tabs.subscribe((now) => {
  const left = [...picked.peek()].filter((id) => now.tabs.some((t) => t.id === id && t.space === now.space));
  if (left.length !== picked.peek().size) picked.value = new Set(left.length > 1 ? left : []);
});

// --- tabs ---

export const open = (url: string | null = null, place?: Partial<Place>) => send({ cmd: "open", url, background: false, place: place ? at(place) : null });
export const activate = (tab: string) => (pickNone(), send({ cmd: "activate", tab }));
export const reopen = (closed: string | null = null) => send({ cmd: "reopen", closed });
export function close(ids: readonly string[], what?: string) {
  if (!ids.length) return;
  tell(call("tabs", { cmd: "close", tabs: [...ids] }).then(() => {
    // One closed tab is a Ctrl+Shift+T away and everybody knows that one; many at once may have been a slip of the hand.
    if (ids.length > 1) toast({ text: what ?? `Closed ${count(ids.length)}`, name: "closed", action: { label: "Undo", run: () => reopen() } });
  }));
}
export const sleep = (ids: readonly string[]) => send({ cmd: "sleep", tabs: [...ids] });
export const mute = (ids: readonly string[], on: boolean) => ids.forEach((tab) => send({ cmd: "mute", tab, on }));
export const pin = (ids: readonly string[], on: boolean) => send({ cmd: "move", tabs: [...ids], place: at({ pinned: on, before: on ? null : firstLoose(ids) }) });
/** An unpinned tab goes in front of the others, next to where it was. */
const firstLoose = (ids: readonly string[]) => tabs.value.tabs.find((t) => t.space === tabs.value.space && !t.pinned && !ids.includes(t.id))?.id ?? null;
export function snooze(ids: readonly string[], until: number, when: string) {
  tell(call("tabs", { cmd: "snooze", tabs: [...ids], until }).then(() =>
    toast({ text: ids.length === 1 ? "Tab put away" : `${count(ids.length)} put away`, note: when, icon: "clock", action: { label: "Undo", run: () => send({ cmd: "snooze", tabs: [...ids], until: null }) } })));
}
export const move = (ids: readonly string[], place: Partial<Place>) => send({ cmd: "move", tabs: [...ids], place: at(place) });

/** Their titles are changed in place, in the row itself. A tab's or a folder's id. */
export const renaming = signal<string | null>(null);

// --- folders ---

export const COLOURS = [["f1", "Amber"], ["f2", "Blue"], ["f3", "Green"], ["f4", "Rose"], ["f5", "Violet"], ["f6", "Red"], ["f7", "Teal"]] as const;
/** A folder's colour is the name of one of the theme's, or a colour of its own. */
export const colourOf = (colour: string | null | undefined) => (colour && /^#[0-9a-f]{6}$/i.test(colour) ? colour : COLOURS.some(([c]) => c === colour) ? `var(--${colour})` : "var(--ink2)");
export const folderOf = (id: string) => tabs.peek().folders.find((f) => f.id === id);
export const saveFolder = (folder: Folder) => send({ cmd: "saveFolder", folder });
export const fold = (folder: Folder, collapsed = !folder.collapsed) => saveFolder({ ...folder, collapsed });
/** A new folder around these tabs, with its name waiting to be typed. Without tabs it is empty. */
export async function newFolder(ids: readonly string[] = [], parent: string | null = null) {
  const used = tabs.value.folders.length, { space } = tabs.value;
  const id = await call<string, "tabs">("tabs", { cmd: "saveFolder", folder: { id: "", space, parent, name: "", color: COLOURS[used % COLOURS.length]![0], icon: null, collapsed: false } });
  if (ids.length) await call("tabs", { cmd: "move", tabs: [...ids], place: at({ folder: id, before: after(ids) }) });
  pickNone();
  renaming.value = id;
}
/** The tab behind these, so that a folder made of them stays where they were. */
function after(ids: readonly string[]) {
  const list = tabs.value.tabs.filter((t) => t.space === tabs.value.space && !t.pinned), first = list.findIndex((t) => ids.includes(t.id));
  return list.slice(Math.max(0, first)).find((t) => !ids.includes(t.id))?.id ?? null;
}
export function removeFolder(folder: Folder, closeTabs: boolean) {
  tell(call("tabs", { cmd: "removeFolder", folder: folder.id, closeTabs }).then(() => closeTabs && toast({ text: `Closed “${folder.name}” and its tabs`, name: "closed", action: { label: "Undo", run: () => reopen() } })));
}

// --- split ---

export const saveSplit = (split: Omit<Split, "id"> & { id?: string }) => send({ cmd: "split", split: { ...split, id: split.id ?? "" } });
/** Beside the page in front. With four there already, nothing. */
export function splitWith(ids: readonly string[], shape?: SplitShape) {
  const now = activeSplit.value, first = now?.tabs ?? (tabs.value.active ? [tabs.value.active] : []), all = [...new Set([...first, ...ids])].slice(0, 4);
  if (all.length < 2) return;
  const wanted = all.length === 4 ? "grid" : (shape ?? now?.shape ?? "columns");
  saveSplit({ id: now?.id, tabs: all, shape: wanted, at: even(wanted, all.length) });
}
export const reshape = (split: Split, shape: SplitShape) => saveSplit({ ...split, shape, at: even(shape, split.tabs.length) });
/** Two pages change places. */
export function swap(split: Split, a: string, b: string) {
  saveSplit({ ...split, tabs: split.tabs.map((t) => (t === a ? b : t === b ? a : t)) });
}
export const unsplit = (split: string) => send({ cmd: "unsplit", split });
/** Out of the split, but still open. */
export function leaveSplit(split: Split, tab: string) {
  const rest = split.tabs.filter((t) => t !== tab);
  if (rest.length < 2) return unsplit(split.id);
  const shape = rest.length === 3 ? "mainLeft" : split.shape === "rows" ? "rows" : "columns";
  saveSplit({ ...split, tabs: rest, shape, at: even(shape, rest.length) });
}
/** The split key: a page beside this one to choose what goes there, or back to one. */
export async function toggleSplit() {
  const now = activeSplit.value, front = activeTab.value;
  if (now) return unsplit(now.id);
  if (!front) return;
  const beside = await call<string, "tabs">("tabs", { cmd: "open", url: null, background: true, place: at({ space: front.space, folder: front.folder, pinned: front.pinned }) });
  await call("tabs", { cmd: "split", split: { id: "", tabs: [front.id, beside], shape: "columns", at: [0.5] } });
  await call("tabs", { cmd: "activate", tab: beside });
}

// --- what can come back ---

export const closed = signal<ClosedItem[]>([]);
/** Tabs of this Space that are put away for later, the next one first. */
export const snoozed = computed(() => tabs.value.tabs.filter((t) => t.snoozedUntil !== null && t.space === tabs.value.space).sort((a, b) => a.snoozedUntil! - b.snoozedUntil!));
let asking = 0;
let before = -1;
tabs.subscribe(({ tabs: list }) => {
  if (list.length === before) return;
  before = list.length;
  clearTimeout(asking);
  asking = window.setTimeout(() => win.peek() && call<ClosedItem[], "tabs">("tabs", { cmd: "closed" }).then((list) => void (closed.value = list), (error: unknown) => console.error(error)), 120);
});

// --- Spaces ---

export const switchSpace = (space: string) => tell(call("spaces", { cmd: "switch", space }));
export function stepSpace(by: number) {
  const list = spaces.value, now = list.findIndex((s) => s.id === tabs.value.space);
  if (list.length > 1) switchSpace(list[(now + by + list.length) % list.length]!.id);
}
export function removeSpace(id: string) {
  const space = spaces.value.find((s) => s.id === id)!, held = tabs.value.tabs.filter((t) => t.space === id).length;
  tell(call("spaces", { cmd: "remove", space: id }).then(() => toast({ text: `Removed “${space.name}”`, note: held ? `and closed ${count(held)}` : undefined, name: "closed", action: { label: "Undo", run: () => reopen() } })));
}
