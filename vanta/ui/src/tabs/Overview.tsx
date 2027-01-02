// All tabs: every page of the Space as a card, by folder. It grows out of the page in front and goes back into the one that is
// chosen. Searching never moves a card, it turns the lights off on the others.
import { computed, signal, useSignal } from "@preact/signals";
import { useEffect, useLayoutEffect, useMemo, useRef } from "preact/hooks";
import type { Tab } from "../api/gen/Tab";
import { call } from "../bridge";
import { ready, query, score, type Ready } from "../command/fuzzy";
import { run } from "../command/commands";
import { Choice, Icon, Key, Search, tell } from "../controls";
import { around, follow, remeasure } from "../layout";
import { ms } from "../look/look";
import { PANEL, Spring, usePlate, useSort } from "../motion";
import { isOwnPage, tabs } from "../state/store";
import { insets, overview } from "../window/frame";
import { useRefs } from "../window/refs";
import { placeOf } from "../window/Stage";
import * as act from "./act";
import { carrying, carryWish, isAlong, Picture } from "./carry";
import { keyDown } from "./keys";
import { tabMenu } from "./menus";
import { pinsOf, rowsOf, type Row } from "./rows";
import { clicks, Close, Name, Reading, stateOf, steady, TabIcon } from "./Tab";

/** The page on its way between the page area and its card. */
const flying = signal<string | null>(null);
let plane: HTMLElement | null = null;
const inAir = () => flight.moving;
const flight: Spring = new Spring([0, 0, 1, 1], { ...PANEL, damp: 1 }, ([x, y, w, h]) => {
  if (!plane) return;
  Object.assign(plane.style, { left: `${x}px`, top: `${y}px`, width: `${w}px`, height: `${h}px` });
  follow(inAir);
});
const cardOf = (id: string) => document.querySelector<HTMLElement>(`.t-pic[data-tab="${CSS.escape(id)}"] .t-pic-page`);
const boxOf = (element: HTMLElement) => {
  const { x, y, width, height } = element.getBoundingClientRect();
  return [x, y, width, height];
};

/** The page has become a card: only then the others begin to run. */
const landed = signal(false);
let leaving = false;
/** Back to this page, or to the one in front. */
export async function leaveOverview(id = tabs.value.active) {
  if (!overview.peek() || leaving) return;
  leaving = true;
  const card = id ? cardOf(id) : null, grid = document.querySelector<HTMLElement>(".t-over"), seen = card && grid && card.getBoundingClientRect().bottom > grid.getBoundingClientRect().top && card.getBoundingClientRect().top < innerHeight;
  grid?.animate({ opacity: [1, 0] }, { duration: ms(140), easing: "ease-out", fill: "forwards" });
  if (seen) {
    flying.value = id;
    flight.jump(boxOf(card));
    flight.to(placeOf(id!), { quick: 30, damp: 1 });
    await flight.rest();
  }
  overview.value = false;
  flying.value = null;
  leaving = false;
  tell(call("window", { cmd: "focusPage" }));
}

type Lights = "all" | "playing" | "asleep" | "twice";
const looked = new WeakMap<Tab, Ready>();
const sleeps = (t: Tab) => t.life !== "awake" && !isOwnPage(t.url);

/** Which pages run in their cards: those wholly in sight, the last used ones first. The rest show their last picture. */
const MOST = 8;
const inSight = signal<ReadonlySet<string>>(new Set());
const running = computed(() => new Set(!landed.value ? [] : tabs.value.tabs.filter((t) => inSight.value.has(t.id) && t.life === "awake" && !isOwnPage(t.url)).sort((a, b) => b.lastActive - a.lastActive).slice(0, MOST).map((t) => t.id)));

