// Carrying tabs and folders: one set of rules for every list they stand in. What is carried, where it would go, and the
// card in the hand.
import { computed, signal } from "@preact/signals";
import { render } from "preact";
import type { Folder } from "../api/gen/Folder";
import type { Tab } from "../api/gen/Tab";
import { call } from "../bridge";
import { Icon, isIcon, tell } from "../controls";
import { follow, modal, preview } from "../layout";
import type { SortWish, TargetWish } from "../motion";
import { isOwnPage, tabs } from "../state/store";
import * as act from "./act";
import { landing, pinsOf, rowsOf, type Row } from "./rows";
import { TabIcon } from "./Tab";

/** What is in the hand: the row it was lifted by, and every tab that goes with it. */
interface Carried {
  id: string;
  kind: Row["kind"];
  tabs: string[];
}
export const carrying = signal<Carried | null>(null);
/** The tabs in the hand, when they can become a page: not for a folder or a whole split. */
export const carriedTabs = computed(() => (carrying.value?.kind === "tab" ? carrying.value.tabs : []));
/** What letting go here would do, in two or three words under the card. Empty where the gap in the list says it. */
export const goal = signal("");
/** Is the card over the page area? Then it shows its page. */
const overPage = signal(false);

const now = () => tabs.peek();
const find = (id: string): Row | undefined => [...pinsOf(now(), now().space), ...rowsOf(now(), now().space, "all")].find((r) => r.id === id);
/** Is this row in the hand as well, or inside a folder that is? It makes no gap of its own. */
export const isAlong = (row: Row, held: Carried | null) => !!held && row.id !== held.id && (held.kind === "folder" ? row.path.some((f) => f.id === held.id) : row.kind === "tab" && held.tabs.includes(row.id));

let hand = { x: 0, y: 0 };
addEventListener("pointermove", (e) => void (hand = { x: e.clientX, y: e.clientY }), { capture: true, passive: true });
/** One folder is this much further in. */
export const INDENT = 16;
/** How many folders deep the hand points. With the keyboard, as far out as it can. */
const deep = (list: HTMLElement | null | undefined) => (document.documentElement.dataset.carrying === "pointer" && list ? Math.round((hand.x - list.getBoundingClientRect().left - 34) / INDENT) : 0);

/** Where it would go now, for the picture of it: a row's place and how far in. */
export const spot = signal<{ top: number; height: number; depth: number; folder: string | null } | null>(null);
/** Finds the gap the rows have opened, as it is seen. */
function look(list: HTMLElement) {
  const own = list.getBoundingClientRect(), all = [...list.querySelectorAll<HTMLElement>(":scope > .t-row")].filter((r) => !r.dataset.leaving);
  const rows = all.filter((r) => r.dataset.carried === undefined).map((r) => ({ id: r.dataset.id!, top: r.getBoundingClientRect().top - own.top, height: r.offsetHeight }));
  const height = all.find((r) => r.dataset.carried !== undefined)?.offsetHeight ?? rows[0]?.height ?? 32;
  let at = -1, most = height * 0.6, top = 0, end = 0;
  rows.forEach((r, i) => {
    if (r.top - end > most) (at = i), (most = r.top - end), (top = end);
    end = Math.max(end, r.top + r.height);
  });
  if (at < 0 && all.length > rows.length) (at = rows.length), (top = end);
  if (at < 0) return null;
  const order = new Map(rowsOf(now(), now().space).map((r) => [r.id, r])), goal = landing(rows.flatMap((r) => order.get(r.id) ?? []), at, deep(list));
  return { top: top + (at ? 1 : 0), height, depth: goal.depth, folder: goal.folder };
}

const go = (held: Carried, folder: string | null, before: string | null, pinned = false) =>
  held.kind === "folder" ? call("tabs", { cmd: "moveFolder", folder: held.id, place: { window: null, space: null, folder, before, pinned: false } })
    : call("tabs", { cmd: "move", tabs: held.tabs, place: { window: null, space: null, folder, before, pinned } });
const said = <T,>(work: Promise<T>) => (tell(work), work);

/** Ends that the whole window is the interface's. Outside the wish, which is a new one after every draw. */
let release: (() => void) | undefined;

/** Among the cards of the overview a tab goes where its nearer neighbour is: into the same folder, or among the pinned. */
function amongCards(held: Carried, list: HTMLElement | null, before: string | null) {
  const cards = [...(list?.querySelectorAll<HTMLElement>(".t-pic") ?? [])].filter((c) => c.dataset.carried === undefined && c.dataset.leaving === undefined), at = cards.findIndex((c) => c.dataset.id === before);
  const next = cards[at], last = at < 0 ? cards.at(-1) : cards[at - 1];
  const away = (card: HTMLElement | undefined) => {
    const box = card?.getBoundingClientRect();
    return box ? Math.hypot(box.x + box.width / 2 - hand.x, box.y + box.height / 2 - hand.y) : Infinity;
  };
  const near = act.tabOf((away(last) < away(next) ? last : next)?.dataset.id ?? "");
  return go(held, near?.folder ?? null, before, near?.pinned);
}

