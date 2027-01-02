// The tabs along the top. Titles or nothing: the ones used last keep their words, the rest are icons.
import { signal } from "@preact/signals";
import { useEffect, useLayoutEffect, useRef } from "preact/hooks";
import { command, run } from "../command/commands";
import { contextMenu, IconKey, MenuKey, type Items } from "../controls";
import { drag, follow, noDrag } from "../layout";
import { PANEL, Spring, usePlate, useSort } from "../motion";
import { tabs } from "../state/store";
import { Captions } from "../window/Bar";
import { useRefs } from "../window/refs";
import * as act from "./act";
import { carrying, carryWish, isAlong } from "./carry";
import { cards } from "./hover";
import { keyDown, stopAt } from "./keys";
import { listItems } from "./menus";
import { pinsOf, rowsOf, type Row } from "./rows";
import { draw } from "./draw";
import { ACTIVE_LEAST, BARE, TITLED, widths } from "./strip";

const pen = document.createElement("canvas").getContext("2d")!;
/** How much room a folder's name needs, with its icon and its number. */
function folderWidth(name: string) {
  pen.font = "550 12.5px 'National Park', 'Segoe UI'";
  return Math.round(Math.min(140, pen.measureText(name).width) + 70);
}
/** The key for a new tab, and some bare bar behind it to take the window by. */
const PLUS = 32, FREE = 40, ALL = 30;

const hover = cards("below", 380);
const room = signal(800);
/** Every row's width now, and while it changes where it came from. Written by hand, so 200 tabs aren't drawn for it. */
let from = new Map<string, number>(), to = new Map<string, number>(), list: HTMLElement | null = null, settle = () => {};
const at = new Map<string, number>();
const stepping = () => step.moving;
const step: Spring = new Spring([1], { ...PANEL, damp: 1 }, ([p]) => {
  for (const row of list?.querySelectorAll<HTMLElement>(":scope > .t-row") ?? []) {
    const id = row.dataset.id!, goal = to.get(id);
    if (goal === undefined || row.dataset.leaving !== undefined) continue;
    const was = from.get(id) ?? goal, now = was + (goal - was) * p!;
    if (at.get(id) === now && row.style.width) continue;
    at.set(id, now);
    row.style.width = `${now}px`;
  }
  // The list measures its rows again when its own size changes, and when one tab takes what another gives it doesn't.
  if (list) list.style.paddingRight = list.style.paddingRight === "0.05px" ? "0.1px" : "0.05px";
  settle();
  follow(stepping);
}, 0.001);

const allItems = (): Items => {
  const { value: state } = tabs, rows = [...pinsOf(state, state.space), ...rowsOf(state, state.space, "all")];
  return [
    ...rows.slice(0, 60).flatMap((r) => (r.kind === "folder" ? [] : r.tabs.map((t) => ({ label: act.nameOf(t), one: true as const, on: t.id === state.active, note: r.path.map((f) => f.name).join(" / ") || undefined, run: () => act.activate(t.id) })))),
    "-", ...listItems(),
  ];
};

