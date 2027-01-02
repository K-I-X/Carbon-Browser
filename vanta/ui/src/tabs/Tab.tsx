// One tab, in any list: its icon, its name, and the one thing worth knowing about it now.
import { signal } from "@preact/signals";
import { Component, type ComponentChild, type FunctionComponent } from "preact";
import { useLayoutEffect, useRef } from "preact/hooks";
import type { Folder } from "../api/gen/Folder";
import type { Split } from "../api/gen/Split";
import type { Tab } from "../api/gen/Tab";
import { contextMenu, Icon, isIcon, SiteIcon, type IconName } from "../controls";
import { target, useAttached } from "../motion";
import { isOwnPage } from "../state/store";
import * as act from "./act";
import { folderTarget } from "./carry";
import { folderMenu, tabMenu } from "./menus";
import { between } from "./rows";
import { since, unread } from "./times";

/** Drawn again only when what it is given is another: with 200 tabs, one that changes must not draw the others. */
export function steady<P extends object>(Inner: FunctionComponent<P>) {
  return class extends Component<P> {
    override shouldComponentUpdate(next: P) {
      return Object.keys(next).some((key) => next[key as keyof P] !== this.props[key as keyof P]);
    }
    override render(props: P): ComponentChild {
      return <Inner {...props} />;
    }
  };
}

/** Now, to the minute, for how long tabs have slept. */
const minute = signal(Date.now());
setInterval(() => document.hidden || (minute.value = Date.now()), 60_000);
document.addEventListener("visibilitychange", () => document.hidden || (minute.value = Date.now()));

const ownIcon = (url: string): IconName => (url.startsWith("vanta://settings") ? "settings" : url.startsWith("vanta://search") ? "search" : url.startsWith("vanta://newtab") ? "dial" : "page");
export const TabIcon = ({ tab, size }: { tab: Tab; size: number }) =>
  isIcon(tab.customIcon) ? <Icon name={tab.customIcon} size={size} /> : tab.url.startsWith("vanta://") ? <Icon name={ownIcon(tab.url)} size={size} /> : <SiteIcon src={tab.icon} size={size} />;

/** What state a tab is in, in words: for the card, and for screen readers after its name. */
export function stateOf(tab: Tab): string {
  if (tab.trouble === "crashed") return "Stopped working";
  if (tab.trouble === "frozen") return "Isn’t answering";
  if (tab.loading) return "Loading";
  if (tab.camera || tab.microphone) return `Is using the ${tab.camera ? "camera" : "microphone"}`;
  if (tab.audible) return tab.muted ? "Playing, muted" : "Playing sound";
  if (tab.muted) return "Muted";
  const slept = since(tab.lastActive, minute.value);
  if (tab.life === "asleep") return slept ? `Asleep for ${slept}` : "Asleep";
  if (tab.life === "unloaded") return slept ? `Resting for ${slept}, opens when you go to it` : "Opens when you go to it";
  return "";
}

/** One slot, one reading: what matters most first. Sound is also a button. */
export function Reading({ tab, pin }: { tab: Tab; pin?: boolean }) {
  if (tab.trouble) return <span class="t-read" data-bad><Icon name="warning" size={14} /></span>;
  if (tab.camera || tab.microphone) return <span class="t-read" data-live><Icon name={tab.camera ? "camera" : "mic"} size={14} /></span>;
  if (tab.loading) return <span class="t-read"><span class="t-loads"><i /><i /><i /></span></span>;
  if (tab.audible || tab.muted) {
    const what = `${tab.muted ? "Unmute" : "Mute"} ${act.nameOf(tab)}`;
    return (
      <button type="button" class="t-read t-sound" data-still tabIndex={-1} aria-label={what} data-tip={tab.muted ? "Unmute" : "Mute"} onClick={(e) => (e.stopPropagation(), act.mute([tab.id], !tab.muted))} onDblClick={(e) => e.stopPropagation()}>
        {tab.muted ? <Icon name="mute" size={14} /> : <span class="t-level"><i /><i /><i /></span>}
      </button>
    );
  }
  const wait = pin && unread(tab.title);
  if (wait) return <span class="t-read t-unread">{wait}</span>;
  if (tab.life === "awake" || isOwnPage(tab.url)) return null;
  const slept = since(tab.lastActive, minute.value);
  return <span class="t-read t-slept">{slept}</span>;
}

