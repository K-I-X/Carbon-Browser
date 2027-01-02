// The new tab page: the wallpaper, the day's dial, and the glass one searches with. Two arrangements; only what moves between
// them is different, so going from one to the other is a movement and not another page.
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "preact/hooks";
import type { Tab } from "../../api/gen/Tab";
import { Finder, from, offerField, pick } from "../../address";
import { Line } from "../../address/Field";
import { Suggestions } from "../../address/List";
import { Icon, Key } from "../../controls";
import { DayDial } from "../../dial/DayDial";
import { DialTime } from "../../dial/DialTime";
import { body, PANEL, useAttached } from "../../motion";
import { activeTab, settings, shown } from "../../state/store";
import { glass, onWallpaper, Wallpaper } from "../../wallpaper";
import { Board } from "./Board";
import { places } from "./places";
import { Stars, stars } from "./Stars";
import { changing } from "./Change";
import { optionsOf } from "./options";
import "./newtab.css";

function Glass({ top, width, front }: { top: number; width: number; front: boolean }) {
  const of = useMemo(() => new Finder(), []), field = useRef<HTMLInputElement>(null), element = useRef<HTMLDivElement | null>(null);
  const lit = of.items.value[of.at.value], open = of.open.value && of.items.value.length > 0;
  const attach = useAttached<HTMLDivElement>((e) => {
    element.current = e;
    const ends = [glass(e), onWallpaper(e)];
    body(e).jump({ h: 56 });
    return () => ends.forEach((end) => end());
  });
  useEffect(() => of.end, []);
  useEffect(() => (offerField("newtab", field.current), () => offerField("newtab", null)), []);
  // A new tab is for typing. Only a dialog keeps the keyboard.
  useEffect(() => void (front && !document.activeElement?.closest("[role=dialog]") && field.current?.focus()), [front]);
  const room = useRef(0);
  room.current = Math.max(120, (element.current?.parentElement?.clientHeight ?? 800) - top - 56 - 20);
  // The suggestions grow out of the glass. Its height is a spring's, so more letters in the middle of it only send it elsewhere.
  useLayoutEffect(() => {
    const list = element.current!.querySelector<HTMLElement>(".a-list")!;
    list.style.maxHeight = `${room.current}px`;
    body(element.current!).to({ h: 56 + (open ? Math.min(room.current, list.scrollHeight) + 1 : 0) }, PANEL);
  }, [of.items.value, open, top]);
  const done = () => {
    of.close();
    of.text.value = "";
    field.current?.blur();
  };
  return (
    <div class="n-glass" ref={attach} role="search" data-open={open || undefined} style={{ top: `${top}px`, width: `${width}px`, "--wide": `${width}px` }}>
      <label class="n-field">
        <Icon name={lit ? from(lit).icon : "search"} />
        <Line of={of} field={field} list="a-new" placeholder="Search or type an address" done={done} />
      </label>
      <Suggestions of={of} id="a-new" pick={pick(of, done)} />
    </div>
  );
}

export function NewTab({ tab }: { tab: Tab }) {
  const box = useRef<HTMLDivElement>(null), [[width, height], size] = useState<[number, number]>([0, 0]);
  const get = <T,>(key: string, otherwise: T) => (settings.value[key] as T | undefined) ?? otherwise;
  const wallpaper = get<string>("appearance.wallpaper", "metal"), productive = get<string>("appearance.newTab", "minimal") === "productive", clock = get("appearance.clock", true);
  useLayoutEffect(() => {
    // Behind another tab it has no size, and stays as it was: what was typed in it is still there.
    const look = () => box.current!.clientWidth && size([box.current!.clientWidth, box.current!.clientHeight]);
    look();
    const seen = new ResizeObserver(look);
    seen.observe(box.current!);
    return () => seen.disconnect();
  }, []);
  const place = places(width, height, productive), front = activeTab.value?.id === tab.id;
  const starred = stars().length, below = clock ? place.board : Math.round(height * 0.12) + 82;
  return (
    <div class="n-page" ref={box} data-changing={(front && changing.value) || undefined}>
      {width > 0 && <>
        {/* Not behind another tab: each one holds on to the graphics card, and there is room for about sixteen. */}
        {shown.value.includes(tab.id) && <Wallpaper id={wallpaper} source={get("appearance.wallpaperFile", "")} options={optionsOf(get("appearance.wallpaperOptions", []), wallpaper)} />}
        {clock && <>
          <DayDial {...place.dial} />
          <div class="n-time" style={{ top: `${place.time}px`, "--figures": `300 ${place.figures}px/${place.figures}px var(--f)` }}><DialTime /></div>
        </>}
        <Glass top={clock ? place.field : Math.round(height * (productive ? 0.12 : 0.36))} width={place.wide} front={front} />
        {productive && starred > 0 && <Stars top={below} />}
        {productive && <Board top={below + (starred ? 82 : 0)} />}
        {!changing.value && <Key look="quiet" icon="edit" class="n-change" onClick={() => (changing.value = true)}>Change this page</Key>}
      </>}
    </div>
  );
}
