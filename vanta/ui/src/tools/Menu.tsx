// The three dots: every Browser Tool, the ones used most first, a field to find one, and a pin to keep it at hand. What a
// tool is called, its shortcut and what it does come from the one list of commands.
import { signal, useComputed, useSignal } from "@preact/signals";
import type { FunctionComponent } from "preact";
import { useLayoutEffect, useRef } from "preact/hooks";
import { command, commands, run, type Command } from "../command/commands";
import { query, ready, score } from "../command/fuzzy.ts";
import { Icon, IconKey, isOpen, keyWords, MenuKey, openMenu, openPopover, type Items, type Layer, Search } from "../controls";
import { noDrag } from "../layout";
import { usePlate } from "../motion";
import { activeTab } from "../state/store";
import { bars, pinTo } from "../window/Toolbar";
import { useRefs } from "../window/refs";

/** The tools by heading, in the order they are used. A tool that can't be done here isn't a command, so it isn't drawn. */
const TOOLS: [string, string[]][] = [
  ["Library", ["history.open", "bookmarks.open", "downloads.open"]],
  ["This page", ["page.find", "page.print", "page.pdf", "page.save", "page.picture", "page.reader", "page.readAloud", "page.translate", "page.copyLink", "page.share", "page.qr", "page.media", "page.pictureInPicture", "page.permissions"]],
  ["Tools", ["tools.calculator", "tools.tasks", "extensions.open", "page.devtools", "page.source", "page.openFile"]],
  ["VANTA", ["window.ghost", "spaces.new", "history.clear", "passwords.open", "bookmarks.bar", "bookmarks.import", "bookmarks.export", "accessibility.open", "settings.open"]],
];
const pinItems = (c: Command): Items => [
  { label: "Show in the toolbar", icon: "tabsTop", on: bars.bar.value.includes(c.id), run: () => pinTo("bar", c.id, !bars.bar.value.includes(c.id)) },
  { label: "Show in the sidebar", icon: "sidebar", on: bars.side.value.includes(c.id), run: () => pinTo("side", c.id, !bars.side.value.includes(c.id)) },
];
const isPinned = (id: string) => bars.bar.value.includes(id) || bars.side.value.includes(id);

function Zoom() {
  const tab = activeTab.value, off = command("page.zoomIn")?.off?.() ?? true;
  return (
    <div class="g-zoom" role="group" aria-label="Zoom">
      <span>Zoom</span>
      <IconKey icon="zoomOut" label="Zoom out" keys={command("page.zoomOut")?.keys[0]} disabled={off} onClick={() => run("page.zoomOut")} />
      <button type="button" class="g-size" disabled={off || command("page.zoomReset")?.off?.()} aria-label={`${Math.round((tab?.zoom ?? 1) * 100)}%. Back to normal size`} onClick={() => run("page.zoomReset")}>{Math.round((tab?.zoom ?? 1) * 100)}%</button>
      <IconKey icon="zoomIn" label="Zoom in" keys={command("page.zoomIn")?.keys[0]} disabled={off} onClick={() => run("page.zoomIn")} />
      <i />
      <IconKey icon="fullscreen" label="Full screen" keys={command("window.fullscreen")?.keys[0]} onClick={() => run("window.fullscreen")} />
    </div>
  );
}

