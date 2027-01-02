// `vanta://bookmarks/<folder>`: one folder at a time, or everything that fits what is searched for.
import { useEffect, useMemo, useState } from "preact/hooks";
import type { Bookmark } from "../api/gen/Bookmark";
import type { Tab } from "../api/gen/Tab";
import { bookmarks, go } from "../address";
import { call } from "../bridge";
import { Answers, ask, contextMenu, Empty, Field, Icon, IconKey, Key, List, MenuKey, openDialog, SiteIcon, tell, toast, type Items } from "../controls";
import { goTo } from "../pages/own";
import { exportBookmarks, importBookmarks, shown } from "./import";
import { copy, Library, openItems, whereOf } from "./Library";
import { webAddress } from "./netscape.ts";
import { count, siteOf } from "./words";

const inside = (id: string) => bookmarks.value.filter((b) => b.parent === id);
const isFixed = (b: Bookmark) => b.parent === null;
/** Folders in the order of the tree, with how deep each is. */
function tree(parent: string | null = null, level = 0): { folder: Bookmark; level: number }[] {
  return bookmarks.value.filter((b) => b.parent === parent && b.url === null).flatMap((folder) => [{ folder, level }, ...(level < 30 ? tree(folder.id, level + 1) : [])]);
}
const pathOf = (b: Bookmark): string => {
  const up = bookmarks.value.find((f) => f.id === b.parent);
  return up ? [pathOf(up), up.title].filter(Boolean).join(" / ") : "";
};
const all = (folder: Bookmark): number => inside(folder.id).reduce((n, b) => n + (b.url === null ? all(b) : 1), 0);

function Edit({ of, close }: { of: Bookmark; close: () => void }) {
  const [title, name] = useState(of.title), [url, at] = useState(of.url ?? ""), folder = of.url === null, address = folder ? null : (webAddress(url) ?? webAddress(`https://${url}`) ?? (url === of.url ? url : undefined));
  const [tried, tryIt] = useState(false);
  const save = () => {
    if (address === undefined) return tryIt(true);
    tell(call("bookmarks", { cmd: "save", bookmark: { ...of, title: title.trim() || (folder ? "Folder" : siteOf(address!)), url: address, ...(address !== of.url && { icon: null }) } }));
    close();
  };
  return (
    <form class="l-edit" onSubmit={(e) => (e.preventDefault(), save())}>
      <label><span>Name</span><Field value={title} autofocus maxLength={500} onInput={name} /></label>
      {!folder && <label><span>Address</span><Field type="text" value={url} maxLength={8000} onInput={at} wrong={tried && address === undefined ? "This isn't the address of a website. It begins with https:// or http://." : undefined} /></label>}
      <Answers><Key look="main" type="submit">{of.id ? "Save" : folder ? "Make the folder" : "Add the bookmark"}</Key><Key look="quiet" onClick={close}>Cancel</Key></Answers>
    </form>
  );
}
const blank = (parent: string, url: string | null): Bookmark => ({ id: "", parent, title: "", url, icon: null, tags: [], space: null, added: 0 });
export const editBookmark = (of: Bookmark) => void openDialog(of.id ? (of.url === null ? "Rename the folder" : "Change the bookmark") : of.url === null ? "New folder" : "New bookmark", (close) => <Edit of={of} close={close} />);

/** One bookmark can be put back with a key, so it goes at once. A folder takes others with it, so that is asked. */
export async function remove(b: Bookmark) {
  const holds = b.url === null ? all(b) : 0;
  if (holds && !(await ask({ title: `Remove “${b.title}”?`, text: `The folder goes, and the ${count(holds, "bookmark")} in it.`, yes: "Remove the folder", danger: true })).yes) return;
  const removed = await call<string, "bookmarks">("bookmarks", { cmd: "remove", ids: [b.id] });
  toast({ text: b.url === null ? "Folder removed" : "Bookmark removed", note: b.title, icon: "trash", name: "removed", action: { label: "Undo", run: () => tell(call("bookmarks", { cmd: "putBack", removed })) } });
}
/** One place up or down in its folder. */
function shift(b: Bookmark, by: 1 | -1) {
  const list = inside(b.parent!), at = list.indexOf(b), to = at + by;
  if (to >= 0 && to < list.length) tell(call("bookmarks", { cmd: "move", ids: [b.id], parent: b.parent!, before: (by < 0 ? list[to] : list[to + 1])?.id ?? null }));
}
/** Every folder it can go to: not itself, nor what is in it. */
const folders = (b: Bookmark): Items => {
  let under = Infinity;
  return tree().flatMap(({ folder, level }) => {
    if (level <= under) under = Infinity;
    if (folder.id === b.id) under = level;
    return level > under || folder.id === b.id ? [] : [{ label: `${"\u2003".repeat(level)}${folder.title}`, icon: "folder" as const, off: folder.id === b.parent, run: () => tell(call("bookmarks", { cmd: "move", ids: [b.id], parent: folder.id, before: null })) }];
  });
};
/** What can be done with one, here and in the bookmarks bar. */
export const bookmarkItems = (b: Bookmark, enter?: () => void): Items => {
  const list = isFixed(b) ? [] : inside(b.parent!), at = list.indexOf(b), pages = b.url === null ? inside(b.id).filter((i) => i.url !== null) : [];
  return [
    ...(b.url !== null ? openItems(b.url) : [enter && { label: "Open the folder", icon: "folderOpen" as const, run: enter }, pages.length > 0 && { label: `Open all ${pages.length} in new tabs`, icon: "tab" as const, run: () => void openAll(pages) }]),
    "-", b.url !== null && { label: "Copy the address", icon: "link", run: () => void copy(b.url!) },
    !isFixed(b) && { label: b.url === null ? "Rename…" : "Change name or address…", icon: "edit", keys: "F2", run: () => editBookmark(b) },
    !isFixed(b) && { label: "Move to", icon: "folder", items: () => folders(b) },
    at > 0 && { label: "Move up", icon: "up", keys: "Alt+Up", run: () => shift(b, -1) }, at >= 0 && at < list.length - 1 && { label: "Move down", icon: "down", keys: "Alt+Down", run: () => shift(b, 1) },
    "-", !isFixed(b) && { label: b.url === null ? "Remove the folder" : "Remove", icon: "trash", keys: "Delete", run: () => tell(remove(b)) },
  ];
};
async function openAll(pages: readonly Bookmark[]) {
  if (pages.length > 15 && !(await ask({ title: `Open ${pages.length} tabs?`, yes: `Open ${pages.length} tabs` })).yes) return;
  for (const b of pages) await go(b.url!, "background");
}

