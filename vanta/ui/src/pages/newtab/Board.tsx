// The widgets of the productive page: a grid of four columns, to be rearranged by hand, by keyboard and from each one's menu.
import { useRef } from "preact/hooks";
import { contextMenu, IconKey, openMenu, type Items } from "../../controls";
import { useAttached, useSort } from "../../motion";
import { settings } from "../../state/store";
import { set } from "../../settings/change";
import { glassPlate } from "./plate";
import { type Placed, placed, SIZES, type Size, written } from "./options";
import { type Widget, widgets } from "./widgets";

const NAMES: Record<Size, string> = { small: "Small", wide: "Wide", tall: "Tall", large: "Large" };
const KEY = "appearance.widgets";
export const standing = () => placed(settings.value[KEY], widgets.value);
/** Lines of widgets this VANTA doesn't know stay where they were: at the end. */
const save = (list: readonly Placed[], words: string) => {
  const known = new Set(widgets.peek().map((w) => w.id)), others = ((settings.peek()[KEY] as string[] | undefined) ?? []).filter((line) => !known.has(line.split(" ")[0]!));
  return set(KEY, [...written(list), ...others], { undo: true, words });
};
export const place = (id: string, on: boolean) => {
  const list = standing(), widget = widgets.value.find((w) => w.id === id)!;
  return save(on ? [...list, { id, size: widget.sizes[0]! }] : list.filter((p) => p.id !== id), `${widget.name} ${on ? "added" : "taken away"}`);
};

export function Board({ top }: { top: number }) {
  const list = standing(), columns = Math.min(4, list.reduce((n, p) => n + SIZES[p.size][0], 0));
  const name = (row: HTMLElement) => widgets.value.find((w) => w.id === row.dataset.id)?.name ?? "";
  const [ref, sort] = useSort<HTMLDivElement>({
    items: ".n-widget", axis: "both", id: (row) => row.dataset.id!, name,
    drop: (id, before) => {
      const moved = list.find((p) => p.id === id)!, rest = list.filter((p) => p !== moved), at = before ? rest.findIndex((p) => p.id === before) : rest.length;
      return save(rest.toSpliced(at < 0 ? rest.length : at, 0, moved), "Widgets moved");
    },
  });
  const menu = (widget: Widget, now: Placed, card: HTMLElement): Items => [
    ...widget.sizes.map((size) => ({ label: NAMES[size], one: true, on: size === now.size, run: () => void save(list.map((p) => (p.id === now.id ? { ...p, size } : p)), `${widget.name} is ${NAMES[size].toLowerCase()} now`) })),
    "-",
    { label: "Move", icon: "drag", off: list.length < 2, run: () => sort.current?.lift(card) },
    { label: "Take away", icon: "close", run: () => void place(widget.id, false) },
  ];
  return (
    <div class="n-board scroll" style={{ top: `${top}px` }}>
      <div class="n-grid" ref={ref} style={{ "--count": columns }}>
        {list.map((now) => <Card key={now.id} now={now} widget={widgets.value.find((w) => w.id === now.id)!} menu={menu} />)}
      </div>
    </div>
  );
}
function Card({ now, widget, menu }: { now: Placed; widget: Widget; menu: (widget: Widget, now: Placed, card: HTMLElement) => Items }) {
  const own = useRef<HTMLElement | null>(null), [columns, rows] = SIZES[now.size], { body: Body } = widget;
  const ref = useAttached<HTMLElement>((e) => ((own.current = e), glassPlate(e)));
  return (
    <section class="n-widget" ref={ref} data-id={now.id} tabIndex={0} aria-label={widget.name} style={{ "--columns": columns, "--rows": rows }} onContextMenu={(e) => contextMenu(e, menu(widget, now, own.current!), widget.name)}>
      <header><h2>{widget.name}</h2><IconKey icon="more" label={`${widget.name}: size and place`} size="small" aria-haspopup="menu" onClick={(e) => openMenu(e.currentTarget, menu(widget, now, own.current!), widget.name, { align: "end", keyboard: e.detail === 0 })} /></header>
      <div class="n-body scroll"><Body size={now.size} /></div>
    </section>
  );
}
