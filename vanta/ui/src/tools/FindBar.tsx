// Find in the page. It lies over the page's upper corner; the program marks the words and says how many there are.
import { signal } from "@preact/signals";
import { useEffect, useLayoutEffect, useRef } from "preact/hooks";
import type { FindCmd } from "../api/gen/FindCmd";
import type { InPage } from "../api/gen/InPage";
import { call, on } from "../bridge";
import { command } from "../command/commands";
import { Icon, IconKey, tell } from "../controls";
import { over, remeasure } from "../layout";
import { ms } from "../look/look";
import { activeSplit, activeTab, isOwnPage } from "../state/store";
import { insets, overview, panel, wideness } from "../window/frame";
import { useRefs } from "../window/refs";
import { placeOf } from "../window/Stage";

declare module "../bridge" {
  interface Areas {
    find: FindCmd;
  }
}
interface Wish {
  text: string;
  matchCase: boolean;
  wholeWord: boolean;
}
/** Which tabs have it open, and what each looks for. */
const wishes = signal<ReadonlyMap<string, Wish>>(new Map());
const places = signal<ReadonlyMap<string, InPage>>(new Map());
/** What was looked for last stands there next time, selected. */
let last: Wish = { text: "", matchCase: false, wholeWord: false };
/** Counts the presses of Ctrl+F: each puts the cursor into the field. */
const asked = signal(0);
on<InPage>("find.state", (now) => void (places.value = new Map(places.value).set(now.tab, now)));

const put = <T,>(map: ReadonlyMap<string, T>, key: string, value: T | undefined) => {
  const next = new Map(map);
  if (value === undefined) next.delete(key);
  else next.set(key, value);
  return next;
};
let starts = 0;
/** One that the next letter overtakes ends with an error that means nothing. */
function start(tab: string, wish: Wish) {
  const mine = ++starts;
  tell(call("find", { cmd: "start", tab, ...wish }).catch((error: unknown) => {
    if (mine === starts) throw error;
  }));
}
/** Another page knows nothing of what was found on the one before. */
const gone = (tab: string) => {
  starts++;
  wishes.value = put(wishes.value, tab, undefined);
  places.value = put(places.value, tab, undefined);
};
/** Ctrl+F. On a page of VANTA it goes to that page's own field. */
export function find() {
  const tab = activeTab.value;
  if (!tab) return;
  if (isOwnPage(tab.url)) return [...document.querySelectorAll<HTMLInputElement>(".o-page input[type=search]")].find((f) => f.checkVisibility())?.select();
  if (!wishes.value.has(tab.id)) {
    wishes.value = put(wishes.value, tab.id, last);
    if (last.text) start(tab.id, last);
  }
  asked.value++;
}
export const step = (cmd: "next" | "previous") => {
  const tab = activeTab.value;
  if (tab && wishes.value.get(tab.id)?.text) tell(call("find", { cmd, tab: tab.id }));
  else find();
};
/** For what lies over the page: its words aren't the page's. */
export const leaveFind = (tab: string) => void (wishes.value.has(tab) && (gone(tab), tell(call("find", { cmd: "stop", tab }))));
function close(tab: string) {
  gone(tab);
  tell(call("find", { cmd: "stop", tab }).then(() => call("window", { cmd: "focusPage" })));
}

export function FindBar() {
  const tab = activeTab.value, wish = tab && wishes.value.get(tab.id), box = useRef<HTMLDivElement>(null), ref = useRefs<HTMLDivElement>((e) => void (box.current = e), over), field = useRef<HTMLInputElement>(null);
  const url = tab?.url.split("#")[0], was = useRef({ id: tab?.id, url });
  useEffect(() => {
    if (was.current.id === tab?.id && was.current.url !== url && wish) tab && gone(tab.id);
    was.current = { id: tab?.id, url };
  }, [tab?.id, url]);
  useLayoutEffect(() => {
    if (!wish) return;
    box.current!.animate([{ opacity: 0, translate: "0 calc(-10px * var(--move))" }, {}], { duration: ms(160), easing: "cubic-bezier(.2,.8,.2,1)" });
    remeasure();
  }, [!!wish]);
  useLayoutEffect(() => {
    if (!asked.value || !field.current) return;
    field.current.focus();
    field.current.select();
  }, [asked.value]);
  // Read, so that it moves along when the page does.
  void [insets.value, wideness.value, activeSplit.value, panel.value];
  if (!tab || !wish || overview.value) return null;
  const [x, y, w] = placeOf(tab.id) as [number, number, number, number], now = places.value.get(tab.id), set = (more: Partial<Wish>) => {
    last = { ...wish, ...more };
    wishes.value = put(wishes.value, tab.id, last);
    if (!last.text) places.value = put(places.value, tab.id, undefined);
    start(tab.id, last);
  };
  const none = !!wish.text && now?.count === 0, said = !wish.text || !now ? "" : none ? "Not found" : `${now.at} of ${now.count.toLocaleString("en")}`;
  const keys = (id: string) => command(id)?.keys[0];
  return (
    <div class="f-bar" ref={ref} role="search" aria-label="Find on the page" data-none={none || undefined} style={{ left: `${x + Math.max(0, w - 420 - 14)}px`, top: `${y}px`, width: `${Math.min(w, 420)}px` }}
      onKeyDown={(e) => {
        if (e.key === "Escape") close(tab.id);
        else if (e.key === "Enter" && e.target === field.current && !e.isComposing) step(e.shiftKey ? "previous" : "next");
        else return;
        e.preventDefault();
        e.stopPropagation();
      }}>
      <label class="f-field"><Icon name="find" /><input ref={field} value={wish.text} dir="auto" aria-label="Words to find" placeholder="Find on this page" autocomplete="off" spellcheck={false} maxLength={500} onInput={(e) => set({ text: e.currentTarget.value })} /><output aria-live="polite">{said}</output></label>
      <button type="button" class="f-wish" aria-pressed={wish.matchCase} aria-label="Match capitals" data-tip="Match capitals" onClick={() => set({ matchCase: !wish.matchCase })}>Aa</button>
      <button type="button" class="f-wish" aria-pressed={wish.wholeWord} aria-label="Whole words only" data-tip="Whole words only" onClick={() => set({ wholeWord: !wish.wholeWord })}><u>ab</u></button>
      <IconKey icon="up" size="small" label="The one before" keys={keys("page.findPrevious")} disabled={!now?.count} onClick={() => step("previous")} />
      <IconKey icon="down" size="small" label="The next one" keys={keys("page.findNext")} disabled={!now?.count} onClick={() => step("next")} />
      <IconKey icon="close" size="small" label="Close" onClick={() => close(tab.id)} />
    </div>
  );
}
