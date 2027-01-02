// Tells the program where everything is, so it can place web pages, route the mouse and answer Windows about the title
// bar. Components mark elements with the refs below; this measures them whenever something may have moved.
import type { RefCallback } from "preact";
import type { LayoutReport } from "./api/gen/LayoutReport";
import type { Rect } from "./api/gen/Rect";
import { call } from "./bridge";

type Role = "pane" | "over" | "drag" | "noDrag" | "maximize";
interface Mark {
  role: Role;
  tab?: string;
}

const marks = new Map<Element, Mark>();
let modals = 0;
let sent = "";
let frame = 0;

const seen = typeof ResizeObserver === "undefined" ? undefined : new ResizeObserver(() => remeasure());

function rectOf(element: Element): Rect {
  const { x, y, width, height } = element.getBoundingClientRect();
  return { x, y, w: width, h: height };
}

export function measure(): LayoutReport {
  const report: LayoutReport = { width: innerWidth, height: innerHeight, panes: [], over: [], modal: modals > 0, drag: [], noDrag: [], maximize: null };
  for (const [element, { role, tab }] of marks) {
    const rect = rectOf(element);
    if (rect.w < 1 || rect.h < 1) continue;
    if (role === "pane") {
      const style = getComputedStyle(element);
      report.panes.push({ tab: tab!, rect, radius: parseFloat(style.borderTopLeftRadius) || 0, opacity: parseFloat(style.opacity) });
    } else if (role === "maximize") report.maximize = rect;
    else report[role].push(rect);
  }
  return report;
}

/** Something is moving and will stop, so follow it every frame. A spinner never stops and never moves a page: skip it. */
const sliding = () =>
  document.getAnimations().some((a) => a.playState === "running" && Number.isFinite(a.effect?.getComputedTiming().endTime));

/** Cheap to call often: it measures once per frame, and sends only what changed. Call it after `element.animate()`. */
export function remeasure() {
  frame ||= requestAnimationFrame(() => {
    frame = 0;
    const report = measure();
    const text = JSON.stringify(report);
    if (text !== sent) {
      sent = text;
      call("window", { cmd: "layout", report }).catch((error: unknown) => console.error(error));
    }
    if (sliding()) remeasure();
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
        if (role === "pane") refs.delete(key);
        remeasure();
      };
    };
    refs.set(key, ref);
  }
  return ref;
}

/** The place a tab's web page fills. Its corner radius and opacity are followed too. */
export const pane = (tab: string) => mark("pane", tab);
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

export function watchLayout() {
  addEventListener("resize", remeasure);
  document.addEventListener("scroll", remeasure, { capture: true, passive: true });
  for (const type of ["transitionrun", "animationstart"]) document.addEventListener(type, remeasure);
}