/** The name becomes a field. Enter and leaving keep what is typed, Escape doesn't. */
function Rename({ value, label, done }: { value: string; label: string; done: (name: string | null) => void }) {
  const field = useRef<HTMLInputElement>(null), over = useRef(false);
  const end = (name: string | null) => {
    if (over.current) return;
    over.current = true;
    const row = field.current?.closest<HTMLElement>(".t-row"), held = document.activeElement === field.current;
    done(name);
    act.renaming.value = null;
    if (held) row?.focus({ preventScroll: true });
  };
  useLayoutEffect(() => {
    field.current!.focus();
    field.current!.select();
  }, []);
  return (
    <input class="t-rename" ref={field} defaultValue={value} dir="auto" aria-label={label} data-still spellcheck={false}
      onKeyDown={(e) => {
        e.stopPropagation();
        if (e.key === "Enter" && !e.isComposing) end(e.currentTarget.value);
        else if (e.key === "Escape") e.preventDefault(), end(null);
      }}
      onBlur={(e) => end(e.currentTarget.value)} onClick={(e) => e.stopPropagation()} onDblClick={(e) => e.stopPropagation()} onPointerDown={(e) => e.stopPropagation()} />
  );
}

export type Where = "side" | "top";
/** Ids of the tabs in the order they are seen, in every list of the window. */
const order = () => [...document.querySelectorAll<HTMLElement>(document.querySelector(".t-grid") ? ".t-grid .t-pic" : ".t-list .t-row")].flatMap((r) => (r.dataset.tabs ?? "").split(" ").filter(Boolean));
/** What a click on a tab does, with Ctrl, Shift or the middle button too. */
export function clicks(tab: Tab, go: () => void) {
  return {
    onClick: (e: MouseEvent) => {
      if (e.shiftKey) act.pick(between(order(), act.anchor.id ?? act.tabOf(tab.id)!.id, tab.id));
      else if (e.ctrlKey) act.pick([tab.id], !act.picked.value.has(tab.id));
      else return (act.anchor.id = tab.id), go();
      if (!e.shiftKey) act.anchor.id = tab.id;
    },
    // Or the page would start to scroll by itself.
    onMouseDown: (e: MouseEvent) => void (e.button === 1 && e.preventDefault()),
    onAuxClick: (e: MouseEvent) => void (e.button === 1 && (e.stopPropagation(), act.close(act.meant(tab.id)))),
  };
}

export const Name = ({ id, name, rename, save }: { id: string; name: string; rename: boolean; save: (name: string | null) => void }) =>
  rename ? <Rename value={name} label={`Name for ${name}`} done={(to) => to !== null && to.trim() !== name && save(to.trim() || null)} /> : <span class="t-name" dir="auto"><span id={`n-${id}`}>{name}</span></span>;
/** The lines that show which folders a row is in. `lines` is their colours, outermost first. */
const Lines = ({ lines }: { lines: string }) => <>{lines && lines.split("|").map((c, i) => <i key={i} class="t-line" style={{ "--c": c, "--i": `${i}` }} />)}</>;
export const Close = ({ tab }: { tab: Tab }) => (
  <button type="button" class="t-x" data-still tabIndex={-1} aria-label={`Close ${act.nameOf(tab)}`} onClick={(e) => (e.stopPropagation(), act.close([tab.id]))} onDblClick={(e) => e.stopPropagation()}><Icon name="close" size={14} /></button>
);

