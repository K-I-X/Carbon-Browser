// The bookmarks bar, for those who want it: a row under the address, with what is in the folder of that name.
import { effect } from "@preact/signals";
import { useLayoutEffect, useRef, useState } from "preact/hooks";
import type { Bookmark } from "../api/gen/Bookmark";
import { bookmarks, go } from "../address";
import { contextMenu, Icon, IconKey, isOpen, menuProps, openMenu, SiteIcon, type Items } from "../controls";
import { noDrag, over } from "../layout";
import { usePlate } from "../motion";
import { keep } from "../state/keep";
import { insets, shelf } from "../window/frame";
import { useRefs } from "../window/refs";
import { bookmarkItems } from "./BookmarksPage";
import { count, siteOf } from "./words";

export const barShown = keep("general.bookmarksBar", false);
export const ROW = 32;
effect(() => void (shelf.value = barShown.value ? ROW : 0));

const nameOf = (b: Bookmark) => b.title || siteOf(b.url ?? "");
const open = (b: Bookmark, e: { ctrlKey: boolean; shiftKey: boolean; button?: number }) => void go(b.url!, e.shiftKey ? "window" : e.ctrlKey || e.button === 1 ? "background" : "here");
/** A folder as a menu, its folders as menus in it. */
const folderItems = (folder: string): Items => {
  const list = bookmarks.value.filter((b) => b.parent === folder);
  return list.length ? list.map((b) => ({ label: nameOf(b), icon: b.url === null ? "folder" as const : "bookmark" as const, ...(b.url === null ? { items: () => folderItems(b.id) } : { run: () => void go(b.url!) }) })) : [{ label: "Nothing in it", off: true }];
};

export const BookmarksBar = () => barShown.value && <Row />;
function Row() {
  const list = bookmarks.value.filter((b) => b.parent === "bar"), box = useRef<HTMLElement>(null), rest = useRef<HTMLSpanElement>(null), [fit, setFit] = useState(Infinity);
  const [plate] = usePlate<HTMLElement>({ items: ".b-one" }), ref = useRefs<HTMLElement>((e) => void (box.current = e), plate, noDrag, over);
  // As many as there is room for; the others are in a menu at the end.
  useLayoutEffect(() => {
    const measure = () => {
      const all = [...box.current!.querySelectorAll<HTMLElement>(".b-one")], end = box.current!.clientWidth - 40;
      all.forEach((e) => (e.style.display = ""));
      const first = all.findIndex((e) => e.offsetLeft + e.offsetWidth > end), many = first < 0 ? Infinity : first;
      all.forEach((e, i) => (e.style.display = i < many ? "" : "none"));
      setFit(many);
    };
    const seen = new ResizeObserver(measure);
    seen.observe(box.current!);
    return () => seen.disconnect();
  }, [list.map((b) => b.id + b.title).join()]);
  return (
    <nav class="b-bar" aria-label="Bookmarks bar" ref={ref} style={{ left: `${insets.value[0]}px` }}>
      {list.map((b) => (
        <button key={b.id} type="button" class="b-one" data-tip={b.url === null ? undefined : `${nameOf(b)} · ${siteOf(b.url)}`} onContextMenu={(e) => contextMenu(e, bookmarkItems(b), nameOf(b))}
          {...(b.url === null ? menuProps(() => folderItems(b.id), nameOf(b)) : { onClick: (e: MouseEvent) => open(b, e), onAuxClick: (e: MouseEvent) => e.button === 1 && open(b, e) })}>
          {b.url === null ? <Icon name="folder" /> : <SiteIcon src={b.icon} name="bookmark" />}<span class="cut" dir="auto">{nameOf(b)}</span>
        </button>
      ))}
      {!list.length && <p class="second">The star in the address bar puts the page you are on here.</p>}
      {fit < list.length && <span class="b-rest" ref={rest}><IconKey icon="down" size="small" label={count(list.length - fit, "more bookmark")} aria-haspopup="menu" aria-expanded={isOpen(rest.current?.firstElementChild ?? null)}
        onClick={(e) => openMenu(e.currentTarget, list.slice(fit).map((b) => ({ label: nameOf(b), icon: b.url === null ? "folder" as const : "bookmark" as const, ...(b.url === null ? { items: () => folderItems(b.id) } : { run: () => void go(b.url!) }) })), "More bookmarks", { align: "end" })} /></span>}
    </nav>
  );
}
