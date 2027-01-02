// What can stand on the productive new tab page. Only things VANTA can fill with something true: a feature adds its own with
// `addWidget` when it is there. Which ones stand there, how large and in what order is the setting `appearance.widgets`.
import { signal } from "@preact/signals";
import type { ComponentChildren, FunctionComponent } from "preact";
import { useEffect, useState } from "preact/hooks";
import type { ClosedItem } from "../../api/gen/ClosedItem";
import { call } from "../../bridge";
import { Icon, isIcon, SiteIcon, tell, type IconName } from "../../controls";
import { spaces, tabs } from "../../state/store";

/** In columns and rows of the grid. */
export const SIZES = { small: [1, 1], wide: [2, 1], tall: [1, 2], large: [2, 2] } as const;
export type Size = keyof typeof SIZES;
export interface Widget {
  id: string;
  name: string;
  about: string;
  icon: IconName;
  sizes: readonly Size[];
  body: FunctionComponent<{ size: Size }>;
}
export const widgets = signal<Widget[]>([]);
export const addWidget = (widget: Widget) => void (widgets.value = [...widgets.value.filter((w) => w.id !== widget.id), widget]);

export interface Placed {
  id: string;
  size: Size;
}
/** From the setting, leaving out what this VANTA doesn't know: it stays in the setting, for the one that does. */
export function placed(setting: unknown, all: readonly Pick<Widget, "id" | "sizes">[]): Placed[] {
  const seen = new Set<string>();
  return (Array.isArray(setting) ? setting : []).flatMap((line) => {
    const [id = "", size = ""] = String(line).split(" "), widget = all.find((w) => w.id === id);
    if (!widget || seen.has(id)) return [];
    seen.add(id);
    return [{ id, size: widget.sizes.find((s) => s === size) ?? widget.sizes[0]! }];
  });
}
export const written = (list: readonly Placed[]) => list.map(({ id, size }) => `${id} ${size}`);

const Row = ({ icon, words, note, onClick }: { icon: ComponentChildren; words: string; note?: string; onClick: () => void }) => (
  <button type="button" class="n-row" onClick={onClick}>{icon}<span class="cut" dir="auto">{words}</span>{note && <small>{note}</small>}</button>
);

const ago = new Intl.RelativeTimeFormat(undefined, { style: "narrow" });
const since = (at: number) => {
  const minutes = Math.round((Date.now() - at) / 60_000);
  return minutes < 1 ? "now" : minutes < 60 ? ago.format(-minutes, "minute") : minutes < 1440 ? ago.format(-Math.round(minutes / 60), "hour") : ago.format(-Math.round(minutes / 1440), "day");
};
function Closed({ size }: { size: Size }) {
  const [list, take] = useState<ClosedItem[] | null>(null);
  // Something was closed or came back: the tabs changed.
  useEffect(() => void call<ClosedItem[]>("tabs", { cmd: "closed" }).then(take, () => take([])), [tabs.value.tabs.length]);
  if (!list) return null;
  if (!list.length) return <p class="n-none">What you close is kept here, so you can open it again.</p>;
  return <>{list.slice(0, size === "tall" || size === "large" ? 9 : 4).map((c) => <Row key={c.id} icon={c.kind === "tabs" ? <SiteIcon src={c.icon} /> : <Icon name={c.kind === "folder" ? "folder" : c.kind === "space" ? "space" : "window"} />} words={c.title || c.url} note={c.tabs > 1 ? `${c.tabs} tabs` : since(c.at)} onClick={() => tell(call("tabs", { cmd: "reopen", closed: c.id }))} />)}</>;
}
addWidget({ id: "closed", name: "Recently closed", about: "Open again what you closed", icon: "history", sizes: ["wide", "small", "tall", "large"], body: Closed });

function Spaces({ size }: { size: Size }) {
  const { space, tabs: all } = tabs.value;
  return <>{spaces.value.slice(0, size === "tall" ? 9 : 4).map((s) => {
    const count = all.filter((t) => t.space === s.id).length;
    return <Row key={s.id} icon={<span style={{ color: s.color ?? undefined, display: "flex" }}><Icon name={isIcon(s.icon) ? s.icon : "space"} /></span>} words={s.name} note={s.id === space ? "here" : `${count} ${count === 1 ? "tab" : "tabs"}`} onClick={() => s.id !== space && tell(call("spaces", { cmd: "switch", space: s.id }))} />;
  })}</>;
}
addWidget({ id: "spaces", name: "Spaces", about: "Go to another Space", icon: "space", sizes: ["small", "tall"], body: Spaces });
