// The card that shows a tab's page while it is pointed at: its title, its address, what state it is in, and the page itself,
// small and still running. One card for the whole window; it glides from tab to tab.
import { signal } from "@preact/signals";
import { useLayoutEffect, useRef } from "preact/hooks";
import type { Tab } from "../api/gen/Tab";
import { openLayer, type Layer } from "../controls";
import { place } from "../controls/place";
import { follow } from "../layout";
import { carried, PANEL, Spring } from "../motion";
import { isOwnPage, settings, tabs } from "../state/store";
import * as act from "./act";
import { Picture } from "./carry";
import { stateOf } from "./Tab";

const shown = signal<string | null>(null);
let layer: Layer | undefined, timer = 0, at: HTMLElement | null = null;
let side: "right" | "below" = "right", card: HTMLElement | null = null;
const gliding = () => glide.moving;
const glide: Spring = new Spring([0, 0], { ...PANEL, damp: 1 }, ([x, y]) => {
  if (!card) return;
  Object.assign(card.style, { left: `${x}px`, top: `${y}px` });
  follow(gliding);
});

const shownAddress = (tab: Tab) => {
  try {
    const url = new URL(tab.url);
    return url.protocol.startsWith("http") ? url.host.replace(/^www\./, "") + decodeURI(url.pathname).replace(/\/$/, "") : "";
  } catch {
    return tab.url;
  }
};
/** A page that is on the screen already, or has no picture, needs no small one. */
const pictured = (tab: Tab) => !isOwnPage(tab.url) && !act.isShown(tab.id) && !tab.trouble && settings.value["tabs.previews"] !== false;

function Body() {
  const box = useRef<HTMLDivElement>(null), tab = tabs.value.tabs.find((t) => t.id === shown.value);
  useLayoutEffect(() => {
    // Every time it shows another tab: where the card belongs now. It places itself, so that it can glide.
    const frame = (card = box.current?.parentElement ?? null);
    if (!frame || !at?.isConnected) return;
    const { x, y, width: w, height: h } = at.getBoundingClientRect(), wall = at.closest(".t-side")?.getBoundingClientRect();
    const spot = place({ x: wall?.left ?? x, y, w: wall?.width ?? w, h }, { w: frame.offsetWidth, h: frame.offsetHeight }, { w: innerWidth, h: innerHeight }, side, "start", side === "right" ? 8 : 6);
    frame.dataset.ready === undefined ? glide.jump([spot.x, spot.y]) : glide.to([spot.x, spot.y]);
    frame.dataset.ready = "";
  }, [tab && pictured(tab), shown.value]);
  if (!tab) return null;
  const address = shownAddress(tab), state = stateOf(tab);
  return (
    <div class="t-hover" ref={box} data-pictured={pictured(tab) || undefined}>
      {pictured(tab) && <div class="t-hover-page"><Picture key={tab.id} tab={tab} /></div>}
      <div class="t-hover-words">
        <b class="cut" dir="auto">{act.nameOf(tab)}</b>
        {(address || state) && <p class="cut">{state && <em>{state}</em>}{address && <span dir="ltr">{address}</span>}</p>}
      </div>
    </div>
  );
}

export function hideCard() {
  clearTimeout(timer);
  shown.value = null;
  layer?.close();
  layer = undefined;
}
function show(element: HTMLElement) {
  at = element;
  shown.value = element.dataset.tab!;
  if (layer && !layer.gone) return;
  layer = openLayer({ kind: "card", body: Body });
}
/** For a list of tabs: `{...cards("right", 460)}` on its container. Anything in it with `data-tab` has a card. */
export const cards = (to: "right" | "below", wait: number) => ({
  onPointerOver: (e: PointerEvent) => {
    const element = (e.target as Element).closest<HTMLElement>("[data-tab]");
    if (e.pointerType === "touch" || carried() !== undefined || e.buttons) return;
    clearTimeout(timer);
    if (!element) return void (timer = window.setTimeout(hideCard, 140));
    if (element === at && layer && !layer.gone) return;
    side = to;
    // Once one is there, the next comes at once: then somebody is looking for a page.
    timer = window.setTimeout(() => element.isConnected && show(element), layer && !layer.gone ? 40 : wait);
  },
  onPointerLeave: () => {
    clearTimeout(timer);
    timer = window.setTimeout(hideCard, 140);
  },
  onPointerDown: hideCard,
  onWheel: hideCard,
});
tabs.subscribe((now) => shown.peek() && !now.tabs.some((t) => t.id === shown.peek()) && hideCard());
addEventListener("blur", hideCard);
