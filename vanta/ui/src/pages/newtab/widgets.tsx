// What can stand on the productive new tab page. Only things VANTA can fill with something true: a feature adds its own with
// `addWidget` when it is there. Which ones stand there, how large and in what order is the setting `appearance.widgets`.
import { signal } from "@preact/signals";
import type { ComponentChildren, FunctionComponent } from "preact";
import { useEffect, useState } from "preact/hooks";
import type { ClosedItem } from "../../api/gen/ClosedItem";
import { call } from "../../bridge";
import { bookmarks, go } from "../../address";
import { Icon, isIcon, SiteIcon, tell, type IconName } from "../../controls";
import { spaces, tabs } from "../../state/store";
import type { Size } from "./options.ts";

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

const Row = ({ icon, words, note, onClick }: { icon: ComponentChildren; words: string; note?: string; onClick: (e: MouseEvent) => void }) => (
  <button type="button" class="n-row" onClick={onClick} onAuxClick={(e) => e.button === 1 && onClick(e)}>{icon}<span class="cut" dir="auto">{words}</span>{note && <small>{note}</small>}</button>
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

// shortcut: the pages in the bookmarks bar, without its folders; they come with the Browser Tools
function Favourites({ size }: { size: Size }) {
  const list = bookmarks.value.filter((b) => b.parent === "bar" && b.url);
  if (!list.length) return <p class="n-none">Press the star in the address bar, and the page stands here.</p>;
  return <>{list.slice(0, size === "tall" || size === "large" ? 9 : 4).map((b) => <Row key={b.id} icon={<SiteIcon src={b.icon} />} words={b.title || b.url!} onClick={(e) => void go(b.url!, e.ctrlKey || e.button === 1 ? "background" : "here")} />)}</>;
}
addWidget({ id: "favourites", name: "Favourites", about: "The pages you gave a star", icon: "star", sizes: ["small", "wide", "tall", "large"], body: Favourites });