export function BookmarksPage({ tab, rest }: { tab: Tab; rest: string[] }) {
  const [text, type] = useState(""), words = text.trim().toLowerCase().split(/\s+/).filter(Boolean), list = bookmarks.value, folder = list.find((b) => b.id === rest[0] && b.url === null) ?? list.find((b) => b.id === "bar");
  const enter = (id: string) => (type(""), goTo(tab, `vanta://bookmarks/${encodeURIComponent(id)}`));
  useEffect(() => ((shown.go = enter), () => void (shown.go = undefined)), [tab.id]);
  const parts = useMemo(() => tree().map(({ folder: f, level }, i) => ({ id: f.id, title: f.title, level, gap: !i })), [list]);
  if (!folder) return null;
  const found = words.length ? list.filter((b) => b.parent !== null && words.every((w) => `${b.title} ${b.url ?? ""}`.toLowerCase().includes(w))) : inside(folder.id);
  const line = (b: Bookmark) => (
    <>
      {b.url === null ? <Icon name="folder" /> : <SiteIcon src={b.icon} name="bookmark" />}<span class="cut l-name" dir="auto">{b.title || siteOf(b.url ?? "")}</span>
      <small class="cut l-site" dir="auto">{b.url === null ? count(all(b), "bookmark") : words.length ? pathOf(b) : siteOf(b.url)}</small>
      <IconKey icon="more" size="small" class="l-away" label={`What to do with ${b.title}`} tabIndex={-1} onClick={(e) => (e.stopPropagation(), contextMenu(e, bookmarkItems(b, () => enter(b.id)), b.title))} />
    </>
  );
  const path = pathOf(folder), more = (): Items => [
    { label: "New bookmark…", icon: "bookmark", run: () => editBookmark(blank(folder.id, "")) }, "-",
    ...(isFixed(folder) ? [] : [{ label: "Rename this folder…", icon: "edit" as const, run: () => editBookmark(folder) }, { label: "Remove this folder", icon: "trash" as const, run: () => tell(remove(folder).then(() => bookmarks.value.includes(folder) || enter(folder.parent!))) }, "-" as const]),
    { label: "Bring in from a file…", icon: "upload", run: importBookmarks }, { label: "Write all to a file", icon: "download", run: () => tell(exportBookmarks()) },
  ];
  return (
    <Library tab={tab} now={words.length ? "" : folder.id} below={parts} find="Search the bookmarks" text={text} type={type} head={
      <header class="l-head"><div>{path && !words.length && <p class="cut" dir="auto">{path}</p>}<h2 class="cut" dir="auto">{words.length ? `Bookmarks with “${text.trim()}”` : folder.title}</h2></div>
        {!words.length && <Key look="quiet" icon="folderAdd" onClick={() => editBookmark(blank(folder.id, null))}>New folder</Key>}<MenuKey icon="more" label="More about bookmarks" items={more} /></header>}>
      {found.length ? (
        <div class="l-list">
          <List<Bookmark>
            key={folder.id} items={found} id={(b) => b.id} label="Bookmarks" words={(b) => b.title || (b.url ?? "")} line={line} onOpen={(b, e) => (b.url === null ? enter(b.id) : void go(b.url, whereOf(e)))} onMenu={(b, e) => contextMenu(e, bookmarkItems(b, () => enter(b.id)), b.title)}
            onKey={(b, e) => {
              if (e.key === "Delete") tell(remove(b));
              else if (e.key === "F2") editBookmark(b);
              else if (e.altKey && (e.key === "ArrowUp" || e.key === "ArrowDown") && !words.length) shift(b, e.key === "ArrowUp" ? -1 : 1);
              else return;
              e.preventDefault();
            }}
          />
        </div>
      ) : words.length ? <Empty icon="search" title="No bookmark like that" action={<Key onClick={() => type("")}>Show the folder again</Key>}>Every word has to be in its name or its address.</Empty>
        : <Empty icon="star" title="Nothing in this folder" action={<Key icon="upload" onClick={importBookmarks}>Bring in from a file…</Key>}>The star in the address bar keeps the page you are on. Bookmarks of another browser come from the file it exports.</Empty>}
    </Library>
  );
}
