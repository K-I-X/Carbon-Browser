// The tabs at the side: wide, narrow with icons only, or hidden until pointed at. Narrow and hidden, it opens over the page;
// the icons stay exactly where they are and the names come out from behind them.
import { computed, effect, signal } from "@preact/signals";
import { useEffect, useLayoutEffect, useRef } from "preact/hooks";
import { ready, query, score, type Ready } from "../command/fuzzy";
import { line, run } from "../command/commands";
import { contextMenu, Icon, keyWords, Search } from "../controls";
import { follow, modal, over, remeasure } from "../layout";
import { PANEL, Spring, usePlate, useSort } from "../motion";
import { row as height } from "../look/look";
import { tabs } from "../state/store";
import { filtering } from "../window/commands";
import { bare, barPeek, OPEN, pulling, RAIL, side, sideNow, sidePeek, sideWidth, wideness, width, WIDTH } from "../window/frame";
import { useRefs } from "../window/refs";
import { SpaceRow } from "../window/Spaces";
import { Toolbar } from "../window/Toolbar";
import * as act from "./act";
import { carrying, carryWish, isAlong, spot } from "./carry";
import { draw } from "./draw";
import { cards } from "./hover";
import { keyDown, stopAt } from "./keys";
import { listItems } from "./menus";
import { pinsOf, rowsOf, type Row } from "./rows";
import { Spine } from "./Spine";

// How wide it is, how far its names are out (0 to 1), and how far it is hidden. One movement, so they arrive together.
let nav: HTMLElement | null = null;
const sliding = () => shape.moving;
const CALM = { ...PANEL, damp: 1 };
const shape: Spring = new Spring([WIDTH.usual, 1, 0], CALM, ([w, p, h]) => {
  if (!nav) return;
  nav.style.width = `${w}px`;
  nav.style.setProperty("--p", `${p}`);
  nav.style.translate = h ? `${-h! * 101}%` : "";
  follow(sliding);
}, [0.03, 0.0005, 0.0005]);
/** With the bars away the sidebar is as well, however it is otherwise. */
const state = computed(() => (bare.value ? "hidden" : sideNow.value));
const goal = computed(() => {
  const open = sidePeek.open.value, now = state.value, wide = sideWidth.value;
  if (now === "wide") return [wide, 1, 0];
  if (now === "hidden") return [wide, 1, open ? 0 : 1];
  return now === "pinned" || open ? [OPEN, 1, 0] : [RAIL, 0, 0];
});
let was = 0;
effect(() => {
  const to = goal.value, window_ = wideness.value;
  pulling.value === null && window_ === was ? shape.to(to, CALM) : shape.jump(to);
  was = window_;
});
/** Rows nearest the pointer show their names first. */
function spread(y: number) {
  const rows = [...(nav?.querySelectorAll<HTMLElement>(".t-row") ?? [])], tall = rows.at(-1)?.offsetHeight || 44;
  for (const r of rows) {
    const { top } = r.getBoundingClientRect();
    r.style.setProperty("--far", `${Math.min(8, Math.abs(top + tall / 2 - y) / tall)}`);
  }
}

