// One result. Two columns that never mix: on the axis side only what VANTA knows for itself (the real site, the date, where it was
// found), on the other the page's own words. So no title can pass for an address.
import type { ComponentChildren } from "preact";
import type { Found } from "../api/gen/Found";
import type { Shown } from "../api/gen/Shown";
import type { Words } from "../api/gen/Words";
import { contextMenu, IconKey, Tick } from "../controls";
import { Icon } from "../icons/Icon";
import { choose, safe } from "./do";
import { resultMenu } from "./menu";
import { Price } from "./Offer";
import { at, flag, isChosen, say, search, sourceName, writing } from "./state";
import { openWhy } from "./Why";
import { plain, tail } from "./words";

export const Marked = ({ of }: { of: Words[] }) => <>{of.map((w, i) => (w.hit ? <b key={i}>{w.text}</b> : w.text))}</>;

/** The end of a host is the part that says whose it is, so a long one loses its beginning. */
const LONGEST = 60;
export function Site({ of, path = true }: { of: Shown; path?: boolean }) {
  const host = of.host.length > LONGEST ? `…${of.host.slice(-LONGEST)}` : of.host;
  return (
    <>
      <span class="s-host" dir="ltr" title={of.host.length > LONGEST ? of.host : undefined}>{of.before && <i>{of.before}</i>}{host.split(".").map((part, i) => <>{i > 0 && <>.<wbr /></>}{part}</>)}</span>
      {path && of.after && <span class="s-path cut" dir="ltr" title={tail(of.after) === of.after ? undefined : of.after}>{tail(of.after)}</span>}
    </>
  );
}
export const linkProps = (url: string) => ({ href: safe(url), rel: "noreferrer", ...(flag("search.newTab", false) && { target: "_blank" }) });

/** Where it was found, in words. */
export const sourcesOf = (found: Found) => say.value.and(found.sources.map(sourceName));

/** What stands on the axis side of anything that has a source. */
export const From = ({ found, children }: { found: Found; children?: ComponentChildren }) => (
  <div class="s-from" id={`from ${found.url}`}>
    <Site of={found.shown} />
    {found.date !== null && <time class="s-meta" dateTime={new Date(found.date).toISOString()}>{writing.value.when(found.date)}</time>}
    {found.length !== null && <span class="s-heard-only">{say.value.lengthSay(writing.value.length(found.length))}</span>}
    <span class="s-meta">{sourcesOf(found)}</span>
    {children}
  </div>
);

/** The picture of a video with its length. The title beside it is the link for the keyboard. */
export const Clip = ({ found }: { found: Found }) => (
  <a class="s-clip" {...linkProps(found.url)} tabIndex={-1} aria-hidden="true">
    {found.picture && <img src={found.picture.small} alt="" loading="lazy" decoding="async" referrerpolicy="no-referrer" />}
    {found.length !== null && <span>{writing.value.length(found.length)}</span>}
  </a>
);

export function Result({ found, children }: { found: Found; children?: ComponentChildren }) {
  const words = say.value, on = isChosen(found.url), title = plain(found.title), video = search.value.kind === "videos";
  return (
    <li class="s-row s-found" data-block={found.url} data-video={video || undefined} data-chosen={on || undefined} data-at={at.value === found.url || undefined} onContextMenu={(e) => (e.target as Element).closest("a") || getSelection()?.toString() ? undefined : contextMenu(e, resultMenu(found), words.more)}>
      <From found={found} />
      <div class="s-axis"><Tick on={on} label={words.choose(found.shown.host)} onChange={(on) => choose(found, on)} /></div>
      {video && <Clip found={found} />}
      <div class="s-says">
        <h2 dir="auto"><a {...linkProps(found.url)} data-result aria-describedby={`from ${found.url}`}>{title ? <Marked of={found.title} /> : found.shown.host}</a></h2>
        {found.snippet.length > 0 && <p dir="auto"><Marked of={found.snippet} /></p>}
        {children}
        {found.offer && <Price offer={found.offer} />}
        {(found.visited || found.moved) && <p class="s-flags">{found.visited && <span><Icon name="check" size={12} />{words.visited}</span>}{found.moved && <button type="button" onClick={() => openWhy(found)}><Icon name="sort" size={12} />{words.moved}</button>}</p>}
      </div>
      {found.picture && !video && <img class="s-thumb" src={found.picture.small} alt="" width={96} height={64} loading="lazy" decoding="async" referrerpolicy="no-referrer" />}
      <IconKey icon="more" label={words.more} class="s-more" aria-haspopup="menu" data-menu onClick={(e) => openResultMenu(e.currentTarget, found)} />
    </li>
  );
}
import { openMenu } from "../controls";
export const openResultMenu = (element: Element, found: Found) => openMenu(element, resultMenu(found), say.value.more, { align: "end", keyboard: true });
