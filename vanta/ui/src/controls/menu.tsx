// Menus: the application menu, context menus, submenus, and the list of a select.
import type { ComponentChildren } from "preact";
import { useLayoutEffect, useRef } from "preact/hooks";
import { Icon } from "../icons/Icon";
import type { IconName } from "../icons/icons";
import { plate } from "../motion";
import { focusable, isOpen, openLayer, type At, type Layer, type LayerWish } from "./layer";
import { heading } from "./place";
import { ariaKeys, keyWords, letters, typed } from "./words";

export interface Item {
  label: string;
  icon?: IconName;
  /** The colour of the icon, for folders. */
  color?: string;
  /** Like `Ctrl+T`, as the program writes it. */
  keys?: string;
  /** A few quiet words at the right. */
  note?: string;
  /** It can be on or off, and this is what it is now. */
  on?: boolean;
  /** One of several of which exactly one is on. */
  one?: boolean;
  off?: boolean;
  /** Can't be undone. */
  danger?: boolean;
  items?: Items | (() => Items);
  run?: () => void;
}
/** `-` is a line between groups, `row` a line with its own controls, such as the zoom buttons. */
export type Items = (Item | "-" | false | null | undefined | { label: string; row: ComponentChildren })[];

const LINE = "[data-line]:not(:disabled), [data-row] :is(button, input):not(:disabled)";

function Lines({ layer, items, label, list }: { layer: Layer; items: Items; label: string; list: boolean }) {
  const box = useRef<HTMLDivElement>(null);
  const word = useRef(letters()).current;
  const mine = useRef<{ sub?: Layer; of?: Element; timer: number; x: number; y: number }>({ timer: 0, x: 0, y: 0 }).current;
  const all = () => [...box.current!.querySelectorAll<HTMLElement>(LINE)];
  const shown = items.filter((i) => !!i).filter((i, at, now) => i !== "-" || (at > 0 && at < now.length - 1 && now[at - 1] !== "-"));
  const slot = shown.some((i) => i !== "-" && !("row" in i) && (i.icon || i.on !== undefined));

  const lit = useRef<ReturnType<typeof plate>>(null);
  useLayoutEffect(() => {
    lit.current = plate(box.current!, { items: ".v-line", kind: "silver", follow: false });
    return () => (clearTimeout(mine.timer), lit.current!.stop());
  }, []);

  const choose = (item: Item) => {
    let root = layer;
    while (root.parent) root = root.parent;
    root.close();
    item.run?.();
  };
  const open = (item: Item, at: Element, keyboard: boolean) => {
    if (mine.of === at && mine.sub && !mine.sub.gone) return keyboard ? focusable(mine.sub.box!)[0]?.focus() : undefined;
    mine.sub?.close();
    mine.of = at;
    at.setAttribute("aria-expanded", "true");
    mine.sub = openMenu(at, typeof item.items === "function" ? item.items() : item.items!, item.label, {
      parent: layer, side: "right", gap: 3, keyboard, closed: () => at.setAttribute("aria-expanded", "false"),
      // Opened by pointing, it waits: the keyboard stays on the line that opened it.
      ...(!keyboard && { first: () => at as HTMLElement }),
    });
  };
  const point = (e: PointerEvent, item?: Item) => {
    if (e.pointerType === "touch") return;
    const line = e.currentTarget as HTMLElement;
    const from = { x: mine.x, y: mine.y }, to = { x: e.clientX, y: e.clientY };
    if (from.x === to.x && from.y === to.y) return;
    Object.assign(mine, to);
    if (mine.sub && !mine.sub.gone && mine.of !== line && mine.sub.box) {
      const { x, y, width: w, height: h } = mine.sub.box.getBoundingClientRect();
      clearTimeout(mine.timer);
      if (heading(from, to, { x, y, w, h })) {
        // It may have stopped halfway: then the line under it counts after all.
        mine.timer = window.setTimeout(() => line.matches(":hover") && (mine.sub?.close(), line.focus({ preventScroll: true })), 260);
        return;
      }
      mine.sub.close();
    }
    if (document.activeElement === line) return;
    line.focus({ preventScroll: true });
    clearTimeout(mine.timer);
    if (item?.items) mine.timer = window.setTimeout(() => line.isConnected && document.activeElement === line && open(item, line, false), 130);
  };
  const keyDown = (e: KeyboardEvent) => {
    const lines = all();
    const at = lines.indexOf(document.activeElement as HTMLElement);
    const go = (to: number) => {
      const next = lines[(to + lines.length) % lines.length];
      mine.sub?.close();
      next?.focus({ preventScroll: true });
      next?.scrollIntoView({ block: "nearest" });
    };
    const row = lines[at]?.closest("[data-row]");
    /** Up and down pass a row of buttons as one line. */
    const step = (by: number) => {
      let to = at < 0 ? (by > 0 ? 0 : lines.length - 1) : at + by;
      while (row && lines[to] && row.contains(lines[to]!)) to += by;
      const into = lines[(to + lines.length) % lines.length]?.closest("[data-row]");
      go(into ? lines.findIndex((l) => into.contains(l)) : to);
    };
    const open = lines[at]?.getAttribute("aria-haspopup") && !list;
    if (e.key === "ArrowDown") step(1);
    else if (e.key === "ArrowUp") step(-1);
    else if (e.key === "Home" || e.key === "PageUp") go(0);
    else if (e.key === "End" || e.key === "PageDown") go(lines.length - 1);
    else if (e.key === "ArrowRight" && row) go(row.contains(lines[at + 1] ?? null) ? at + 1 : at);
    else if (e.key === "ArrowLeft" && row) go(row.contains(lines[at - 1] ?? null) ? at - 1 : at);
    else if (e.key === "ArrowRight" && open) lines[at]!.click();
    else if (e.key === "ArrowLeft" && layer.parent) layer.close();
    else if (e.key.length === 1 && e.key !== " " && !e.ctrlKey && !e.altKey && !e.metaKey) {
      const to = typed(lines.map((l) => l.dataset.line ?? ""), word(e.key), at);
      if (to >= 0) go(to);
    } else return;
    e.preventDefault();
    e.stopPropagation();
  };

  return (
    <div class="v-lines scroll" ref={box} role={list ? "listbox" : "menu"} tabIndex={-1} aria-label={label} onKeyDown={keyDown}
      onFocusIn={(e) => lit.current!.show((e.target as Element).closest<HTMLElement>(".v-line"))} onFocusOut={(e) => box.current!.contains(e.relatedTarget as Node) || lit.current!.show(null)}
      onContextMenu={(e) => e.preventDefault()}>
      {shown.map((item, i) => {
        if (item === "-") return <hr key={i} role={list ? "presentation" : "separator"} />;
        if ("row" in item) return <div key={i} class="v-line-row" data-row role="group" aria-label={item.label}>{item.row}</div>;
        const { label, icon, color, keys, note, on, one, off, danger, items: under } = item;
        return (
          <button
            key={i} type="button" class="v-line" data-line={label} tabIndex={-1} disabled={off} data-danger={danger}
            role={list ? "option" : on === undefined ? "menuitem" : one ? "menuitemradio" : "menuitemcheckbox"}
            {...(list ? { "aria-selected": !!on } : on !== undefined && { "aria-checked": on })}
            {...(under && { "aria-haspopup": "menu", "aria-expanded": "false" })}
            aria-keyshortcuts={keys && ariaKeys(keys)}
            onPointerMove={(e) => point(e, item)}
            onPointerDown={(e) => ((e.currentTarget as HTMLElement).dataset.down = "")}
            // Press the button, move to a line, let go: works as one movement too.
            onPointerUp={(e) => {
              const line = e.currentTarget as HTMLElement;
              if (e.button === 0 && !under && line.dataset.down === undefined && document.activeElement === line) choose(item);
              delete line.dataset.down;
            }}
            onClick={(e) => (under ? open(item, e.currentTarget as Element, e.detail === 0) : choose(item))}
          >
            {slot && (on ? <Icon name="check" /> : icon ? <span style={color && { color }} data-tint={color && ""}><Icon name={icon} /></span> : <i />)}
            <span class="cut" dir="auto">{label}</span>
            {note && <small dir="auto">{note}</small>}
            {keys && <kbd>{keyWords(keys)}</kbd>}
            {under && <Icon name="right" size={14} class="v-more" />}
          </button>
        );
      })}
    </div>
  );
}

