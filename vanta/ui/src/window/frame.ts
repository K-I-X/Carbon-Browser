// What the window is made of now: where the tabs are, how much room they take, what hides until the mouse comes to its edge.
import { computed, signal } from "@preact/signals";
import type { ComponentChildren } from "preact";
import type { IconName } from "../controls";
import { isModal } from "../layout";
import { carried } from "../motion";
import { keep } from "../state/keep";
import { settings, win } from "../state/store";

export const GAP = 6, BAR = 40, STRIP = 36, RAIL = 60, OPEN = 264;
export const WIDTH = { least: 176, usual: 246, most: 440 };

export const atTop = computed(() => settings.value["tabs.layout"] !== "vertical");
/** `narrow` opens over the page when pointed at, `pinned` is the same one kept open. */
export type SideState = "wide" | "narrow" | "pinned" | "hidden";
export const side = keep<SideState>("tabs.side", "wide", (v) => ["wide", "narrow", "pinned", "hidden"].includes(v as string));
export const width = keep("tabs.width", WIDTH.usual);
/** The sidebar while its edge is being dragged. */
export const pulling = signal<number | null>(null);
export const immersive = keep("general.immersive", false);

/** A page has the whole window, or the person wants nothing but the page: the bars come when the mouse is at their edge. */
export const bare = computed(() => immersive.value || !!win.value?.fullscreen);
export const gone = computed(() => !!win.value?.pageFullscreen);

/** All tabs, over the page area. */
export const overview = signal(false);

// --- a panel beside the page ---

export interface Panel {
  id: string;
  title: string;
  icon: IconName;
  body: () => ComponentChildren;
  width?: number;
}
export const panels = new Map<string, Panel>();
/** What a feature shows beside the page: `addPanel({ id: "notes", title: "Notes", icon: "note", body: () => <Notes /> })`. */
export const addPanel = (panel: Panel) => void panels.set(panel.id, panel);
export const panel = signal<Panel | null>(null);
export const showPanel = (id: string | null) => void (panel.value = id === null || panel.value?.id === id ? null : (panels.get(id) ?? null));

/** How far the page area stays away from the window's edges: left, top, right, bottom. */
export const insets = computed((): [number, number, number, number] => {
  const right = panel.value ? (panel.value.width ?? 340) + GAP : 0;
  if (gone.value) return [0, 0, 0, 0];
  if (bare.value) return [0, 0, right, 0];
  if (atTop.value) return [GAP, STRIP + BAR, right || GAP, GAP];
  const left = { wide: pulling.value ?? width.value, narrow: RAIL, pinned: OPEN, hidden: GAP }[side.value];
  return [left, BAR, right || GAP, GAP];
});

/** Something that hides and comes when pointed at. It stays while the mouse or the keyboard is in it, a menu is open or
 * something is being carried, and leaves a moment later. */
export function peek(closing: number) {
  const open = signal(false);
  let element: HTMLElement | null = null, opening = 0, watch = 0;
  const stays = () => !!element && (element.matches(":hover") || isModal() || carried() !== undefined || !!element.querySelector(":focus-visible, input:focus"));
  const close = () => {
    clearInterval(watch);
    open.value = false;
  };
  const show = () => {
    clearTimeout(opening);
    if (open.value) return;
    open.value = true;
    let since = 0;
    watch = window.setInterval(() => {
      if (stays()) since = 0;
      else if (!since) since = performance.now();
      else if (performance.now() - since >= closing) close();
    }, 60);
  };
  return {
    open, show, close,
    /** The mouse arrived: after `delay`, if it is still there. */
    near(delay: number) {
      clearTimeout(opening);
      opening = window.setTimeout(show, delay);
    },
    far: () => clearTimeout(opening),
    ref: (e: HTMLElement | null) => void (element = e),
  };
}
export const sidePeek = peek(180), barPeek = peek(350);
