// A list of thousands: only the lines on screen exist.
import type { ComponentChildren } from "preact";
import { useEffect, useLayoutEffect, useRef, useState } from "preact/hooks";
import { row } from "../look/look";
import { plate } from "../motion";
import { letters, px, typed } from "./words";

interface ListProps<T> {
  items: readonly T[];
  id: (item: T) => string;
  /** What a line says, for typing to find it and for screen readers. */
  words: (item: T) => string;
  label: string;
  line: (item: T, active: boolean) => ComponentChildren;
  /** A heading between lines, such as a day. It can't be picked. */
  heading?: (item: T) => boolean;
  onOpen?: (item: T, e: MouseEvent | KeyboardEvent) => void;
  onMenu?: (item: T, e: MouseEvent) => void;
  /** Any other key on a line: Delete, say. */
  onKey?: (item: T, e: KeyboardEvent) => void;
  /** The last lines are near: bring more. Called again only when there are other items. */
  onEnd?: () => void;
  /** In pixels. The height of a row, when missing. */
  height?: number;
  class?: string;
}

/** The keyboard stays on the list itself and `aria-activedescendant` names the line, because a line may not exist. */
export function List<T>({ items, id, words, label, line, heading, onOpen, onMenu, onKey, onEnd, height = row.value, class: more = "" }: ListProps<T>) {
  const box = useRef<HTMLDivElement>(null);
  const word = useRef(letters()).current;
  const [view, look] = useState({ top: 0, height: 0 });
  const [picked, pick] = useState<string | null>(null);
  const can = (i: number) => i >= 0 && i < items.length && !heading?.(items[i]!);
  const at = items.findIndex((i) => id(i) === picked);

  useLayoutEffect(() => {
    const element = box.current!;
    const seen = new ResizeObserver(() => look({ top: element.scrollTop, height: element.clientHeight }));
    seen.observe(element);
    return () => seen.disconnect();
  }, []);
  // Its line may be gone: then the one that took its place is next.
  const was = useRef(0);
  if (at >= 0) was.current = at;
  useEffect(() => {
    if (picked !== null && at < 0) go(was.current, -1);
  });

  // The plate under the line that is picked. It waits out of sight with its line.
  const under = useRef<ReturnType<typeof plate>>(null);
  useLayoutEffect(() => {
    under.current = plate(box.current!.firstElementChild as HTMLElement, { items: ".v-list-line", kind: "silver", follow: false });
    return under.current.stop;
  }, []);
  useLayoutEffect(() => under.current!.show(box.current!.querySelector<HTMLElement>("[aria-selected=true]")));

  const go = (to: number, way: number) => {
    to = Math.max(0, Math.min(items.length - 1, to));
    let found = to;
    while (found >= 0 && found < items.length && !can(found)) found += way;
    if (!can(found)) for (found = to; found >= 0 && found < items.length && !can(found);) found -= way;
    if (!can(found)) return pick(null);
    pick(id(items[found]!));
    const element = box.current!, top = found * height;
    // With its heading, when that is right above it.
    const from = found > 0 && !can(found - 1) ? top - height : top;
    if (from < element.scrollTop) element.scrollTop = from;
    else if (top + height > element.scrollTop + element.clientHeight) element.scrollTop = top + height - element.clientHeight;
    // Not waiting for the scroll event: the line must exist when a screen reader asks for it.
    look({ top: element.scrollTop, height: element.clientHeight });
  };
  const keyDown = (e: KeyboardEvent) => {
    if (e.target !== box.current) return;
    if (e.altKey) return void (at >= 0 && onKey?.(items[at]!, e));
    const page = Math.max(1, Math.floor(view.height / height) - 1);
    const here = at < 0 ? -1 : at;
    if (e.key === "ArrowDown") go(here + 1, 1);
    else if (e.key === "ArrowUp") go(at < 0 ? items.length - 1 : at - 1, -1);
    else if (e.key === "PageDown") go(here + page, 1);
    else if (e.key === "PageUp") go(at - page, -1);
    else if (e.key === "Home") go(0, 1);
    else if (e.key === "End") go(items.length - 1, -1);
    else if (e.key === "Enter" && at >= 0) onOpen?.(items[at]!, e);
    else if (e.key.length === 1 && e.key !== " " && !e.ctrlKey && !e.altKey && !e.metaKey) {
      const to = typed(items.map((i) => (heading?.(i) ? "" : words(i))), word(e.key), at);
      if (to >= 0) go(to, 1);
    } else return void (at >= 0 && onKey?.(items[at]!, e));
    e.preventDefault();
  };

  const first = Math.max(0, Math.floor(view.top / height) - 6);
  const last = Math.min(items.length, Math.ceil((view.top + view.height) / height) + 6);
  const end = view.height > 0 && last >= items.length;
  useEffect(() => void (end && onEnd?.()), [end, items.length]);
  const own = (i: number) => `${label.replace(/\W/g, "")}-${i}`;
  return (
    <div
      class={`v-list scroll ${more}`} role="listbox" aria-label={label} tabIndex={0} ref={box} aria-activedescendant={at >= first && at < last ? own(at) : undefined} style={{ "--line": `${height}px` }}
      onScroll={(e) => look({ top: e.currentTarget.scrollTop, height: e.currentTarget.clientHeight })}
      onKeyDown={keyDown} onFocus={(e) => e.target === box.current && at < 0 && e.currentTarget.matches(":focus-visible") && go(first ? first + 6 : 0, 1)}
      // The menu key acts on the line that is picked.
      onContextMenu={(e) => e.target === box.current && at >= 0 && onMenu?.(items[at]!, e)}
    >
      <div style={{ height: px(items.length * height) }}>
        {items.slice(first, last).map((item, n) => {
          const i = first + n;
          const style = { top: px(i * height), height: px(height) };
          if (!can(i)) return <div key={id(item)} class="v-list-heading" role="presentation" style={style}>{line(item, false)}</div>;
          return (
            <div
              key={id(item)} id={own(i)} class="v-list-line" role="option" aria-selected={i === at} aria-setsize={items.length} aria-posinset={i + 1} aria-label={words(item)} style={style}
              onPointerDown={(e) => e.button !== 1 && pick(id(item))} onClick={(e) => onOpen?.(item, e)} onAuxClick={(e) => e.button === 1 && onOpen?.(item, e)} onContextMenu={(e) => onMenu?.(item, e)}
            >
              {line(item, i === at)}
            </div>
          );
        })}
      </div>
    </div>
  );
}
