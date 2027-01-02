// The page area: one page, or up to four. Each pane has a spring for its part of the area and the area has one for its
// place in the window, so whatever changes, pages glide from where they are. Nothing here is drawn again by Preact while it
// moves, and a pane belongs to its tab: another layout never makes a page again.
import { effect, signal, useSignal } from "@preact/signals";
import { useLayoutEffect, useMemo, useRef } from "preact/hooks";
import type { Split } from "../api/gen/Split";
import type { Tab } from "../api/gen/Tab";
import { Harmful } from "../blocking";
import { call } from "../bridge";
import { Empty, IconKey, Key, menuProps, openMenu, tell } from "../controls";
import { aroundPages, follow, modal, over, pane } from "../layout";
import { PANEL, Spring, target, useAttached } from "../motion";
import { OwnPage } from "../pages";
import { activeSplit, isOwnPage, tabs } from "../state/store";
import * as act from "../tabs/act";
import { carriedTabs, goal } from "../tabs/carry";
import { splitItems } from "../tabs/menus";
import { bare, GAP, gone, insets, overview, wideness } from "./frame";
import { drag, even, lines, parts, plan, type Line, type Part, type Plan } from "./split";

const CALM = { ...PANEL, damp: 1 };
let stage: HTMLElement | undefined;
const area = new Spring(insets.peek(), CALM, draw);
interface Slot {
  element: HTMLElement | null;
  spring: Spring;
}
const slots = new Map<string, Slot>();
/** What dropping here would make; `open` when the tab would simply open. */
export const planned = signal<Plan | "open" | null>(null);
/** The split while one of its lines is being dragged. */
const pulled = signal<number[] | null>(null);

const moving = () => area.moving || [...slots.values()].some((s) => s.spring.moving);
/** Writes every place, in whole pixels of the screen so that pages stay sharp. */
function draw() {
  if (!stage) return;
  const [l, t, r, b] = area.at as [number, number, number, number], w = innerWidth - l - r, h = innerHeight - t - b, ratio = devicePixelRatio;
  const px = (n: number) => `${Math.round(n * ratio) / ratio}px`;
  Object.assign(stage.style, { left: px(l), top: px(t), width: px(w), height: px(h) });
  for (const { element, spring } of slots.values()) {
    if (!element) continue;
    const [x, y, sw, sh] = spring.at as [number, number, number, number];
    // A line between pages has no size of its own: it fills the gap before the place where it is.
    const along = (from: number, part: number, all: number) => (part ? [from * (all + GAP), Math.max(0, part * (all + GAP) - GAP)] : [from * (all + GAP) - GAP, GAP]) as [number, number];
    const [left, wide] = along(x, sw, w), [top, high] = along(y, sh, h);
    Object.assign(element.style, { left: px(left), top: px(top), width: px(wide), height: px(high) });
  }
  follow(moving);
}
function put(key: string, { x, y, w, h }: Part, at: "now" | "glide" = "glide") {
  const goal = [x, y, w, h], old = slots.get(key);
  if (!old) slots.set(key, { element: null, spring: new Spring(goal, CALM, draw, 0.0004) });
  else if (at === "now") old.spring.jump(goal);
  else old.spring.to(goal, CALM);
}
const holder = (key: string) => (element: HTMLElement | null) => {
  const slot = slots.get(key);
  if (slot) slot.element = element;
  if (element) draw();
};
let was = 0;
effect(() => {
  const goal = insets.value, wide = wideness.value;
  // The window appears complete; only changes move.
  if (wide !== was || document.documentElement.dataset.pulling !== undefined) area.jump(goal);
  else area.to(goal);
  was = wide;
});
addEventListener("resize", draw);
/** Where a page is or would be, also while the page area is hidden: for what grows out of it. */
export function placeOf(tab: string) {
  const [l, t, r, b] = area.goal as [number, number, number, number], [x, y, w, h] = (slots.get(tab)?.spring.goal ?? [0, 0, 1, 1]) as [number, number, number, number];
  const wide = innerWidth - l - r + GAP, high = innerHeight - t - b + GAP;
  return [l + x * wide, t + y * high, w * wide - GAP, h * high - GAP];
}

