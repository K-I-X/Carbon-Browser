// The one mechanism behind menus, popovers, dialogs, toasts and tooltips. It places them, gives and returns the
// keyboard, closes them, and tells the layout report that they lie over the page. They live beside the interface, in an
// element of their own, so no scrolling list can cut them off.
import { signal } from "@preact/signals";
import { render, type ComponentChildren, type FunctionComponent } from "preact";
import { useLayoutEffect, useRef } from "preact/hooks";
import { modal, over, remeasure } from "../layout";
import { body, type Feel, PANEL, type Pose } from "../motion";
import { place, type Align, type Side } from "./place";

/** What it belongs to: an element, or a point for a context menu. */
export type At = Element | { x: number; y: number };

export interface LayerWish {
  kind: "menu" | "popover" | "dialog" | "card" | "tip";
  /** Nothing for a dialog: it stands in the middle. */
  at?: At;
  side?: Side;
  align?: Align;
  gap?: number;
  /** The menu this one was opened from. */
  parent?: Layer;
  /** Gets the keyboard when it opens. Otherwise the first control does. */
  first?: (box: HTMLElement) => HTMLElement | null | undefined;
  closed?: () => void;
  body: FunctionComponent<{ layer: Layer }>;
}
export interface Layer extends LayerWish {
  id: number;
  box?: HTMLElement;
  /** Fading out: no longer there for the mouse or the keyboard. */
  gone: boolean;
  /** Closes it, and everything opened from it. */
  close(): void;
}

const CLOSE: Feel = { quick: 52, damp: 1 };
/** Folded up towards what it belongs to. */
const folded = ({ kind, box }: Layer): Pose => {
  if (kind === "dialog") return { y: 10, scale: 0.97 };
  const by = { below: [0, -7], above: [0, 7], right: [-6, 0], left: [6, 0] }[(box!.dataset.side as Side) ?? "below"];
  return { x: by[0], y: by[1], scale: 0.965 };
};

const layers = signal<Layer[]>([]);
let made = 0;
/** The button whose menu was just closed by pressing it, so that the same press doesn't open it again. */
let spent: At | undefined;

const alive = () => layers.value.filter((l) => !l.gone);
/** A card or a tooltip: it leaves the mouse and the keyboard where they are. */
const quiet = (l: LayerWish) => l.kind === "card" || l.kind === "tip";
const within = (l: Layer, target: EventTarget | null) => target instanceof Node && (!!l.box?.contains(target) || (l.at instanceof Node && l.at.contains(target)));

/** Read while drawing, it draws again when that changes. */
export const isOpen = (at: At | null) => alive().some((l) => l.at === at && !quiet(l));

export function openLayer(wish: LayerWish): Layer | undefined {
  if (spent && spent === wish.at) return;
  if (!quiet(wish)) hideTip();
  const from = document.activeElement;
  const release = quiet(wish) ? undefined : modal();
  const layer: Layer = {
    ...wish, id: ++made, gone: false,
    close() {
      if (layer.gone) return;
      for (const child of alive()) if (child.parent === layer) child.close();
      layer.gone = true;
      layers.value = [...layers.value];
      release?.();
      dim();
      const held = document.activeElement;
      if (!quiet(layer) && from instanceof HTMLElement && from.isConnected && (!held || held === document.body || layer.box?.contains(held))) from.focus({ preventScroll: true });
      const end = () => {
        layers.value = layers.value.filter((l) => l !== layer);
        remeasure();
      };
      if (layer.kind === "tip" || !layer.box) end();
      // From wherever it is: one that was still opening turns round.
      else body(layer.box).to({ ...folded(layer), opacity: 0 }, CLOSE).rest().then(end);
      layer.closed?.();
    },
  };
  // One menu or popover at a time, with what was opened from it. A dialog stays under the menus of its own controls.
  if (!quiet(layer)) for (const old of alive()) if (old.kind !== "dialog" && !isAbove(layer, old)) old.close();
  layers.value = [...layers.value, layer];
  dim();
  return layer;
}
function isAbove(layer: Layer, under: Layer): boolean {
  for (let l = layer.parent; l; l = l.parent) if (l === under) return true;
  return layer.at instanceof Node && !!under.box?.contains(layer.at);
}

