// VANTA's own pages: everything at `vanta://` except VANTA Search, which is a web page. A feature adds one with `addPage`.
import { signal } from "@preact/signals";
import type { ComponentChildren, FunctionComponent } from "preact";
import type { Tab } from "../api/gen/Tab";
import { call } from "../bridge";
import { Empty, Key, tell } from "../controls";
import "./pages.css";

export interface OwnPageInfo {
  /** `settings` for everything below `vanta://settings`. */
  name: string;
  title: string;
  /** `rest` is what follows the name: `["appearance", "theme"]`. */
  body: FunctionComponent<{ tab: Tab; rest: string[] }>;
}
const pages = signal<OwnPageInfo[]>([]);
export const addPage = (page: OwnPageInfo) => void (pages.value = [...pages.value.filter((p) => p.name !== page.name), page]);

export const pathOf = (url: string) => url.replace(/^vanta:\/\//, "").split(/[?#]/)[0]!.split("/").filter(Boolean).map((part) => {
  try {
    return decodeURIComponent(part);
  } catch {
    return part;
  }
});
/** Goes to one of VANTA's pages in this tab, or to the tab that already has it. */
export const goTo = (tab: Tab, url: string) => tell(call("tabs", { cmd: "navigate", tab: tab.id, url }));

export function OwnPage({ tab }: { tab: Tab }) {
  const [name = "", ...rest] = pathOf(tab.url), page = pages.value.find((p) => p.name === name);
  if (!page) return <div class="o-page"><Empty icon="page" title="There is no such page" action={<Key onClick={() => goTo(tab, "vanta://newtab")}>Open the new tab page</Key>}>VANTA has no page called “{name}”. It may belong to a newer version.</Empty></div>;
  const { body: Body } = page;
  return <div class="o-page" role="main" aria-label={page.title}><Body tab={tab} rest={rest} /></div>;
}

/** The frame of a page with sections: a title and a search at the left, what belongs to the section in the middle, and room beside it. */
export function Frame({ title, search, sections, now, go, head, children, aside }: {
  title: string;
  search?: ComponentChildren;
  /** With `gap`, one begins a new group. `level` is how deep it stands in a tree. */
  sections: readonly { id: string; title: string; gap?: boolean; level?: number }[];
  now: string | null;
  go(id: string): void;
  head: ComponentChildren;
  children: ComponentChildren;
  aside?: ComponentChildren;
}) {
  return (
    <div class="o-frame">
      <nav class="o-nav scroll" aria-label={title}>
        <h1>{title}</h1>
        {search}
        <div class="o-sections">
          {sections.map(({ id, title, gap, level }) => <button key={id} type="button" dir={level === undefined ? undefined : "auto"} style={level ? { paddingInlineStart: `${8 + Math.min(level, 6) * 13}px` } : undefined} data-gap={gap || undefined} aria-current={id === now ? "page" : undefined} onClick={() => go(id)}>{title}</button>)}
        </div>
      </nav>
      <div class="o-main scroll" tabIndex={-1}>
        <div class="o-wide">
          <div class="o-middle">{head}{children}</div>
          {/* Its room stays when there is nothing in it, so the middle doesn't move from section to section. */}
          {aside ? <aside class="o-aside">{aside}</aside> : <div class="o-aside" />}
        </div>
      </div>
    </div>
  );
}
