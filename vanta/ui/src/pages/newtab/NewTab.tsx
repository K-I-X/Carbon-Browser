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
import { activeTab, settings } from "../../state/store";
import { glass, onWallpaper, Wallpaper } from "../../wallpaper";
import { Board } from "./Board";
import { Change, changing } from "./Change";
import { optionsOf } from "./options";
import "./newtab.css";

/** Where everything stands, from the size of the page. */
export function places(width: number, height: number, productive: boolean) {
  // Low pages pull together; very large ones take their time.
  const k = Math.max(0.62, Math.min(1.35, height / 852)), at = (n: number) => Math.round(n * k);
  const dial = productive ? { top: at(194), band: 44, pointer: Math.round(44 * Math.min(1, k)) } : { top: at(276), band: 54, pointer: Math.round(56 * Math.min(1, k)) };
  const field = productive ? at(286) : at(430);
  return { dial: { ...dial, depth: Math.max(200, height - dial.top + 60) }, time: at(productive ? 30 : 74), figures: at(productive ? 48 : 68), field, board: field + 56 + 26, wide: Math.min(640, width - 32) };
}

function Glass({ top, width }: { top: number; width: number }) {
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
  const room = useRef(0);
  room.current = Math.max(120, (element.current?.parentElement?.clientHeight ?? 800) - top - 56 - 20);
  // The suggestions grow out of the glass. Its height is a spring's, so more letters in the middle of it only send it elsewhere.
  useLayoutEffect(() => {
    const list = element.current!.querySelector<HTMLElement>(".a-list")!;
    list.style.maxHeight = `${room.current}px`;
    body(element.current!).to({ h: 56 + (open ? Math.min(room.current, list.scrollHeight) + 15 : 0) }, PANEL);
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
    const look = () => size([box.current!.clientWidth, box.current!.clientHeight]);
    look();
    const seen = new ResizeObserver(look);
    seen.observe(box.current!);
    return () => seen.disconnect();
  }, []);
  const place = places(width, height, productive), front = activeTab.value?.id === tab.id;
  return (
    <div class="n-page" ref={box} data-changing={(front && changing.value) || undefined}>
      {width > 0 && <>
        <Wallpaper id={wallpaper} options={optionsOf(get("appearance.wallpaperOptions", []), wallpaper)} />
        {clock && <>
          <DayDial top={place.dial.top} band={place.dial.band} depth={place.dial.depth} pointer={place.dial.pointer} />
          <div class="n-time" style={{ top: `${place.time}px`, "--figures": `300 ${place.figures}px/${place.figures}px var(--f)` }}><DialTime /></div>
        </>}
        <Glass top={clock ? place.field : Math.round(height * (productive ? 0.12 : 0.36))} width={place.wide} />
        {productive && <Board top={clock ? place.board : Math.round(height * 0.12) + 82} />}
        {!changing.value && <Key look="quiet" icon="edit" class="n-change" onClick={() => (changing.value = true)}>Change this page</Key>}
        {front && <Change />}
      </>}
    </div>
  );
}
