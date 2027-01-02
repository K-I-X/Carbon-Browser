// A few pictures, videos, news or places between the results, with the way to all of them.
import type { Found } from "../api/gen/Found";
import type { Group } from "../api/gen/Group";
import { turned } from "./address";
import { Side } from "./Around";
import { Clip, linkProps } from "./Result";
import { ago, say, search, to, writing } from "./state";
import { plain } from "./words";

const Pictures = ({ items, all }: { items: Found[]; all: string }) => (
  <ul class="s-strip">{items.filter((f) => f.picture).map((f) => (
    <li key={f.url} style={{ flexGrow: f.picture!.width / f.picture!.height || 1, flexBasis: `${(f.picture!.width / f.picture!.height || 1) * 92}px` }}>
      {/* On the page with all of them it is opened large. */}
      <a href={`${all}#${encodeURIComponent(f.url)}`} aria-label={`${plain(f.title)}, ${f.shown.host}`}><img src={f.picture!.small} alt="" loading="lazy" decoding="async" referrerpolicy="no-referrer" /></a>
    </li>
  ))}</ul>
);
const Lines = ({ items }: { items: Found[] }) => (
  <ul class="s-lines">{items.map((f) => (
    <li key={f.url}>
      <a dir="auto" {...(f.place ? { href: to({ ...turned(search.value, "maps"), text: plain(f.title) }) } : linkProps(f.url))}>{plain(f.title)}</a>
      <small><b dir={f.place ? "auto" : "ltr"}>{f.place ? f.place.kind : f.shown.host}</b>{f.place ? <span dir="auto">{f.place.address}</span> : f.date !== null && <span>{writing.value.when(f.date)}</span>}</small>
    </li>
  ))}</ul>
);

export function GroupBlock({ group: { kind, items } }: { group: Group }) {
  const words = say.value, all = to(turned(search.value, kind), ago);
  return (
    <>
      <Side name={kind === "maps" ? words.places : words.kind[kind]}><a class="s-meta link" href={all}>{kind === "maps" ? words.onMap : words.allOf(words.kind[kind])}</a></Side>
      <div class="s-says">
        {kind === "images" ? <Pictures items={items} all={all} /> : kind === "videos" ? (
          <ul class="s-clips">{items.slice(0, 3).map((f) => <li key={f.url}><Clip found={f} /><a dir="auto" {...linkProps(f.url)}>{plain(f.title)}</a><small class="s-meta" dir="ltr">{f.shown.host}</small></li>)}</ul>
        ) : <Lines items={items} />}
      </div>
    </>
  );
}