/** Behind a dialog nothing can be reached, by screen readers either. */
function dim() {
  const dialogs = alive().filter((l) => l.kind === "dialog");
  document.getElementById("app")?.toggleAttribute("inert", dialogs.length > 0);
  for (const l of layers.value) if (l.box) l.box.inert = l.gone || (l.kind === "dialog" && l !== dialogs.at(-1));
}

const CAN_FOCUS = "button, input, select, textarea, a[href], [tabindex]";
export const focusable = (box: HTMLElement) =>
  [...box.querySelectorAll<HTMLElement>(CAN_FOCUS)].filter((e) => e.tabIndex >= 0 && !(e as HTMLButtonElement).disabled && e.checkVisibility());

function rectOf(at: At) {
  if (!(at instanceof Element)) return { x: at.x, y: at.y, w: 0, h: 0 };
  const { x, y, width: w, height: h } = at.getBoundingClientRect();
  return { x, y, w, h };
}

function Frame({ layer }: { layer: Layer }) {
  const box = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const element = box.current!;
    layer.box = element;
    const settle = () => {
      if (!layer.at || layer.gone) return;
      element.style.maxHeight = "";
      const size = { w: element.offsetWidth, h: element.offsetHeight };
      const at = rectOf(layer.at);
      // The first line of a submenu stands level with the line it belongs to.
      if (layer.parent && layer.kind === "menu") at.y -= 6;
      const spot = place(at, size, { w: innerWidth, h: innerHeight }, layer.side ?? "below", layer.align ?? "start", layer.gap ?? 4);
      Object.assign(element.style, { left: `${Math.round(spot.x)}px`, top: `${Math.round(spot.y)}px`, maxHeight: `${Math.floor(spot.height)}px` });
      element.dataset.side = spot.side;
      remeasure();
    };
    settle();
    // The menu it was opened from may still be unfolding.
    if (layer.parent?.box) void body(layer.parent.box).rest().then(settle);
    if (layer.kind !== "tip") void body(element).jump(folded(layer)).to({ x: 0, y: 0, scale: 1 }, PANEL).rest().then(remeasure);
    const seen = new ResizeObserver(settle);
    seen.observe(element);
    addEventListener("resize", settle);
    if (!quiet(layer)) (layer.first?.(element) ?? element.querySelector<HTMLElement>("[autofocus]") ?? (layer.kind === "menu" ? element.querySelector<HTMLElement>("[role=menu], [role=listbox]") : focusable(element)[0]) ?? element).focus({ preventScroll: true });
    const leave = quiet(layer) ? over(element) : undefined;
    return () => {
      seen.disconnect();
      removeEventListener("resize", settle);
      if (typeof leave === "function") leave();
    };
  }, []);
  const { body: Body } = layer;
  return (
    <div class={`v-layer v-${layer.kind}`} ref={box} tabIndex={-1} data-lamp={layer.kind === "tip" ? undefined : "rim"} data-gone={layer.gone || undefined} style={{ zIndex: layer.kind === "tip" ? 1 : undefined }}>
      <Body layer={layer} />
    </div>
  );
}

/** Drawn with the layers for as long as the window lives: the toasts. */
const residents = signal<FunctionComponent[]>([]);
export const reside = (component: FunctionComponent) => void (residents.value = [...residents.value, component]);

function Layers() {
  const dialogs = layers.value.filter((l) => l.kind === "dialog");
  return (
    <>
      {dialogs.length > 0 && <div class="v-scrim" data-gone={dialogs.every((l) => l.gone) || undefined} />}
      {layers.value.map((layer) => <Frame key={layer.id} layer={layer} />)}
      {residents.value.map((Resident, i) => <Resident key={`r${i}`} />)}
    </>
  );
}

// --- closing them ---

/** The layers the mouse or the keyboard can close, the newest last. */
const loose = () => alive().filter((l) => !quiet(l));