function Tools({ close }: { close: () => void }) {
  const text = useSignal(""), at = useSignal(0), box = useRef<HTMLDivElement>(null);
  const groups = useComputed((): [string, Command[]][] => {
    const words = text.value.trim();
    if (!words) return TOOLS.map(([name, ids]): [string, Command[]] => [name, ids.map(command).filter((c) => !!c?.icon) as Command[]]).filter(([, list]) => list.length);
    // A tool of this menu comes before a command that fits as well.
    const q = query(words), mine = new Set(TOOLS.flatMap(([, ids]) => ids)), worth = (c: Command) => score(q, ready(c.title, c.group, c.words ?? "")) * (mine.has(c.id) ? 1.3 : 1);
    const found = commands.value.filter((c) => c.icon && !c.quiet).map((c) => [c, worth(c)] as const).filter(([, n]) => n > 0).sort((a, b) => b[1] - a[1]).slice(0, 12).map(([c]) => c);
    return found.length ? [["", found]] : [];
  });
  const all = groups.value.flatMap(([, list]) => list), lit = all[Math.min(at.value, all.length - 1)], place = lit ? all.indexOf(lit) : -1;
  const [plate, tool] = usePlate<HTMLDivElement>({ items: ".g-line", kind: "silver", follow: false });
  // The pin belongs to the lit line and stands beside it, where the keyboard finds it after the field.
  const pin = useRef<HTMLSpanElement>(null);
  useLayoutEffect(() => {
    const line = box.current!.querySelectorAll<HTMLElement>(".g-line")[place] ?? null;
    tool.current?.show(line);
    line?.scrollIntoView({ block: "nearest" });
    if (pin.current && line) pin.current.style.top = `${line.offsetTop}px`;
  });
  const go = (c?: Command) => {
    if (!c || c.off?.()) return;
    close();
    run(c.id);
  };
  /** At the line itself: a menu at the mouse would belong to nothing, and close this. */
  const more = (e: MouseEvent, c: Command) => (e.preventDefault(), e.stopPropagation(), c.ask || openMenu(e.currentTarget as Element, pinItems(c), c.title, { align: "end" }));
  let n = -1;
  return (
    <div class="g-box" onKeyDown={(e) => {
      const by = { ArrowDown: 1, ArrowUp: -1 }[e.key];
      if (by && all.length) at.value = (place + by + all.length) % all.length;
      else if (e.key === "Enter" && e.target instanceof HTMLInputElement) go(lit);
      else return;
      e.preventDefault();
      e.stopPropagation();
    }}>
      <Search label="Find a tool" placeholder="Find a tool" value={text.value} autofocus aria-controls="g-list" aria-activedescendant={place >= 0 ? `g-${place}` : undefined} onInput={(words) => ((text.value = words), (at.value = 0))} />
      {!text.value.trim() && <Zoom />}
      <div class="g-scroll scroll" ref={box}>
        <div id="g-list" role="listbox" aria-label="Browser Tools" ref={plate} onContextMenu={(e) => e.preventDefault()}>
          {groups.value.map(([name, list]) => (
            <div key={name} role="group" aria-label={name || "What fits"}>
              {name && <p class="g-name" aria-hidden="true">{name}</p>}
              {list.map((c) => {
                const i = ++n, off = c.off?.();
                return (
                  <div key={c.id} id={`g-${i}`} class="g-line" role="option" aria-selected={i === place} aria-disabled={off || undefined} data-id={c.id}
                    onPointerMove={(e) => (e.movementX || e.movementY) && (at.value = i)} onMouseDown={(e) => e.preventDefault()} onClick={() => go(c)} onContextMenu={(e) => more(e, c)}>
                    <Icon name={c.on?.() ? "check" : c.icon!} /><span class="cut">{c.title}{c.ask && "…"}</span>{c.keys[0] && <kbd>{keyWords(c.keys[0])}</kbd>}<i>{!c.ask && isPinned(c.id) && i !== place && <Icon name="pin" size={12} />}</i>
                  </div>
                );
              })}
            </div>
          ))}
        </div>
        {lit && !lit.ask && <span class="g-pin" ref={pin}><MenuKey key={lit.id} icon="pin" size="small" label={`Keep “${lit.title}” at hand`} data-pinned={isPinned(lit.id) || undefined} items={() => pinItems(lit)} wish={{ align: "end" }} /></span>}
        {!all.length && <p class="g-none">No tool is called that.</p>}
      </div>
    </div>
  );
}

const opener = signal<(() => void) | undefined>(undefined);
export const openTools = () => opener.value?.();
let key: HTMLElement | null = null;
/** A small tool opens where its name stands: below the three dots, or in the corner while the bar is away. */
export function openSmall(title: string, body: FunctionComponent<{ close: () => void }>, closed?: () => void) {
  const at = key?.getBoundingClientRect(), Body = body;
  let layer: Layer | undefined;
  layer = openPopover(at && at.top > 0 ? key! : { x: innerWidth - 8, y: 8 }, title, () => <div class="g-small"><h3>{title}</h3><Body close={() => layer?.close()} /></div>, { align: "end", gap: 7, closed });
}
export function ToolsKey() {
  const own = useRef<HTMLButtonElement>(null);
  const show = () => {
    let layer: Layer | undefined;
    layer = openPopover(own.current!, "Browser Tools", () => <Tools close={() => layer?.close()} />, { align: "end", gap: 7 });
  };
  useLayoutEffect(() => ((opener.value = show), () => void (opener.value = undefined)), []);
  return <IconKey ref={useRefs<HTMLButtonElement>((e) => void (own.current = key = e), noDrag)} icon="more" class="g-key" label="Browser Tools" keys={command("tools.open")?.keys[0]} aria-haspopup="dialog" aria-expanded={isOpen(own.current)} onClick={show} />;
}