/** VANTA's own pages that were on the screen stay made, the newest last: what was typed in them is still there. */
const KEPT = 8;
function useOwn(shown: readonly Tab[]): Tab[] {
  const kept = useRef<string[]>([]), now = shown.filter((t) => isOwnPage(t.url)).map((t) => t.id);
  kept.current = [...kept.current.filter((id) => !now.includes(id)), ...now].slice(-KEPT);
  return kept.current.flatMap((id) => tabs.value.tabs.find((t) => t.id === id && isOwnPage(t.url)) ?? []);
}

/** Where the carried page would be, in words. */
function planName({ tabs: all, shape }: Plan, id: string) {
  const at = all.indexOf(id), first = at === 0;
  if (all.length === 2) return shape === "rows" ? (first ? "Upper half" : "Lower half") : first ? "Left half" : "Right half";
  if (shape === "grid") return ["Top left", "Top right", "Bottom left", "Bottom right"][at]!;
  if (shape === "mainLeft") return ["Left", "Top right", "Bottom right"][at]!;
  return shape === "rows" ? ["At the top", "In the middle", "At the bottom"][at]! : ["Left", "In the middle", "Right"][at]!;
}

export function Stage() {
  const { tabs: all, active } = tabs.value, split = activeSplit.value, hint = planned.value, one = gone.value;
  const ids = one || !split ? (active ? [active] : []) : split.tabs;
  const shown = ids.flatMap((id) => all.find((t) => t.id === id) ?? []), own = useOwn(shown);
  const cut = split && !one ? { shape: split.shape, at: pulled.value ?? split.at } : undefined, want = hint && hint !== "open" ? hint : null;
  const now = parts(cut ?? { shape: "columns", at: [] }, shown.length), next = want && parts(want, want.tabs.length);

  shown.forEach((t, i) => {
    const at = want ? want.tabs.indexOf(t.id) : i;
    // A page that would give up its place stays where it is until then.
    put(t.id, at < 0 ? now[i]! : (next ?? now)[at]!, pulled.value ? "now" : "glide");
  });
  for (const id of [...slots.keys()]) if (!all.some((t) => t.id === id)) slots.delete(id);
  const free = want?.tabs.find((id) => !shown.some((t) => t.id === id)) ?? (want ? want.tabs.find((id) => carriedTabs.value.includes(id)) : undefined);

  const ref = useAttached<HTMLElement>((element) => {
    stage = element;
    draw();
    const stop = target(element, {
      name: "The page area", takes: () => carriedTabs.peek().length === 1,
      over(x, y, box) {
        const id = carriedTabs.peek()[0]!, made = plan(activeSplit.peek()?.tabs ?? (tabs.peek().active ? [tabs.peek().active!] : []), activeSplit.peek(), id, x / box.width, y / box.height);
        const same = planned.peek(), value = made ?? "open";
        if (same === value || (same && same !== "open" && made && same.shape === made.shape && same.tabs.join() === made.tabs.join())) return;
        planned.value = value;
        goal.value = made ? planName(made, id) : "Open here";
      },
      leave: () => void (planned.value = null, goal.value = ""),
      drop: (id) => {
        const made = planned.peek(), tab = carriedTabs.peek()[0] ?? id;
        // Held until the program answers, so the pages don't swing back first.
        const done = made && made !== "open" ? call("tabs", { cmd: "split", split: { ...made, id: activeSplit.peek()?.id ?? "" } }).then(() => call("tabs", { cmd: "activate", tab })) : call("tabs", { cmd: "activate", tab });
        queueMicrotask(() => (planned.value = made));
        tell(done.finally(() => void (planned.value = null)));
        return done;
      },
      land: () => slots.get("free")?.element?.getBoundingClientRect() ?? element.getBoundingClientRect(),
    });
    element.dataset.drop = "all";
    return () => (stop(), (stage = undefined));
  });
  const freeRef = useMemo(() => holder("free"), []);
  if (free) put("free", next![want!.tabs.indexOf(free)]!, "now");
  useLayoutEffect(draw);

  return (
    <>
      <div class="w-ground" ref={aroundPages} />
      <main class="w-stage" ref={ref} aria-label="Page" data-bare={bare.value || one || undefined} hidden={overview.value}>
        {own.map((t) => <PaneBox key={t.id} tab={t} hidden={!ids.includes(t.id)} many={ids.length > 1} front={t.id === active} split={split} />)}
        {shown.filter((t) => !isOwnPage(t.url)).map((t) => <PaneBox key={t.id} tab={t} many={ids.length > 1} front={t.id === active} split={split} />)}
        {free && <div class="w-free" ref={freeRef} />}
        {cut && !hint && lines(cut, shown.length).map((l) => <Divider key={l.i} line={l} split={split!} names={split!.tabs.map((id) => act.nameOf(act.tabOf(id)!))} />)}
      </main>
    </>
  );
}

