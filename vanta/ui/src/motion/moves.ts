// Rows that glide to their new places when a list changes. Call `changed()` after every change, before the screen is
// drawn. All measuring happens first and in one go; layout places are used, not seen ones, so changing the list again in
// the middle of a movement carries on smoothly.
import { body, hasBody } from "./body.ts";
import { life } from "./life.ts";

export interface Box {
  x: number;
  y: number;
  w: number;
  h: number;
}
/** Where an element is laid out inside `root`, whatever moves it at the moment. */
export function boxIn(element: HTMLElement, root: HTMLElement): Box {
  let x = 0, y = 0;
  for (let at: HTMLElement | null = element; at && at !== root; at = at.offsetParent as HTMLElement | null) {
    // Without a positioned root the chain runs past it; then the root's own place is taken off again.
    if (!root.contains(at)) return ((x -= root.offsetLeft), (y -= root.offsetTop), { x, y, w: element.offsetWidth, h: element.offsetHeight });
    x += at.offsetLeft;
    y += at.offsetTop;
  }
  return { x, y, w: element.offsetWidth, h: element.offsetHeight };
}

export interface MovesWish {
  /** Which elements in the container are rows. */
  items: string;
  /** What scrolls, when it isn't the container: rows far outside it are simply put in place. */
  scroll?: () => HTMLElement | null;
  /** Keep a removed row for a moment so that it can fade. */
  fade?: boolean;
}
export function moves(container: HTMLElement, { items, scroll, fade = true }: MovesWish) {
  let old: Map<HTMLElement, Box> | undefined;
  const look = () => new Map([...container.querySelectorAll<HTMLElement>(items)].filter((e) => !e.dataset.leaving).map((e) => [e, boxIn(e, container)]));
  const seen = new ResizeObserver(() => old && (old = look()));
  seen.observe(container);
  container.dataset.moves = "";

  return {
    changed() {
      const before = old, now = (old = look());
      if (!before || life.peek() === "off") return;
      const view = (scroll?.() ?? container).getBoundingClientRect(), own = container.getBoundingClientRect();
      const from = view.top - own.top + (scroll?.() ? 0 : container.scrollTop) - 80, to = from + view.height + 160;
      const near = (box: Box) => box.y + box.h > from && box.y < to;
      let added = 0;
      for (const [row, box] of now) {
        const was = before.get(row);
        if (!was) {
          // A whole list that appears is a page change, not forty rows.
          if (++added <= 12 && near(box) && before.size) body(row).jump({ opacity: 0, scale: 0.94 }).to({ opacity: 1, scale: 1 });
          continue;
        }
        const dx = was.x - box.x, dy = was.y - box.y;
        if (!dx && !dy) {
          if (hasBody(row)) body(row).to({ x: 0, y: 0 });
        } else if (near(box) || near(was)) body(row).shift(dx, dy).to({ x: 0, y: 0 });
        else if (hasBody(row)) body(row).jump({ x: 0, y: 0 });
      }
      if (!fade) return;
      let left = 0;
      for (const [row, box] of before) {
        if (now.has(row) || row.isConnected || !near(box) || ++left > 12) continue;
        row.dataset.leaving = "";
        row.inert = true;
        row.setAttribute("aria-hidden", "true");
        Object.assign(row.style, { position: "absolute", left: `${box.x}px`, top: `${box.y}px`, width: `${box.w}px`, height: `${box.h}px`, margin: "0", pointerEvents: "none" });
        container.append(row);
        row.animate({ opacity: 0, scale: 0.94 }, { duration: 110, easing: "ease-out", fill: "forwards" }).finished.then(() => row.remove(), () => row.remove());
      }
    },
    stop: () => seen.disconnect(),
  };
}
