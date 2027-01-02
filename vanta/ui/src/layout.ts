// Tells the program where everything is, so it can place web pages, route the mouse and answer Windows about the title
// bar. Components mark elements with the refs below; this measures them whenever something may have moved.
import type { RefCallback } from "preact";
import type { LayoutReport } from "./api/gen/LayoutReport";
import type { Pane } from "./api/gen/Pane";
import type { Rect } from "./api/gen/Rect";
import { call } from "./bridge";
import { run } from "./motion/loop";

type Role = "pane" | "preview" | "over" | "drag" | "noDrag" | "maximize";
interface Mark {
  role: Role;
  tab?: string;
}

const marks = new Map<Element, Mark>();
/** In the order they lie: a page on its way through the window (`data-top`) is above the others. */
const stacked = () => [...marks].sort(([a], [b]) => Number(!!a.closest("[data-top]")) - Number(!!b.closest("[data-top]")));
let modals = 0;
let sent = "";
let frame = 0;
/** Some parts are made before the program is there to be told about them. */
let watching = false;
/** Did a page move since the last frame? */
let behind = false;

const seen = typeof ResizeObserver === "undefined" ? undefined : new ResizeObserver(() => remeasure());

function rectOf(element: Element): Rect {
  const { x, y, width, height } = element.getBoundingClientRect();
  return { x, y, w: width, h: height };
}

/** A page fades with whatever it is shown in. */
function opacityOf(element: Element) {
  let all = 1;
  for (let at: Element | null = element; at && at !== document.body; at = at.parentElement) all *= parseFloat(getComputedStyle(at).opacity);
  return all;
}

export function measure(): LayoutReport {
  const report: LayoutReport & { previews: Pane[] } = { width: innerWidth, height: innerHeight, panes: [], previews: [], over: [], modal: modals > 0, drag: [], noDrag: [], maximize: null };
  for (const [element, { role, tab }] of stacked()) {
    const rect = rectOf(element);
    if (rect.w < 1 || rect.h < 1) continue;
    if (role === "pane" || role === "preview") {
      const radius = parseFloat(getComputedStyle(element).borderTopLeftRadius) || 0;
      report[role === "pane" ? "panes" : "previews"].push({ tab: tab!, rect, radius, opacity: opacityOf(element) });
    } else if (role === "maximize") report.maximize = rect;
    else report[role].push(rect);
  }
  return report;
}

/** Something is moving and will stop, so follow it every frame. A spinner never stops and never moves a page: skip it. */
const sliding = () =>
  document.getAnimations().some((a) => a.playState === "running" && Number.isFinite(a.effect?.getComputedTiming().endTime));

function send() {
  if (!watching) return;
  const report = measure();
  const text = JSON.stringify(report);
  if (text === sent && !behind) return;
  behind = uncover();
  if (behind) remeasure();
  if (text === sent) return;
  sent = text;
  call("window", { cmd: "layout", report }).catch((error: unknown) => console.error(error));
}
/** Cheap to call often: it measures once per frame, and sends only what changed. Call it after `element.animate()`. */
export function remeasure() {
  frame ||= requestAnimationFrame(() => {
    frame = 0;
    send();
    if (sliding()) remeasure();
  });
}
const movers = new Set<() => boolean>();
/** For what a spring or a hand moves: measures in the same frame, after everything has moved, until `moving` says no. Give
 * it the same function each time: however many things move, a frame is measured once. */
export function follow(moving: () => boolean) {
  if (movers.size) return void movers.add(moving);
  movers.add(moving);
  run(() => {
    send();
    for (const m of movers) if (!m()) movers.delete(m);
    return movers.size > 0;
  }, "draw");
}