function PaneBox({ tab, hidden = false, many, front, split }: { tab: Tab; hidden?: boolean; many: boolean; front: boolean; split: Split | undefined }) {
  const ref = useMemo(() => holder(tab.id), []), own = isOwnPage(tab.url), broken = !!tab.trouble && tab.trouble !== "frozen";
  // A page of its own tells the program itself when it gets the keyboard; one drawn here has to say so.
  const choose = () => own && many && !front && act.send({ cmd: "activate", tab: tab.id });
  return (
    <div class="w-pane" ref={ref} hidden={hidden} data-front={(many && front) || undefined} data-own={own || undefined} onPointerDownCapture={choose} onFocusIn={choose}>
      {own ? <OwnPage tab={tab} /> : tab.blocked ? <Harmful tab={tab} /> : broken ? <Broken tab={tab} /> : <div class="w-hole" ref={pane(tab.id)} />}
      {tab.trouble === "frozen" && (
        <div class="w-frozen" role="alert" ref={over}>
          <span>This page isn’t answering.</span>
          <Key onClick={() => act.send({ cmd: "reload", tab: tab.id, hard: false })}>Reload</Key>
          <Key look="quiet" onClick={() => act.close([tab.id])}>Close</Key>
        </div>
      )}
      {many && split && !hidden && <Grip tab={tab} split={split} />}
    </div>
  );
}
const WHY: Record<Exclude<NonNullable<Tab["trouble"]>, "frozen">, [title: string, text: (site: string) => string]> = {
  crashed: ["This page stopped working", () => "Something went wrong inside it. Your other tabs are fine. Text you typed here may be gone."],
  offline: ["You’re offline", () => "This computer has no connection to the internet. Check the Wi-Fi or the cable, then try again."],
  noSuchSite: ["There is no such website", (site) => `Nothing is found under ${site}. Check how it is spelled.`],
  refused: ["This website doesn’t answer", (site) => `${site} took no connection. It may be down for a while.`],
  timedOut: ["This website takes too long", (site) => `${site} didn’t answer in time. It may be busy, or your connection is slow.`],
  unreachable: ["This page couldn’t be loaded", (site) => `Something went wrong between VANTA and ${site}.`],
};
function Broken({ tab }: { tab: Tab }) {
  const [title, text] = WHY[tab.trouble as keyof typeof WHY], crashed = tab.trouble === "crashed";
  return (
    <div class="w-broken" role="alert">
      <Empty icon="warning" title={title} action={<Key look="main" onClick={() => act.send({ cmd: "reload", tab: tab.id, hard: false })}>{crashed ? "Reload" : "Try again"}</Key>}>
        {text(URL.parse(tab.url)?.host || "this address")}
      </Empty>
    </div>
  );
}