const looked = new WeakMap<object, Ready>();
const filter = signal("");
/** Does this row stay while the filter is on? A folder stays for what is in it. */
function fits(row: Row, text: string) {
  const q = query(text);
  return row.tabs.some((t) => {
    let r = looked.get(t);
    if (!r) looked.set(t, (r = ready(act.nameOf(t), t.title, t.url.replace(/^\w+:\/\//, ""))));
    return score(q, r) > 0;
  }) || (row.kind === "folder" && score(q, ready(row.folder.name)) > 0);
}
function Pins({ rows, size, grid }: { rows: readonly Row[]; size: number; grid: boolean }) {
  const box = useRef<HTMLDivElement>(null);
  const [sorts] = useSort<HTMLDivElement>(carryWish(() => box.current, "both", true));
  const ref = useRefs<HTMLDivElement>((e) => void (box.current = e), sorts);
  const held = carrying.value, waits = !rows.length && !!held && held.kind !== "folder";
  return (
    <div class="t-pins" ref={ref} role="group" aria-label="Pinned" data-grid={grid || undefined} data-waits={waits || undefined} data-empty={(!rows.length && !waits) || undefined}>
      {draw(rows.filter((r) => !isAlong(r, held)), "side", grid ? Math.min(size, 20) : size, stopAt(rows.map((r) => r.tabs.map((t) => t.id))), () => ({ pin: true }))}
    </div>
  );
}

function List({ size }: { size: number }) {
  const all = useRef<HTMLDivElement>(null), list = useRef<HTMLDivElement>(null), { value: book } = tabs, held = carrying.value, text = filter.value.trim();
  const narrow = state.value === "narrow" || state.value === "pinned";
  const pins = pinsOf(book, book.space), rows = rowsOf(book, book.space, text ? "all" : "open").filter((r) => !isAlong(r, held) && (!text || fits(r, text)));
  const [sorts] = useSort<HTMLDivElement>({ ...carryWish(() => list.current, "y", false, () => all.current), fade: true });
  const [soft] = usePlate<HTMLDivElement>({ items: ".t-row" });
  const [silver, plate] = usePlate<HTMLDivElement>({ items: ".t-row", kind: "silver", follow: false });
  const inner = useRefs<HTMLDivElement>(soft, silver), scroll = useRefs<HTMLDivElement>((e) => void (all.current = e)), ref = useRefs<HTMLDivElement>((e) => void (list.current = e), sorts);
  useLayoutEffect(() => plate.current?.show(all.current!.querySelector<HTMLElement>(".t-row[data-on]")));
  // The tab in front is always to be seen, without moving the list more than needed.
  useEffect(() => void (held || all.current!.querySelector(".t-row[data-on], .t-row[data-front]")?.scrollIntoView({ block: "nearest" })), [book.active, book.space]);
  const stop = stopAt(rows.map((r) => r.tabs.map((t) => t.id)));
  return (
    <div class="t-crowd">
      <div class="t-scroll scroll" ref={scroll} onScroll={remeasure}>
        <div class="t-all" ref={inner} role="tree" aria-label="Tabs" aria-multiselectable="true" onKeyDown={(e) => keyDown(e, "down")} {...cards("right", 460)}>
          <Pins rows={text ? pins.filter((r) => fits(r, text)) : pins} size={size} grid={!narrow} />
          <div class="t-list" ref={ref} role="group">
            {draw(rows, "side", size, stop)}
            <Land />
          </div>
        </div>
        {text && !rows.length && !pins.some((r) => fits(r, text)) && <p class="t-none second">No tab is called that</p>}
        <NewTab size={size} />
      </div>
      <Spine list={all} />
    </div>
  );
}
/** Where the carried row would land. By itself, because it changes with every frame and the list doesn't. */
function Land() {
  const at = spot.value;
  return at && <div class="t-land" style={{ top: `${at.top}px`, height: `${at.height}px`, "--d": `${at.depth}`, "--c": act.colourOf(at.folder && act.folderOf(at.folder)?.color) }} />;
}
function NewTab({ size }: { size: number }) {
  const now = line("tabs.new") || undefined;
  return (
    <button type="button" class="t-new" aria-label="New tab" onClick={() => run("tabs.new")} onAuxClick={(e) => e.button === 1 && act.open()}>
      <span class="t-icon"><Icon name="plus" size={Math.min(size, 20)} /></span><span class="t-name"><span>New tab</span></span>{now?.keys && <kbd>{keyWords(now.keys)}</kbd>}
    </button>
  );
}

function Filter() {
  const box = useRef<HTMLDivElement>(null), end = () => ((filter.value = ""), (filtering.value = false));
  useLayoutEffect(() => {
    if (filtering.value) box.current!.querySelector("input")!.focus();
    return end;
  }, []);
  return (
    <div class="t-filter" ref={box} onKeyDown={(e) => {
      const first = nav!.querySelector<HTMLElement>(".t-row[data-tab]");
      if (e.key === "Enter" && filter.value && first) act.activate(first.dataset.tab!), end();
      else if (e.key === "ArrowDown") first?.focus(), e.preventDefault();
      else if (e.key === "Escape" && !filter.value) end();
    }}><Search label="Find a tab" placeholder={`Find in ${act.count(tabs.value.tabs.filter((t) => t.space === tabs.value.space && !t.snoozedUntil).length)}`} value={filter.value} onInput={(v) => void (filter.value = v)} /></div>
  );
}

/** The edge that changes its width. Double click: the usual one. */
function Pull() {
  const set = (w: number) => width.set(Math.round(Math.min(WIDTH.most, Math.max(WIDTH.least, w))));
  const down = (e: PointerEvent) => {
    if (e.button !== 0) return;
    const element = e.currentTarget as HTMLElement, release = modal(), stop = new AbortController(), from = e.clientX - width.value;
    element.setPointerCapture(e.pointerId);
    document.documentElement.dataset.pulling = "";
    let narrow = false;
    const end = () => {
      stop.abort();
      release();
      delete document.documentElement.dataset.pulling;
      const now = pulling.value;
      pulling.value = null;
      if (narrow) side.set("narrow");
      else if (now !== null) set(now);
    };
    element.addEventListener("pointermove", (m) => {
      // Pulled almost shut, it becomes the narrow one.
      narrow = m.clientX - from < 110;
      pulling.value = narrow ? RAIL : Math.min(WIDTH.most, Math.max(WIDTH.least, m.clientX - from));
    }, { signal: stop.signal });
    for (const type of ["pointerup", "pointercancel"]) element.addEventListener(type, end, { signal: stop.signal });
  };
  return (
    <div class="t-pull" role="separator" tabIndex={0} aria-orientation="vertical" aria-label="Width of the sidebar" aria-valuenow={width.value} aria-valuemin={WIDTH.least} aria-valuemax={WIDTH.most}
      onPointerDown={down} onDblClick={() => set(WIDTH.usual)}
      onKeyDown={(e) => {
        const by = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
        if (by) set(width.value + by * (e.shiftKey ? 48 : 12)), e.preventDefault();
      }} />
  );
}

let last = { x: 0, t: 0 };
export function Side() {
  const now = state.value, narrow = now === "narrow" || now === "pinned", open = sidePeek.open.value, lies = open && (now === "narrow" || now === "hidden");
  const size = narrow ? 24 : height.value < 32 ? 16 : 20;
  const ref = useRefs<HTMLElement>((e) => {
    nav = e;
    sidePeek.ref(e);
    shape.jump(goal.peek());
    return () => void (nav = null);
  }, over);
  const many = tabs.value.tabs.length > 24;
  return (
    <>
      {now === "hidden" && !open && <div class="w-edge" data-side="left" ref={over} onPointerEnter={() => sidePeek.near(60)} onPointerLeave={sidePeek.far} />}
      <nav class="t-side" ref={ref} aria-label="Sidebar" data-state={now} data-narrow={narrow || undefined} data-lies={lies || undefined} data-bare={bare.value || undefined} data-under-bar={barPeek.open.value || undefined} style={{ "--row-own": narrow ? "44px" : undefined }}
        onPointerMove={(e) => void (last = { x: e.clientX, t: e.timeStamp })}
        onPointerEnter={(e) => {
          if (now !== "narrow" || open) return;
          // Somebody rushing past to the edge of the screen doesn't want it.
          const fast = Math.abs(e.clientX - last.x) / Math.max(1, e.timeStamp - last.t) > 0.9;
          spread(e.clientY);
          sidePeek.near(fast ? 160 : 70);
        }}
        onPointerLeave={sidePeek.far}
        onFocusIn={(e) => (now === "narrow" || now === "hidden") && (e.target as Element).matches(":focus-visible") && (spread((e.target as Element).getBoundingClientRect().top), sidePeek.show())}
        onContextMenu={(e) => (e.target as Element).closest("input, .t-row, .w-tool, .w-one") || contextMenu(e, listItems(), "Tabs")}
        onDblClick={(e) => (e.target as Element).closest("button, input, .t-row, .t-pull") || act.open()}>
        {!narrow && (many || filtering.value) && <Filter />}
        <List size={size} />
        {narrow ? (
          <button type="button" class="t-keep" aria-pressed={now === "pinned"} aria-label={now === "pinned" ? "Let it close" : "Keep it open"} onClick={() => side.set(now === "pinned" ? "narrow" : "pinned")}>
            <span class="t-icon"><Icon name="pin" size={20} /></span><span class="t-name"><span>{now === "pinned" ? "Let it close" : "Keep it open"}</span></span>
          </button>
        ) : <div class="t-foot"><SpaceRow /><span class="w-gap" /><Toolbar bar="side" /></div>}
        {now === "wide" && <Pull />}
      </nav>
    </>
  );
}