export function Strip() {
  const all = useRef<HTMLDivElement>(null), mid = useRef<HTMLDivElement>(null), inside = useRef(false), frozen = useRef(false), before = useRef(0);
  const { value: state } = tabs, held = carrying.value;
  const pins = pinsOf(state, state.space).filter((r) => !isAlong(r, held)), rows = rowsOf(state, state.space).filter((r) => !isAlong(r, held)), count = rows.length;
  // A tab that closes under the mouse must not bring another one's close key away from it.
  if (count < before.current && inside.current) frozen.current = true;
  else if (count > before.current) frozen.current = false;
  before.current = count;
  const wanted = (row: Row) => ({
    id: row.id, used: Math.max(...row.tabs.map((t) => t.lastActive), 0), active: row.id === state.active,
    fixed: row.kind === "folder" ? folderWidth(row.folder.name) : row.kind === "split" ? row.tabs.length * (row.tabs.some((t) => t.id === state.active) ? 108 : BARE) : undefined,
    extra: row.kind === "tab" && (row.tabs[0].audible || row.tabs[0].muted) ? 20 : 0,
  });
  const items = rows.map(wanted);
  const wide = frozen.current ? new Map(items.map((i) => [i.id, i.active ? Math.max(ACTIVE_LEAST, to.get(i.id) ?? 0) : (i.fixed ?? to.get(i.id) ?? BARE)])) : widths(items, room.value - pins.length * 36 - count * 2);

  const [silver, plate] = usePlate<HTMLDivElement>({ items: ".t-row", kind: "silver", follow: false });
  const [soft] = usePlate<HTMLDivElement>({ items: ".t-row" });
  useLayoutEffect(() => {
    settle = () => plate.current?.changed();
    if ([...wide].every(([id, w]) => to.get(id) === w) && wide.size === to.size) return;
    const fresh = !to.size;
    from = new Map([...wide].map(([id, w]) => [id, at.get(id) ?? (fresh ? w : Math.min(w, BARE))]));
    to = wide;
    for (const id of [...at.keys()]) if (!wide.has(id)) at.delete(id);
    step.jump([fresh ? 1 : 0]);
    step.to([1]);
  });
  const [sorts] = useSort<HTMLDivElement>({ ...carryWish(() => list, "x", false, () => all.current), fade: true });
  const [pinned] = useSort<HTMLDivElement>(carryWish(() => null, "x", true));
  const inner = useRefs<HTMLDivElement>(soft, silver), ref = useRefs<HTMLDivElement>((e) => ((list = e), () => void (list = null, to = new Map(), at.clear())), sorts), pinRef = useRefs<HTMLDivElement>(pinned, noDrag);
  useLayoutEffect(() => plate.current?.show(all.current!.querySelector<HTMLElement>(".t-row[data-on]")));
  useEffect(() => void (held || all.current!.querySelector(".t-row[data-on], .t-row[data-front]")?.scrollIntoView({ block: "nearest", inline: "nearest" })), [state.active, state.space]);
  useLayoutEffect(() => {
    const look = new ResizeObserver(([e]) => void (room.value = e!.contentRect.width - PLUS - FREE));
    look.observe(mid.current!);
    return () => look.disconnect();
  }, []);
  const waits = !pins.length && !!held && held.kind !== "folder", size = 16;
  return (
    <div class="t-strip" ref={drag} onContextMenu={(e) => (e.target as Element).closest("input, .t-row, .w-captions") || contextMenu(e, listItems(), "Tabs")}
      onPointerEnter={() => void (inside.current = true)} onPointerLeave={() => {
        inside.current = false;
        // Now they may take their room again.
        if (frozen.current) (frozen.current = false), (tabs.value = { ...tabs.value });
      }}>
      <div class="t-mid" ref={mid}>
        <div class="t-along" ref={all} {...hover} onWheel={(e) => {
          hover.onWheel();
          if (e.deltaY) all.current!.scrollLeft += e.deltaY;
        }}>
          <div class="t-all" ref={inner} role="tree" aria-orientation="horizontal" aria-label="Tabs" aria-multiselectable="true" onKeyDown={(e) => keyDown(e, "along")}>
            <div class="t-pins" ref={pinRef} role="group" aria-label="Pinned" data-waits={waits || undefined} data-empty={(!pins.length && !waits) || undefined}>{draw(pins, "top", size, stopAt(pins.map((r) => r.tabs.map((t) => t.id))), () => ({ pin: true }))}</div>
            <div class="t-list" role="group" ref={useRefs<HTMLDivElement>(ref, noDrag)}>
              {draw(rows, "top", size, stopAt(rows.map((r) => r.tabs.map((t) => t.id))), (row) => ({ bare: (wide.get(row.id) ?? 0) < TITLED && row.kind === "tab" }))}
            </div>
          </div>
        </div>
        <span ref={noDrag}><IconKey icon="plus" label="New tab" keys={command("tabs.new")?.keys[0]} onClick={() => run("tabs.new")} /></span>
      </div>
      <span class="t-every" ref={noDrag} style={{ width: `${ALL}px` }}><MenuKey icon="down" label="All tabs of this Space" items={() => [...allItems()]} /></span>
      <Captions />
    </div>
  );
}
