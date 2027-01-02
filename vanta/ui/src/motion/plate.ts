// One plate under whatever the pointer or the keyboard is on, gliding from item to item. The edge that leads is quicker
// than the one that follows, so the plate stretches over both items on its way and a word is never without its ground.
import { life } from "./life.ts";
import { boxIn } from "./moves.ts";
import { PLATE, Spring, type Feel } from "./spring.ts";

export interface PlateWish {
  /** What it can lie under. Disabled ones are passed over. */
  items: string;
  /** soft: a little light, for lists and bars. silver: the plate with dark ink, for menus and what is chosen. */
  kind?: "soft" | "silver";
  /** false: only `show` moves it, for the plate under what is chosen. */
  follow?: boolean;
  /** Called with the item it goes to, or null when it leaves. */
  on?: (item: HTMLElement | null) => void;
}
const LEAD: Feel = { quick: PLATE.quick * 1.5, damp: 1 };

/** The container has to hold the items' places: it becomes `position: relative`. The item it is under has `data-under`. */
export function plate(container: HTMLElement, { items, kind = "soft", follow = true, on }: PlateWish) {
  const plate = document.createElement("div");
  plate.className = "m-plate";
  plate.dataset.kind = kind;
  plate.ariaHidden = "true";
  container.dataset.plate = "";
  container.append(plate);

  let under: HTMLElement | null = null, pressed = false;
  /** Dark ink goes with the silver, so on its way the plate takes each line's ink along: measured when it sets out. */
  let lines: [HTMLElement, number, number][] = [];
  const spring = new Spring([0, 0, 0, 0], PLATE, ([left, top, right, bottom]) => {
    plate.style.translate = `${left!.toFixed(2)}px ${top!.toFixed(2)}px`;
    plate.style.width = `${Math.max(0, right! - left!).toFixed(2)}px`;
    plate.style.height = `${Math.max(0, bottom! - top!).toFixed(2)}px`;
    for (const [line, x, y] of lines) line.toggleAttribute("data-under", !!under && x > left! && x < right! && y > top! && y < bottom!);
  });
  function aim(at: HTMLElement, now: boolean) {
    const { x, y, w, h } = boxIn(at, container), goal = [x, y, x + w, y + h];
    if (kind === "silver") lines = [...container.querySelectorAll<HTMLElement>(items)].map((line) => [line, boxIn(line, container)] as const).map(([line, b]) => [line, b.x + b.w / 2, b.y + b.h / 2]);
    if (now) return spring.jump(goal);
    const [left, top, right, bottom] = spring.at as [number, number, number, number];
    const across = x + x + w > left + right, down = y + y + h > top + bottom;
    spring.to(goal, [across ? PLATE : LEAD, down ? PLATE : LEAD, across ? LEAD : PLATE, down ? LEAD : PLATE]);
  }
  function show(item: HTMLElement | null, now = false) {
    if (item === under && !now) return;
    const first = !under;
    if (kind === "soft") under?.removeAttribute("data-under");
    under = item;
    if (!item) for (const [line] of lines) line.removeAttribute("data-under");
    plate.toggleAttribute("data-on", !!item);
    if (item) {
      if (kind === "soft") item.dataset.under = "";
      // Coming from nowhere it is simply there: a plate that flies in from the last place would tell a lie.
      aim(item, now || first);
    }
    on?.(item);
  }
  const itemAt = (target: EventTarget | null) => {
    const item = target instanceof Element ? target.closest<HTMLElement>(items) : null;
    return item && container.contains(item) && !item.matches(":disabled, [aria-disabled=true]") ? item : null;
  };

  const leave = new AbortController(), { signal } = leave;
  if (follow) {
    container.addEventListener("pointerover", (e) => {
      if (e.pointerType === "touch" || pressed) return;
      const item = itemAt(e.target);
      // Over a gap between two items it waits where it is.
      if (item) show(item);
      else if ((e.target as Element).closest(items)) show(null);
    }, { signal });
    container.addEventListener("pointerleave", () => show(itemAt(document.activeElement)?.matches(":focus-visible") ? itemAt(document.activeElement) : null), { signal });
    // A press is never answered late: wherever the plate is, it is under the pressed item now.
    container.addEventListener("pointerdown", (e) => e.pointerType !== "touch" && itemAt(e.target) && show(itemAt(e.target), true), { signal, capture: true });
    container.addEventListener("focusin", (e) => e.target instanceof Element && e.target.matches(":focus-visible") && show(itemAt(e.target)), { signal });
    container.addEventListener("focusout", (e) => !container.contains(e.relatedTarget as Node) && !container.matches(":hover") && show(null), { signal });
  }
  // Rows were added, or the window changed: the item moved, so the plate moves with it, without a glide.
  const seen = new ResizeObserver(() => {
    if (!under) return;
    if (!under.isConnected) show(null);
    else if (!spring.moving) aim(under, true);
  });
  seen.observe(container);

  return {
    /** Puts it under an item (gliding), or takes it away. For menus that move through their lines by themselves. */
    show,
    /** The list changed around it. */
    changed: () => under && (under.isConnected ? aim(under, life.peek() === "off") : show(null)),
    /** While something is being dragged the plate has nothing to say. */
    quiet(on: boolean) {
      pressed = on;
      if (on) show(null);
    },
    stop() {
      leave.abort();
      seen.disconnect();
      for (const line of [under, ...lines.map(([line]) => line)]) line?.removeAttribute("data-under");
      plate.remove();
    },
  };
}
