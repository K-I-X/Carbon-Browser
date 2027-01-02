// The same tools for Preact: each gives a ref to put on the container.
import { useLayoutEffect, useMemo, useRef } from "preact/hooks";
import type { RefCallback } from "preact";
import { sort, type Sort, type SortWish } from "./drag.ts";
import { moves, type MovesWish } from "./moves.ts";
import { plate, type PlateWish } from "./plate.ts";

/** Calls `attach` when the element appears and what it returned when it goes. `attach` isn't called again on redraws. */
export function useAttached<E extends HTMLElement>(attach: (element: E) => () => void): RefCallback<E> {
  return useMemo(() => (element: E | null) => (element ? attach(element) : undefined), []);
}

/** Functions in a wish always see the newest draw, although the tool was made in the first one. */
function fresh<W extends object>(wish: W): W {
  const latest = useRef(wish);
  latest.current = wish;
  return useMemo(() => Object.fromEntries(Object.entries(wish).map(([key, value]) =>
    [key, typeof value === "function" ? (...args: unknown[]) => (latest.current[key as keyof W] as (...args: unknown[]) => unknown)?.(...args) : value])) as W, []);
}

/** Rows glide when the list changes. Use it in the component that draws the rows. */
export function useMoves<E extends HTMLElement>(wish: MovesWish): RefCallback<E> {
  const tool = useRef<ReturnType<typeof moves> | null>(null), own = fresh(wish);
  useLayoutEffect(() => void tool.current?.changed());
  return useAttached((element) => ((tool.current = moves(element, own)), () => (tool.current?.stop(), (tool.current = null))));
}
/** Rows glide and can be dragged. `sort.current?.lift(row)` lifts one from a menu. */
export function useSort<E extends HTMLElement>(wish: SortWish) {
  const tool = useRef<Sort | null>(null), own = fresh(wish);
  useLayoutEffect(() => void tool.current?.changed());
  const ref = useAttached<E>((element) => ((tool.current = sort(element, own)), () => (tool.current?.stop(), (tool.current = null))));
  return [ref, tool] as const;
}
/** The gliding plate. `plate.current?.show(item)` moves it by hand. */
export function usePlate<E extends HTMLElement>(wish: PlateWish) {
  const tool = useRef<ReturnType<typeof plate> | null>(null), own = fresh(wish);
  useLayoutEffect(() => void tool.current?.changed());
  const ref = useAttached<E>((element) => ((tool.current = plate(element, own)), () => (tool.current?.stop(), (tool.current = null))));
  return [ref, tool] as const;
}
