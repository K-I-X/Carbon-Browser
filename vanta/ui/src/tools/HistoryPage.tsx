// `vanta://history`: every visit, newest first, by day.
import { useEffect, useRef, useState } from "preact/hooks";
import type { HistoryCmd } from "../api/gen/HistoryCmd";
import type { Tab } from "../api/gen/Tab";
import type { Visit } from "../api/gen/Visit";
import { call } from "../bridge";
import { go } from "../address";
import { ask, contextMenu, Empty, IconKey, Key, List, SiteIcon, tell } from "../controls";
import { openClear } from "./Clear";
import { copy, Library, openItems, useFront, whereOf } from "./Library";
import { dayOf, siteOf, timeOf } from "./words";

declare module "../bridge" {
  interface Areas {
    history: HistoryCmd;
  }
}

const PART = 200;
type Line = Visit | { day: string };
const isDay = (line: Line): line is { day: string } => "day" in line;
/** A heading before the first visit of each day. */
export const withDays = (visits: readonly Visit[], now = Date.now()): Line[] => visits.flatMap((v, i) => {
  const day = dayOf(v.at, now);
  return i && dayOf(visits[i - 1]!.at, now) === day ? [v] : [{ day }, v];
});
/** The person said that single visits can go without a question, until the window closes. */
let sure = false;

export function HistoryPage({ tab }: { tab: Tab }) {
  const [text, type] = useState(""), [{ visits, more }, set] = useState<{ visits: Visit[] | null; more: boolean }>({ visits: null, more: false });
  // Only the newest question counts: an older answer may come later.
  const asked = useRef(0), words = text.trim();
  const load = (after: Visit | null) => {
    const mine = ++asked.current, old = after ? (visits ?? []) : [], limit = after ? PART : Math.min(500, Math.max(PART, visits?.length ?? 0));
    const about = words ? { cmd: "search" as const, text: words, after, limit } : { cmd: "list" as const, after, limit };
    tell(call<Visit[], "history">("history", about).then((found) => void (mine === asked.current && set({ visits: [...old, ...found], more: found.length === limit }))));
  };
  const first = useRef(true);
  useFront(tab, () => load(null));
  useEffect(() => void (first.current ? (first.current = false) : load(null)), [words]);

  const forget = async (v: Visit) => {
    if (!sure) {
      const { yes, remember } = await ask({ title: "Forget this visit?", text: `“${v.title || siteOf(v.url)}”, ${dayOf(v.at)} ${timeOf(v.at)}, leaves the history. That can't be undone.`, yes: "Forget it", danger: true, remember: "Don't ask again for single visits" });
      if (!yes) return;
      sure = remember;
    }
    await call("history", { cmd: "delete", visits: [v.id] });
    set((now) => ({ ...now, visits: now.visits!.filter((one) => one.id !== v.id) }));
  };
  const line = (l: Line) => isDay(l) ? l.day : (
    <>
      <time class="l-time">{timeOf(l.at)}</time><SiteIcon src={l.icon} /><span class="cut l-name" dir="auto">{l.title || siteOf(l.url)}</span><small class="cut l-site" dir="ltr">{siteOf(l.url)}</small>
      <IconKey icon="close" size="small" class="l-away" label="Forget this visit" tabIndex={-1} onClick={(e) => (e.stopPropagation(), tell(forget(l)))} />
    </>
  );
  return (
    <Library tab={tab} now="history" find="Search the history" text={text} type={type} head={
      <header class="l-head"><div><h2>{words ? `Visits with “${words}”` : "History"}</h2></div><Key look="quiet" icon="trash" onClick={openClear}>Clear browsing data…</Key></header>}>
      {visits?.length ? (
        <div class="l-list">
          <List<Line>
            items={withDays(visits)} id={(l) => (isDay(l) ? l.day : String(l.id))} label="Visits" words={(l) => (isDay(l) ? l.day : `${l.title || l.url}, ${siteOf(l.url)}, ${timeOf(l.at)}`)} heading={isDay} line={line} onEnd={more ? () => load(visits.at(-1)!) : undefined}
            onOpen={(l, e) => !isDay(l) && void go(l.url, whereOf(e))} onKey={(l, e) => e.key === "Delete" && !isDay(l) && tell(forget(l))}
            onMenu={(l, e) => !isDay(l) && contextMenu(e, [...openItems(l.url), "-", { label: "Copy the address", icon: "link", run: () => void copy(l.url) }, { label: "Show all from this site", icon: "filter", run: () => type(siteOf(l.url)) }, "-", { label: "Forget this visit", icon: "close", danger: true, run: () => tell(forget(l)) }], l.title || siteOf(l.url))}
          />
        </div>
      ) : visits && (words ? <Empty icon="search" title="No visit like that" action={<Key onClick={() => type("")}>Show the whole history</Key>}>Every word has to be in the page's title or its address.</Empty>
        : <Empty icon="history" title="No visits yet">The pages you go to stand here, newest first. Ghost windows leave nothing behind.</Empty>)}
    </Library>
  );
}
