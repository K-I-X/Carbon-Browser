// History, bookmarks and downloads are three parts of one page.
import type { ComponentChildren } from "preact";
import { useEffect, useRef } from "preact/hooks";
import type { Tab } from "../api/gen/Tab";
import { call } from "../bridge";
import { go, type Where } from "../address";
import { Search, toast } from "../controls";
import { Frame, goTo } from "../pages/own";
import { activeTab, tabs } from "../state/store";
import { canDownload } from "./downloads";
import "./library.css";

interface Part {
  id: string;
  title: string;
  gap?: boolean;
  level?: number;
}
export function Library({ tab, now, below = [], find, text, type, head, children }: {
  tab: Tab;
  now: string;
  /** What this part is divided into. Going to one goes to `vanta://bookmarks/<id>`. */
  below?: readonly Part[];
  find: string;
  text: string;
  type(text: string): void;
  head: ComponentChildren;
  children: ComponentChildren;
}) {
  const parts: Part[] = [{ id: "history", title: "History" }, { id: "bookmarks", title: "Bookmarks" }, ...(canDownload.value ? [{ id: "downloads", title: "Downloads" }] : [])];
  return (
    <div class="l-page">
      <Frame title="Library" sections={[...parts, ...below]} now={now} search={<Search label={find} placeholder="Search" value={text} onInput={type} />} head={head}
        go={(id) => (type(""), goTo(tab, parts.some((p) => p.id === id) ? `vanta://${id}` : `vanta://bookmarks/${encodeURIComponent(id)}`))}>
        {children}
      </Frame>
    </div>
  );
}
/** To one of VANTA's pages: this tab when it is a blank one, otherwise the tab that has it, otherwise a new one. */
export function openPage(name: string) {
  const url = `vanta://${name}`, here = activeTab.value, there = tabs.value.tabs.find((t) => t.space === tabs.value.space && t.url.startsWith(url));
  if (there) return call("tabs", { cmd: "activate", tab: there.id });
  return here?.url === "vanta://newtab" ? call("tabs", { cmd: "navigate", tab: here.id, url }) : call("tabs", { cmd: "open", url, background: false, place: null });
}
/** Calls it when the page comes to the front, and when the window does. */
export function useFront(tab: Tab, come: () => void) {
  const front = activeTab.value?.id === tab.id, latest = useRef(come);
  latest.current = come;
  useEffect(() => {
    if (!front) return;
    latest.current();
    const again = () => latest.current();
    addEventListener("focus", again);
    return () => removeEventListener("focus", again);
  }, [front]);
}
/** The mouse's and the keyboard's ways to open a link, as on any page. */
export const whereOf = (e: MouseEvent | KeyboardEvent): Where => (e.shiftKey ? "window" : e.ctrlKey || ("button" in e && e.button === 1) ? "background" : "here");
export const openItems = (url: string) => [
  { label: "Open in a new tab", icon: "tab" as const, run: () => void go(url, "tab") },
  { label: "Open in the background", icon: "copy" as const, run: () => void go(url, "background") },
  { label: "Open in a new window", icon: "window" as const, run: () => void go(url, "window") },
];
export const copy = (text: string, what = "Copied") =>
  navigator.clipboard.writeText(text).then(() => void toast({ text: what, note: text.length > 80 ? `${text.slice(0, 80)}…` : text, icon: "check", name: "copied" }), () => void toast({ text: "Windows didn't let VANTA copy this.", bad: true, icon: "warning" }));