const LEAST = 176, SPACE = 14;
export function Overview() {
  const text = useSignal(""), lights = useSignal<Lights>("all"), width = useSignal(0), list = useRef<HTMLDivElement>(null), scroll = useRef<HTMLDivElement>(null), head = useRef<HTMLDivElement>(null), front = useRef(tabs.value.active);
  const { value: state } = tabs, held = carrying.value;
  const rows: Row[] = [...pinsOf(state, state.space), ...rowsOf(state, state.space, "all").filter((r) => r.kind !== "folder")], grouped = rows.some((r) => r.path.length || r.tabs[0]!.pinned);
  const all = rows.flatMap((r) => r.tabs.map((tab) => ({ tab, row: r, run: tab.pinned ? "pins" : (r.path.at(-1)?.id ?? "") })));
  const twice = useMemo(() => {
    const count = new Map<string, number>();
    for (const { tab } of all) if (!isOwnPage(tab.url)) count.set(tab.url, (count.get(tab.url) ?? 0) + 1);
    return new Set(all.filter(({ tab }) => (count.get(tab.url) ?? 0) > 1).map(({ tab }) => tab.id));
  }, [state]);
  const tests: Record<Lights, (t: Tab) => boolean> = { all: () => true, playing: (t) => t.audible, asleep: sleeps, twice: (t) => twice.has(t.id) };
  const words = text.value.trim(), q = query(words);
  const points = (t: Tab) => {
    let r = looked.get(t);
    if (!r) looked.set(t, (r = ready(act.nameOf(t), t.title, t.url.replace(/^\w+:\/\//, ""))));
    return score(q, r);
  };
  const lit = new Map(all.filter(({ tab }) => tests[lights.value](tab)).map(({ tab }) => [tab.id, words ? points(tab) : 1] as const).filter(([, p]) => p > 0));
  const best = words ? [...lit].sort((a, b) => b[1] - a[1])[0]?.[0] : undefined;
  const columns = Math.max(1, Math.floor((width.value + SPACE) / (LEAST + SPACE))), shown = all.filter(({ row }) => !isAlong(row, held));

  const [sorts] = useSort<HTMLDivElement>({ ...carryWish(() => list.current, "both", false, () => scroll.current), name: (e) => e.dataset.name ?? "" });
  const [plate] = usePlate<HTMLDivElement>({ items: ".t-pic" });
  const ref = useRefs<HTMLDivElement>((e) => void (list.current = e), sorts, plate);
  // Its page is where it was, and becomes a card.
  useLayoutEffect(() => {
    leaving = landed.value = false;
    width.value = list.current!.clientWidth;
    head.current!.querySelector("input")!.focus({ preventScroll: true });
    const sized = new ResizeObserver(() => void (width.value = list.current?.clientWidth ?? 0));
    sized.observe(list.current!);
    return () => sized.disconnect();
  }, []);
  const arrived = useRef(false);
  useLayoutEffect(() => {
    if (arrived.current || !width.value) return;
    arrived.current = true;
    const id = front.current, card = id ? cardOf(id) : null;
    card?.scrollIntoView({ block: "nearest" });
    const at = card && boxOf(card), view = innerHeight;
    if (at && id) {
      flying.value = id;
      flight.jump(placeOf(id));
      flight.to(at);
      void flight.rest().then(() => leaving || ((flying.value = null), (landed.value = true)));
    } else landed.value = true;
    // The others come from behind it, the nearest first.
    for (const pic of list.current!.querySelectorAll<HTMLElement>(".t-pic")) {
      const box = pic.getBoundingClientRect(), far = at ? Math.hypot(box.x - at[0]!, box.y - at[1]!) : box.y;
      if (box.top < view) pic.animate([{ opacity: 0, scale: "0.94" }, { opacity: 1, scale: "1" }], { duration: ms(200), delay: ms(50 + Math.min(150, far * 0.12)), easing: "cubic-bezier(.2,.8,.2,1)", fill: "backwards" });
    }
    remeasure();
  }, [width.value]);
  useEffect(() => {
    const seen = new Set<string>(), watch = new IntersectionObserver((entries) => {
      for (const e of entries) e.intersectionRatio >= 0.99 ? seen.add((e.target as HTMLElement).dataset.tab!) : seen.delete((e.target as HTMLElement).dataset.tab!);
      inSight.value = new Set(seen);
    }, { root: scroll.current, threshold: [0, 0.99] });
    for (const pic of list.current!.querySelectorAll(".t-pic")) watch.observe(pic);
    return () => watch.disconnect();
  }, [shown.map((s) => s.tab.id).join()]);
  useEffect(() => {
    // Another tab came to the front, from here or anywhere else: that is where it goes. When the one in front closed or the
    // Space changed, it stays.
    const was = front.current && act.tabOf(front.current);
    if (state.active === front.current) return;
    front.current = state.active;
    if (was && was.space === state.space) void leaveOverview(state.active);
  }, [state.active]);

  const [l, t, r, b] = insets.value, go = (id: string) => (id === state.active ? void leaveOverview(id) : act.activate(id)), air = flying.value && act.tabOf(flying.value);
  const numbers = { playing: all.filter((a) => a.tab.audible).length, asleep: all.filter((a) => sleeps(a.tab)).length, twice: twice.size };
  const options = [{ value: "all" as Lights, label: `All ${all.length}` }, ...(["playing", "asleep", "twice"] as const).filter((k) => numbers[k] || lights.value === k).map((k) => ({ value: k as Lights, label: `${{ playing: "Playing", asleep: "Asleep", twice: "Twice" }[k]} ${numbers[k]}` }))];
  return (
    <>
      <section class="t-over" ref={aroundPlane} aria-label="All tabs" style={{ left: `${l}px`, top: `${t}px`, right: `${r}px`, bottom: `${b}px` }}
        onKeyDown={(e) => {
          if (e.key !== "Escape") return;
          e.stopPropagation();
          if (text.value) text.value = "";
          else if (act.picked.value.size) act.pickNone();
          else void leaveOverview();
        }}
        onContextMenu={(e) => e.target === e.currentTarget && e.preventDefault()}>
        <div class="t-over-head" ref={head}>
          <div class="t-over-find" onKeyDown={(e) => {
            if (e.key === "Enter" && best) go(best);
            else if (e.key === "ArrowDown") (cardOf(best ?? state.active ?? "")?.closest<HTMLElement>(".t-pic") ?? list.current!.querySelector<HTMLElement>(".t-pic"))?.focus(), e.preventDefault();
          }}><Search label="Find a tab" placeholder={`Search ${act.count(all.length)}`} value={text.value} onInput={(v) => void (text.value = v)} /></div>
          {options.length > 1 && <Choice label="Which tabs" value={lights.value} options={options} onChange={(v) => void (lights.value = v)} />}
          <span class="w-gap" />
          {lights.value === "twice" && twice.size > 0 && <Key onClick={() => run("tabs.closeCopies")}>Close the copies</Key>}
        </div>
        <div class="t-over-scroll scroll" ref={scroll} onDblClick={(e) => (e.target as Element).closest(".t-pic") || act.open()}>
          <div class="t-grid" ref={ref} role="listbox" aria-label="All tabs" aria-multiselectable="true" style={{ "--columns": `${columns}` }} onKeyDown={(e) => keyDown(e, columns)}>
            {shown.map(({ tab, row, run: of }, i) => {
              const first = i % columns === 0 || shown[i - 1]?.run !== of, last = i % columns === columns - 1 || shown[i + 1]?.run !== of, folder = tab.pinned ? undefined : row.path.at(-1);
              return (
                <Pic key={tab.id} tab={tab} on={tab.id === state.active} picked={act.picked.value.has(tab.id)} dark={!lit.has(tab.id)} best={tab.id === best} go={go} stop={tab.id === state.active || (i === 0 && !state.active)} rename={act.renaming.value === tab.id}
                  live={flying.value !== tab.id && held?.id !== tab.id && running.value.has(tab.id)} away={flying.value === tab.id} colour={grouped ? act.colourOf(folder?.color) : ""} first={first} last={last}
                  title={grouped && first ? (tab.pinned ? "Pinned" : (folder?.name ?? "Loose")) : ""} count={shown[i - 1]?.run !== of ? shown.filter((s) => s.run === of).length : 0} />
              );
            })}
          </div>
        </div>
      </section>
      {air && <div class="t-fly" data-top ref={(e) => {
        plane = e;
        if (e) flight.jump([]);
      }}><Picture tab={air} on /></div>}
    </>
  );
}
const aroundPlane = around((page) => !!page.closest(".t-fly"));

const Pic = steady(({ tab, on, picked, dark, best, live, away, colour, first, last, title, count, stop, rename, go }: {
  tab: Tab; on: boolean; picked: boolean; dark: boolean; best: boolean; live: boolean; away: boolean; colour: string; first: boolean; last: boolean; title: string; count: number; stop: boolean; rename: boolean; go(id: string): void;
}) => {
  const name = act.nameOf(tab), state = stateOf(tab);
  return (
    <div class="t-pic" role="option" aria-selected={on || picked} aria-label={[name, title, state].filter(Boolean).join(", ")} tabIndex={stop ? 0 : -1} inert={dark}
      data-id={tab.id} data-tab={tab.id} data-tabs={tab.id} data-name={name} data-on={on || undefined} data-picked={picked || undefined} data-dark={dark || undefined} data-best={best || undefined} data-life={tab.life}
      {...clicks(tab, () => go(tab.id))} onContextMenu={(e) => tabMenu(e, tab.id, "grid")}>
      {colour && <span class="t-run" data-first={first || undefined} data-last={last || undefined} style={{ "--c": colour }}>{title && <span class="cut" dir="auto">{title}</span>}{!!count && title && <em>{count}</em>}</span>}
      <div class="t-pic-page">
        {!away && <Picture tab={tab} live={live} on={on} />}
        <Close tab={tab} />
      </div>
      <div class="t-pic-name">
        <TabIcon tab={tab} size={16} />
        <Name id={`g-${tab.id}`} name={name} rename={rename} save={(to) => act.send({ cmd: "rename", tab: tab.id, name: to })} />
        {sleeps(tab) && !tab.audible && !tab.trouble ? <span class="t-read"><Icon name="sleep" size={14} /></span> : <Reading tab={tab} />}
      </div>
    </div>
  );
});