type Cuts = (page: Element) => boolean;
/** What the interface paints, with what leaves it open: pages lie under it. */
const grounds = new Map<HTMLElement, Cuts>();
/** For something painted: it has a hole wherever one of these pages is. */
export const around = (cuts: Cuts) => (element: HTMLElement | null) => {
  if (!element) return;
  grounds.set(element, cuts);
  sent = "";
  remeasure();
  return () => void grounds.delete(element);
};
/** Is it in the window itself, not in a card over it? */
const inApp: Cuts = (page) => !!document.getElementById("app")?.contains(page);
/** The window's own ground: around the pages, never over them. */
export const aroundPages = around(inApp);
/** What is left of `a` beside `b`: two holes in one place would close each other. */
function beside(a: Rect & { r: number }, b: Rect) {
  const x = Math.max(a.x, b.x), y = Math.max(a.y, b.y), right = Math.min(a.x + a.w, b.x + b.w), low = Math.min(a.y + a.h, b.y + b.h);
  if (right <= x || low <= y) return [a];
  return [{ ...a, h: y - a.y }, { ...a, y: low, h: a.y + a.h - low }, { ...a, y, h: low - y, w: x - a.x }, { ...a, y, h: low - y, x: right, w: a.x + a.w - right }].filter((p) => p.w > 0 && p.h > 0).map((p) => ({ ...p, r: 0 }));
}
function cut(element: HTMLElement, pages: Element[]) {
  const { left, top, width, height } = element.getBoundingClientRect();
  const all = pages.map((page) => ({ ...(open.get(page) ?? rectOf(page)), r: parseFloat(getComputedStyle(page).borderTopLeftRadius) || 0 }));
  const holes = all.flatMap((a, i) => all.slice(i + 1).reduce((parts, b) => parts.flatMap((p) => beside(p, b)), [a]));
  const hole = ({ x, y, w, h, r: round }: (typeof all)[0]) => {
    const r = Math.min(round, w / 2, h / 2);
    return `M${x - left + r} ${y - top}h${w - 2 * r}a${r} ${r} 0 0 1 ${r} ${r}v${h - 2 * r}a${r} ${r} 0 0 1 ${-r} ${r}h${2 * r - w}a${r} ${r} 0 0 1 ${-r} ${-r}v${2 * r - h}a${r} ${r} 0 0 1 ${r} ${-r}z`;
  };
  element.style.clipPath = holes.length ? `path(evenodd, "M0 0H${width}V${height}H0z${holes.map(hole).join("")}")` : "";
}
/** Where the page of each tab was in the last frame, and is in this one. By tab, for a page goes from one element to another. */
let were = new Map<string, Rect>(), are = new Map<string, Rect>(), measured: unknown;
/** A page comes a frame after what is drawn here. So a place on its way is open only where the page was as well as is:
 * otherwise a rim of nothing would show beside it. */
let open = new Map<Element, Rect>();
function shared(page: Element): Rect {
  const now = rectOf(page), tab = marks.get(page)!.tab!, was = were.get(tab) ?? now;
  are.set(tab, now);
  const x = Math.max(now.x, was.x), y = Math.max(now.y, was.y), w = Math.min(now.x + now.w, was.x + was.w) - x, h = Math.min(now.y + now.h, was.y + was.h) - y;
  return w > 0 && h > 0 ? { x, y, w, h } : now;
}
/** Says whether something is still on its way. */
function uncover(): boolean {
  const pages = stacked().filter(([e, m]) => (m.role === "pane" || m.role === "preview") && e.getBoundingClientRect().width >= 1).map(([e]) => e);
  // One frame can be measured twice: then the last frame stays what it was.
  if (measured !== document.timeline.currentTime) were = are;
  measured = document.timeline.currentTime;
  are = new Map();
  open = new Map(pages.map((page) => [page, shared(page)]));
  for (const [element, cuts] of grounds) cut(element, pages.filter(cuts));
  // A card lies beside the interface and over it: what it shows is under both.
  const app = document.getElementById("app");
  if (app) cut(app, pages.filter((e) => !inApp(e)));
  return [...open].some(([page, { x, y, w, h }]) => {
    const now = are.get(marks.get(page)!.tab!)!;
    return now.x !== x || now.y !== y || now.w !== w || now.h !== h;
  });
}

// A ref is kept per role and tab, or a new function on every draw would make Preact unmark and mark again each time.
const refs = new Map<string, RefCallback<Element>>();
function mark(role: Role, tab?: string): RefCallback<Element> {
  const key = `${role} ${tab ?? ""}`;
  let ref = refs.get(key);
  if (!ref) {
    ref = (element) => {
      if (!element) return;
      marks.set(element, { role, tab });
      seen?.observe(element);
      remeasure();
      return () => {
        marks.delete(element);
        seen?.unobserve(element);
        if (tab) refs.delete(key);
        remeasure();
      };
    };
    refs.set(key, ref);
  }
  return ref;
}

/** The place a tab's web page fills. Its corner radius and opacity are followed too. */
export const pane = (tab: string) => mark("pane", tab);
/** A tab's page, drawn small and still running, over the other pages and under the interface. So nothing may be painted here. */
export const preview = (tab: string) => mark("preview", tab);
/** Something lying over a page that the mouse must reach. */
export const over = mark("over");
/** Dragging here moves the window. */
export const drag = mark("drag");
/** A control inside a drag area. */
export const noDrag = mark("noDrag");
export const maximizeButton = mark("maximize");

/** While a menu, dialog or the palette is open the whole window belongs to the interface. Returns how to end that. */
export function modal(): () => void {
  modals++;
  remeasure();
  let open = true;
  return () => {
    if (!open) return;
    open = false;
    modals--;
    remeasure();
  };
}

/** Is something open that has the whole window? */
export const isModal = () => modals > 0;

export function watchLayout() {
  watching = true;
  remeasure();
  addEventListener("resize", remeasure);
  document.addEventListener("scroll", remeasure, { capture: true, passive: true });
  for (const type of ["transitionrun", "animationstart"]) document.addEventListener(type, remeasure);
}
