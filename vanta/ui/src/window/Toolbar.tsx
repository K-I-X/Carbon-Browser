// The keys a person chose: at the end of the bar and at the foot of the sidebar. Every command with an icon can be one.
import { command, commands, run } from "../command/commands";
import { contextMenu, IconKey, type Items } from "../controls";
import { noDrag } from "../layout";
import { usePlate, useSort } from "../motion";
import { keep, type Kept } from "../state/keep";
import { useRefs } from "./refs";

const ids = (value: unknown) => Array.isArray(value) && value.every((v) => typeof v === "string");
export const bars: Record<"bar" | "side", Kept<string[]>> = {
  bar: keep("general.toolbar", ["tabs.split", "tabs.overview"], ids),
  side: keep("general.sideKeys", ["tabs.overview", "settings.open"], ids),
};
type Bar = keyof typeof bars;
/** Shows a command's key in a bar, or takes it away. */
export const pinTo = (bar: Bar, id: string, on: boolean) => bars[bar].set(on ? [...bars[bar].value.filter((i) => i !== id), id] : bars[bar].value.filter((i) => i !== id));

/** Every key there could be, by heading, with a tick at those that are there. */
const choices = (bar: Bar): Items => {
  const fit = commands.value.filter((c) => c.icon && !c.quiet && !c.ask), here = bars[bar].value;
  return [...Map.groupBy(fit, (c) => c.group)].map(([group, list]) => ({ label: group, items: () => list.map((c) => ({ label: c.title, icon: c.icon, on: here.includes(c.id), run: () => pinTo(bar, c.id, !here.includes(c.id)) })) }));
};
const keyItems = (bar: Bar, id: string): Items => {
  const other = bar === "bar" ? "side" : "bar";
  return [
    { label: "Take away", icon: "close", run: () => pinTo(bar, id, false) },
    !bars[other].value.includes(id) && { label: bar === "bar" ? "Put at the foot of the sidebar" : "Put in the toolbar", icon: bar === "bar" ? "sidebar" : "tabsTop", run: () => (pinTo(bar, id, false), pinTo(other, id, true)) },
    "-", { label: "Buttons", icon: "plus", items: () => choices(bar) },
  ];
};
export const barMenu = (e: MouseEvent, bar: Bar) => contextMenu(e, [{ label: "Buttons", icon: "plus", items: () => choices(bar) }], "Toolbar");

export function Toolbar({ bar }: { bar: Bar }) {
  const shown = bars[bar].value.filter((id) => command(id)?.icon);
  const [sorts] = useSort<HTMLDivElement>({
    items: ".w-tool", axis: "x", group: "tools", id: (e) => e.dataset.id!, name: (e) => command(e.dataset.id!)?.title ?? "",
    drop: (id, before, from) => {
      // Two bars, one group: a key can be carried from one to the other.
      const was = (from.element.dataset.bar as Bar) ?? bar;
      if (was !== bar) pinTo(was, id, false);
      const rest = bars[bar].value.filter((i) => i !== id), at = before === null ? rest.length : rest.indexOf(before);
      bars[bar].set(rest.toSpliced(at, 0, id));
    },
  });
  const [plate] = usePlate<HTMLDivElement>({ items: ".w-tool" });
  const ref = useRefs<HTMLDivElement>(sorts, plate, noDrag);
  return (
    <div class="w-tools" data-bar={bar} role="toolbar" aria-label={bar === "bar" ? "Tools" : "Sidebar tools"} ref={ref}>
      {shown.map((id) => {
        const c = command(id)!, { button: Button } = c;
        return (
          <span key={id} class="w-tool" data-id={id} onContextMenu={(e) => contextMenu(e, keyItems(bar, id), c.title)}>
            {Button ? <Button /> : <IconKey icon={c.icon!} label={c.title} keys={c.keys[0]} disabled={c.off?.()} pressed={c.on?.()} onClick={() => run(id)} />}
          </span>
        );
      })}
    </div>
  );
}