export interface MenuWish extends Partial<Omit<LayerWish, "body" | "kind" | "at">> {
  /** Opened with the keyboard, so the first line gets it. */
  keyboard?: boolean;
  /** The lines are values to choose from, as in a select. */
  list?: boolean;
  /** At least as wide as what it belongs to. */
  wide?: boolean;
}

/** Opens a menu at an element or, as a context menu, at the mouse: `openMenu(e.currentTarget, items, "Tab")`. */
export function openMenu(at: At, items: Items, label: string, { keyboard, list = false, wide, ...wish }: MenuWish = {}): Layer | undefined {
  return openLayer({
    kind: "menu", at, ...(at instanceof Element ? {} : { gap: 0 }),
    first: (box) => {
      if (wide && at instanceof Element) box.style.minWidth = `${at.getBoundingClientRect().width}px`;
      const now = list && box.querySelector<HTMLElement>("[aria-selected=true]");
      now && now.scrollIntoView({ block: "nearest" });
      return now || (keyboard ? box.querySelector<HTMLElement>(LINE) : null);
    },
    ...wish,
    body: ({ layer }) => <Lines layer={layer} items={items} label={label} list={list} />,
  });
}

/** For `onContextMenu`: at the mouse, or at the element when it came from the keyboard. */
export function contextMenu(e: MouseEvent, items: Items, label: string) {
  e.preventDefault();
  e.stopPropagation();
  const keyboard = e.button !== 2 && (e as PointerEvent).pointerType === "";
  openMenu(keyboard ? (e.currentTarget as Element) : { x: e.clientX + 1, y: e.clientY + 1 }, items, label, { keyboard });
}

/** What a button that opens a menu needs: it opens on the way down, as Windows' own do. */
export function menuProps(items: () => Items, label: string, wish: MenuWish = {}) {
  return {
    "aria-haspopup": "menu" as const,
    onPointerDown: (e: PointerEvent) => void (e.button === 0 && e.pointerType === "mouse" && openMenu(e.currentTarget as Element, items(), label, wish)),
    onClick: (e: MouseEvent) => void ((e.detail === 0 || (e as PointerEvent).pointerType !== "mouse") && !isOpen(e.currentTarget as Element) && openMenu(e.currentTarget as Element, items(), label, { ...wish, keyboard: e.detail === 0 })),
    onKeyDown: (e: KeyboardEvent) => {
      if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
      e.preventDefault();
      openMenu(e.currentTarget as Element, items(), label, { ...wish, keyboard: true });
    },
  };
}