/** A list of tabs that gives and takes. `pins`: of the pinned ones. */
export function carryWish(list: () => HTMLElement | null, axis: SortWish["axis"], pins: boolean, scroll?: () => HTMLElement | null): SortWish {
  return {
    items: axis === "both" && !pins ? ".t-pic" : ".t-row", axis, group: "tabs", scroll,
    id: (row) => row.dataset.id!,
    name: (row) => row.dataset.name ?? "",
    can: (row) => !row.querySelector("input"),
    card(row) {
      const shell = document.createElement("div"), held = find(row.dataset.id!);
      if (held) render(<Card row={held} count={held.kind === "tab" ? act.meant(held.id).length : 1} wide={axis === "y" ? Math.min(264, Math.max(200, row.offsetWidth)) : 232} />, shell);
      return shell;
    },
    lifted(id) {
      const row = find(id);
      if (!row) return;
      release?.();
      release = modal();
      carrying.value = { id, kind: row.kind, tabs: row.kind === "tab" ? act.meant(id) : row.tabs.map((t) => t.id) };
      follow(() => {
        const element = document.elementFromPoint(hand.x, hand.y);
        overPage.value = !!carrying.peek() && !!element?.closest(".w-stage, .w-pane, .t-over");
        const home = list();
        const next = carrying.peek() && home && !pins && axis === "y" && document.documentElement.dataset.carrying !== "landing" ? look(home) : null;
        if (JSON.stringify(next) !== JSON.stringify(spot.peek())) spot.value = next;
        return carrying.peek() !== null;
      });
    },
    drop(id, before) {
      const held = carrying.peek();
      if (!held || held.id !== id) return;
      if (axis === "both" && !pins) return said(amongCards(held, list(), before));
      const all = pins ? pinsOf(now(), now().space) : rowsOf(now(), now().space), free = all.filter((r) => r.id !== id && !isAlong(r, held));
      const at = before === null ? free.length : free.findIndex((r) => r.id === before);
      if (pins) return held.kind === "folder" ? undefined : said(go(held, null, free[at]?.tabs[0]!.id ?? null, true));
      const to = landing(free, at, axis === "y" ? deep(list()) : 9);
      return said(go(held, to.folder, to.before));
    },
    outside(_id, x, y) {
      const held = carrying.peek();
      if (!held || held.kind === "folder" || (x >= 0 && y >= 0 && x < innerWidth && y < innerHeight)) return;
      // In the program's measure: pixels of the whole screen.
      const at = (n: number) => Math.round(n * devicePixelRatio);
      return said(call("tabs", { cmd: "detach", tabs: held.tabs, x: at(screenX + x), y: at(screenY + y) }));
    },
    ended() {
      release?.();
      carrying.value = spot.value = null;
      overPage.value = false;
      goal.value = "";
      act.pickNone();
    },
  };
}

/** A folder's line takes things in, and opens when they wait over it. */
export const folderTarget = (id: string): TargetWish => ({
  wait: 480,
  enter: () => void (goal.value = `Into ${act.folderOf(id)?.name ?? "the folder"}`),
  leave: () => void (goal.value = ""),
  name: `Into the folder ${act.folderOf(id)?.name ?? ""}`,
  takes: () => {
    const held = carrying.peek();
    return !!held && held.id !== id && !(held.kind === "folder" && find(id)?.path.some((f) => f.id === held.id));
  },
  open: () => {
    const folder = act.folderOf(id);
    if (folder?.collapsed) act.fold(folder, false);
  },
  drop: () => {
    const held = carrying.peek(), row = find(id);
    if (!held || !row) return;
    const last = row.tabs.at(-1), list = now().tabs, next = last && list[list.indexOf(last) + 1];
    return said(go(held, id, next?.id ?? null));
  },
});
export const spaceTarget = (space: string, name: string): TargetWish => ({
  name: `Into the Space ${name}`,
  takes: () => !!carrying.peek() && space !== now().space,
  enter: () => void (goal.value = `Into ${name}`),
  leave: () => void (goal.value = ""),
  wait: 700,
  drop: () => {
    const held = carrying.peek(), place = { window: null, space, folder: null, before: null, pinned: false };
    if (held) return said(held.kind === "folder" ? call("tabs", { cmd: "moveFolder", folder: held.id, place }) : call("tabs", { cmd: "move", tabs: held.tabs, place }));
    return;
  },
});

const folderIcon = (f: Folder) => (isIcon(f.icon) ? f.icon : f.collapsed ? "folder" : "folderOpen");
function Card({ row, count, wide }: { row: Row; count: number; wide: number }) {
  const tab = row.tabs[0];
  return (
    <div class="t-card" style={{ width: `${wide}px` }} data-page={(row.kind === "tab" && overPage.value) || undefined}>
      <div class="t-card-head">
        {row.kind === "folder" ? <span style={{ color: act.colourOf(row.folder.color) }}><Icon name={folderIcon(row.folder)} size={18} /></span> : row.tabs.map((t) => <TabIcon key={t.id} tab={t} size={18} />)}
        <b class="cut" dir="auto">{row.kind === "folder" ? row.folder.name : row.kind === "split" ? row.tabs.map(act.nameOf).join(" + ") : act.nameOf(tab!)}</b>
        {count > 1 && <em>{count}</em>}
      </div>
      {goal.value && <span class="t-card-goal">{goal.value}</span>}
      {row.kind === "tab" && overPage.value && <div class="t-card-page"><Picture tab={tab!} /></div>}
    </div>
  );
}

/** A tab's page, small: running while it is awake, its last picture while it sleeps, and nothing when it is on the screen
 * already or is one of VANTA's own. */
export function Picture({ tab, live = true, on = false }: { tab: Tab; live?: boolean; /** The page area is hidden now, so the page in front can be here too. */ on?: boolean }) {
  const own = isOwnPage(tab.url);
  if (!own && live && tab.life === "awake" && !tab.trouble && (on || !act.isShown(tab.id))) return <div class="t-live" ref={preview(tab.id)} />;
  return (
    <div class="t-still" data-life={own ? undefined : tab.life}>
      <TabIcon tab={tab} size={24} />
      {!own && <img key={tab.life} src={`https://vanta.ui/thumb/${tab.id}`} alt="" draggable={false} onError={(e) => e.currentTarget.remove()} />}
    </div>
  );
}