interface Common {
  where: Where;
  depth: number;
  lines: string;
  /** The one Tab goes to: the others are reached with the arrows. */
  stop: boolean;
  rename: boolean;
  /** In the hand. */
  size: number;
}
export const TabRow = steady(({ tab, on, picked, pin = false, bare = false, where, depth, lines, stop, rename, size }: Common & { tab: Tab; on: boolean; picked: boolean; pin?: boolean; bare?: boolean }) => {
  const name = act.nameOf(tab), state = stateOf(tab);
  return (
    <div class="t-row" role="treeitem" aria-level={depth + 1} aria-selected={on} {...(state ? { "aria-label": `${name}, ${state.toLowerCase()}` } : { "aria-labelledby": `n-${tab.id}` })} tabIndex={stop ? 0 : -1}
      data-id={tab.id} data-tab={tab.id} data-tabs={tab.id} data-name={name} data-on={on || undefined} data-picked={picked || undefined} data-pin={pin || undefined} data-bare={bare || undefined}
      data-life={tab.life} data-sound={tab.audible || tab.muted || undefined} style={{ "--d": `${depth}` }}
      {...clicks(tab, () => act.activate(tab.id))} onDblClick={() => where === "side" && !pin && (act.renaming.value = tab.id)} onContextMenu={(e) => tabMenu(e, tab.id, where)}>
      <Lines lines={lines} />
      <span class="t-icon"><TabIcon tab={tab} size={size} /></span>
      <Name id={tab.id} name={name} rename={rename} save={(to) => act.send({ cmd: "rename", tab: tab.id, name: to })} />
      <Reading tab={tab} pin={pin} />
      <Close tab={tab} />
    </div>
  );
});

/** Two to four tabs joined: they are on the screen together. Each part is a tab of its own to click. */
export const SplitRow = steady(({ split, tabs, active, where, depth, lines, stop, size }: Omit<Common, "rename"> & { split: Split; tabs: string; /** Drawn again when one of these is another. */ faces: string; active: string | null }) => {
  const all = tabs.split(" ").flatMap((id) => act.tabOf(id) ?? []), front = all.some((t) => t.id === active);
  return (
    <div class="t-row t-split" role="treeitem" aria-level={depth + 1} aria-selected={front} tabIndex={stop ? 0 : -1} aria-label={`Split screen: ${all.map(act.nameOf).join(", ")}`}
      data-id={split.id} data-tabs={tabs} data-tab={front ? active! : all[0]!.id} data-name={all.map(act.nameOf).join(", ")} data-front={front || undefined} style={{ "--d": `${depth}` }}>
      <Lines lines={lines} />
      {all.map((tab) => (
        <div key={tab.id} class="t-part" data-tab={tab.id} data-on={tab.id === active || undefined} data-life={tab.life} {...clicks(tab, () => act.activate(tab.id))} onContextMenu={(e) => tabMenu(e, tab.id, where)}>
          <span class="t-icon"><TabIcon tab={tab} size={size} /></span>
          <span class="t-name" dir="auto"><span>{act.nameOf(tab)}</span></span>
          <Close tab={tab} />
        </div>
      ))}
    </div>
  );
});

const folderIcon = (f: Folder): IconName => (isIcon(f.icon) ? f.icon : f.collapsed ? "folder" : "folderOpen");
export const FolderRow = steady(({ folder, count, holds, where, depth, lines, stop, rename, size }: Common & { folder: Folder; count: number; holds: boolean }) => {
  const ref = useAttached<HTMLElement>((e) => target(e, folderTarget(folder.id)));
  return (
    <div class="t-row t-folder" role="treeitem" aria-level={depth + 1} aria-expanded={!folder.collapsed} aria-label={`${folder.name}, folder, ${act.count(count)}`} tabIndex={stop ? 0 : -1} ref={ref}
      data-id={folder.id} data-folder={folder.id} data-name={folder.name} data-holds={(folder.collapsed && holds) || undefined} style={{ "--d": `${depth}`, "--c": act.colourOf(folder.color) }}
      onClick={() => act.fold(folder)} onContextMenu={(e) => contextMenu(e, folderMenu(folder), "Folder")}>
      <Lines lines={lines} />
      {where === "side" && <span class="t-fold" aria-hidden="true"><Icon name="right" size={12} /></span>}
      <span class="t-icon"><Icon name={folderIcon(folder)} size={where === "side" ? Math.min(size, 24) : 16} /></span>
      <Name id={folder.id} name={folder.name} rename={rename} save={(to) => to && act.saveFolder({ ...folder, name: to })} />
      <span class="t-read t-count">{count || ""}</span>
    </div>
  );
});
