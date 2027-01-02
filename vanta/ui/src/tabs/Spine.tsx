// The spine beside a list that is longer than the window: one tick for each tab, and the scrollbar at the same time.
import { useEffect } from "preact/hooks";
import { useSignal } from "@preact/signals";
import type { RefObject } from "preact";
import { useCanvas } from "../dial/canvas";
import { tabs } from "../state/store";
import * as act from "./act";
import { rowsOf } from "./rows";

export function Spine({ list }: { list: RefObject<HTMLElement | null> }) {
  /** What part of the list is seen: from, to, 0 to 1. Nothing when all of it is. */
  const seen = useSignal<[number, number] | null>(null), state = tabs.value;
  useEffect(() => {
    const element = list.current!, look = () => {
      const { scrollTop: y, clientHeight: h, scrollHeight: all } = element;
      const next = all > h + 4 ? ([y / all, (y + h) / all] as [number, number]) : null, now = seen.peek();
      if (next?.join() !== now?.join()) seen.value = next;
    };
    look();
    const watch = new ResizeObserver(look);
    watch.observe(element);
    for (const child of element.children) watch.observe(child);
    element.addEventListener("scroll", look, { passive: true });
    return () => (watch.disconnect(), element.removeEventListener("scroll", look));
  }, []);
  const rows = rowsOf(state, state.space), part = seen.value;
  const ref = useCanvas((g, w, h, token, px) => {
    if (!part) return;
    const [from, to] = part, step = h / Math.max(1, rows.length), ticks = Math.max(px, Math.min(1, step / 2));
    rows.forEach((row, i) => {
      const y = Math.round((i + 0.5) * step / px) * px, inside = (i + 0.5) / rows.length, on = row.tabs.some((t) => t.id === state.active);
      const folder = row.kind === "folder" ? row.folder : row.path.at(-1);
      // The tab in front is the one long mark: a pointer on the scale.
      g.fillStyle = on ? token("--point") : folder ? token(`--${act.COLOURS.find(([c]) => c === folder.color)?.[0] ?? "ink2"}`) : token(inside >= from && inside <= to ? "--mark" : "--mark-off");
      g.globalAlpha = on || (inside >= from && inside <= to) ? 1 : 0.55;
      const long = on ? w : row.kind === "folder" ? 7 : 4;
      g.fillRect(w - long, y, long, on ? 2 : ticks);
    });
  }, [rows, part, state.active]);
  const to = (e: PointerEvent) => {
    const element = list.current!, { top, height } = (e.currentTarget as HTMLElement).getBoundingClientRect();
    element.scrollTop = ((e.clientY - top) / height) * element.scrollHeight - element.clientHeight / 2;
  };
  return <canvas class="t-spine" ref={ref} hidden={!part} aria-hidden="true" onPointerDown={(e) => (e.currentTarget.setPointerCapture(e.pointerId), to(e))} onPointerMove={(e) => e.buttons === 1 && to(e)} />;
}
