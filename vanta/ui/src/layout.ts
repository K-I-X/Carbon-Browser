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
let modals = 0;
let sent = "";
let frame = 0;
/** Some parts are made before the program is there to be told about them. */
let watching = false;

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
  for (const [element, { role, tab }] of marks) {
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
  if (text === sent) return;
  sent = text;
  uncover(report);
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

/** The interface's painted grounds, with what they leave open: pages lie under it. */
const grounds = new Map<HTMLElement, "panes" | "previews">();
const grounded = (what: "panes" | "previews") => (element: HTMLElement | null) => {
  if (!element) return;
  grounds.set(element, what);
  sent = "";
  remeasure();
  return () => void grounds.delete(element);
};
/** The window's own ground: around the pages, never over them. */
export const aroundPanes = grounded("panes");
/** The ground of something that shows many pages small: open at the previews beside it. */
export const aroundPreviews = grounded("previews");
const round = ({ rect: { x, y, w, h }, radius: r }: Pane, left: number, top: number) => {
  const a = Math.min(r, w / 2, h / 2), [l, t] = [x - left, y - top];
  return `M${l + a} ${t}h${w - 2 * a}a${a} ${a} 0 0 1 ${a} ${a}v${h - 2 * a}a${a} ${a} 0 0 1 ${-a} ${a}h${2 * a - w}a${a} ${a} 0 0 1 ${-a} ${-a}v${2 * a - h}a${a} ${a} 0 0 1 ${a} ${-a}z`;
};
function cut(element: HTMLElement, holes: Pane[]) {
  const { left, top, width, height } = element.getBoundingClientRect();
  element.style.clipPath = holes.length ? `path(evenodd, "M0 0H${width}V${height}H0z${holes.map((h) => round(h, left, top)).join("")}")` : "";
}
function uncover({ panes, previews = [] }: LayoutReport) {
  const small = [...marks].filter(([e, m]) => m.role === "preview" && previews.some((p) => p.tab === m.tab) && e.isConnected);
  const at = (inside: (e: Element) => boolean) => small.filter(([e]) => inside(e)).flatMap(([e, m]) => ({ tab: m.tab!, rect: rectOf(e), radius: parseFloat(getComputedStyle(e).borderTopLeftRadius) || 0, opacity: 1 }));
  for (const [element, what] of grounds) cut(element, what === "panes" ? panes : at((e) => !!element.parentElement?.contains(e)));
  // A card lies beside the interface and over it: what it shows is under both.
  const app = document.getElementById("app");
  if (app) cut(app, at((e) => !app.contains(e)));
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