addEventListener("pointerdown", (e) => {
  spent = undefined;
  hideTip();
  hushed = tipped(e.target);
  for (const layer of loose().reverse()) {
    if (layer.box?.contains(e.target as Node)) return;
    if (within(layer, e.target)) {
      if (layer.parent) return;
      spent = layer.at;
    }
    // A dialog asks something, so it stays until it has an answer.
    if (layer.kind === "dialog") return;
    layer.close();
  }
}, true);
addEventListener("wheel", (e) => {
  for (const layer of loose().reverse()) {
    if (layer.box?.contains(e.target as Node) || layer.kind === "dialog") return;
    layer.close();
  }
}, { capture: true, passive: true });
addEventListener("keydown", (e) => {
  spent = undefined;
  hideTip();
  const top = loose().at(-1);
  if (!top?.box) return;
  if (e.key === "Escape") {
    // A field in it may have a use for Escape first.
    if (e.target instanceof HTMLElement && e.target.dataset.escape !== undefined) return;
    top.close();
  } else if (e.key === "Tab" && top.kind === "menu") {
    for (let l: Layer | undefined = top; l; l = l.parent) l.close();
  } else if (e.key === "Tab") {
    const all = focusable(top.box);
    const at = all.indexOf(document.activeElement as HTMLElement);
    if (at >= 0 && at !== (e.shiftKey ? 0 : all.length - 1)) return;
    (e.shiftKey ? all.at(-1) : all[0])?.focus();
  } else return;
  e.preventDefault();
  e.stopPropagation();
}, true);
/** Menus and popovers don't outlive a change of window. */
const leave = () => {
  hideTip();
  for (const layer of loose().reverse()) if (layer.kind !== "dialog") layer.close();
};
addEventListener("blur", (e) => e.target === window && leave());
addEventListener("resize", () => {
  for (const layer of loose().reverse()) if (layer.kind === "menu") layer.close();
});

// --- tooltips: any element with `data-tip`, and `data-keys` for its shortcut ---

let tip: Layer | undefined;
let waiting = 0;
let hidden = 0;
/** Was pressed, so whoever is pointing at it knows what it does. */
let hushed: Element | null = null;
const tipped = (target: EventTarget | null) => (target instanceof Element ? target.closest<HTMLElement>("[data-tip]") : null);
function hideTip() {
  clearTimeout(waiting);
  if (!tip) return;
  tip.close();
  tip = undefined;
  hidden = Date.now();
}
function showTip(target: EventTarget | null, keyboard: boolean) {
  const element = tipped(target);
  if (element && (tip?.at === element || element === hushed)) return;
  hushed = null;
  hideTip();
  if (!element || isOpen(element)) return;
  const show = () => {
    const { tip: words, keys, side } = element.dataset;
    if (!words || !element.isConnected || isOpen(element)) return;
    tip = openLayer({ kind: "tip", at: element, side: (side as Side) ?? "below", align: "center", gap: 7, body: () => <span aria-hidden="true">{words}{keys && <kbd>{keys}</kbd>}</span> });
  };
  // Long enough not to flicker while the mouse passes; at once when the last one only just went.
  waiting = window.setTimeout(show, Date.now() - hidden < 300 ? 60 : keyboard ? 700 : 500);
}
document.addEventListener("pointerover", (e) => e.pointerType !== "touch" && showTip(e.target, false));
document.documentElement.addEventListener("pointerleave", hideTip);
document.addEventListener("focusin", (e) => e.target instanceof Element && e.target.matches(":focus-visible") && showTip(e.target, true));
document.addEventListener("focusout", hideTip);
document.addEventListener("scroll", hideTip, { capture: true, passive: true });

const host = document.createElement("div");
host.id = "layers";
document.body.append(host);
render(<Layers />, host);

/** Shows something next to an element: site information, a folder's colours. */
export function openPopover(at: At, label: string, body: () => ComponentChildren, wish: Partial<LayerWish> = {}) {
  return openLayer({
    kind: "popover", at, ...wish,
    body: () => <div class="v-pop scroll" role="dialog" aria-label={label}>{body()}</div>,
  });
}