/** What can be done with one page of a split: a small bar at its top edge that opens when pointed at. */
function Grip({ tab, split }: { tab: Tab; split: Split }) {
  const at = split.tabs.indexOf(tab.id), other = split.tabs[(at + 1) % split.tabs.length]!;
  return (
    <div class="w-grip" ref={over} role="toolbar" aria-label={`${act.nameOf(tab)}, page ${at + 1} of ${split.tabs.length}`} onContextMenu={(e) => (e.preventDefault(), void openMenu({ x: e.clientX, y: e.clientY }, splitItems(split.id, tab.id), "Split screen"))}>
      <i />
      <IconKey icon="sort" label="Swap with the next page" size="small" class={split.shape === "rows" ? "" : "w-turn"} onClick={() => act.swap(split, tab.id, other)} />
      <IconKey icon="splitMain" label="Arrange" size="small" {...menuProps(() => splitItems(split.id, tab.id), "Split screen")} />
      <IconKey icon="external" label="Take this page out" size="small" onClick={() => act.leaveSplit(split, tab.id)} />
      <IconKey icon="close" label={`Close page ${at + 1}`} size="small" onClick={() => act.close([tab.id])} />
    </div>
  );
}

function Divider({ line, split, names }: { line: Line; split: Split; names: string[] }) {
  const key = `line ${line.i}`, held = useSignal(false), x = line.axis === "x";
  put(key, x ? { x: line.at, y: line.from, w: 0, h: line.to - line.from } : { x: line.from, y: line.at, w: line.to - line.from, h: 0 }, pulled.value ? "now" : "glide");
  const ref = useMemo(() => holder(key), []);
  const save = (at: number[]) => tell(call("tabs", { cmd: "split", split: { ...split, at } }).finally(() => void (pulled.value = null)));
  const down = (e: PointerEvent) => {
    if (e.button !== 0) return;
    const line_ = e.currentTarget as HTMLElement, release = modal(), stop = new AbortController(), { signal } = stop;
    line_.setPointerCapture(e.pointerId);
    held.value = true;
    const end = (keep: boolean) => {
      stop.abort();
      release();
      held.value = false;
      if (keep && pulled.peek()) save(pulled.peek()!);
      else pulled.value = null;
    };
    line_.addEventListener("pointermove", (m) => {
      const box = stage!.getBoundingClientRect();
      pulled.value = drag({ ...split, at: pulled.peek() ?? split.at }, split.tabs.length, line.i, x ? (m.clientX - box.left) / box.width : (m.clientY - box.top) / box.height, !m.altKey);
    }, { signal });
    line_.addEventListener("pointerup", () => end(true), { signal });
    line_.addEventListener("pointercancel", () => end(false), { signal });
    addEventListener("keydown", (k) => k.key === "Escape" && (k.stopPropagation(), end(false)), { signal, capture: true });
  };
  const keyDown = (e: KeyboardEvent) => {
    const by = { ArrowLeft: x ? -1 : 0, ArrowRight: x ? 1 : 0, ArrowUp: x ? 0 : -1, ArrowDown: x ? 0 : 1 }[e.key];
    if (by) save(drag(split, split.tabs.length, line.i, line.at + by * (e.shiftKey ? 0.1 : 0.02), false));
    else if (e.key === "Enter" || e.key === "Home") save(even(split.shape, split.tabs.length));
    else return;
    e.preventDefault();
  };
  return (
    <div class="w-line" ref={ref} data-axis={line.axis} data-held={held.value || undefined} role="separator" tabIndex={0} aria-orientation={x ? "vertical" : "horizontal"}
      aria-label={`Between ${names[line.i] ?? "the pages"} and ${names[line.i + 1] ?? "the next"}`} aria-valuenow={Math.round(line.at * 100)} aria-valuemin={15} aria-valuemax={85}
      onPointerDown={down} onKeyDown={keyDown} onDblClick={() => save(even(split.shape, split.tabs.length))}><i /></div>
  );
}
