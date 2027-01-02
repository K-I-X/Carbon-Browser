// What was searched: one quiet line above the results, and the whole truth at the end of the page.
import { useRef } from "preact/hooks";
import type { Heard } from "../api/gen/Heard";
import { Key } from "../controls";
import { Icon } from "../icons/Icon";
import { Scale } from "../dial/Scale";
import { openSettings } from "./do";
import { linkProps } from "./Result";
import { afresh, behind, boot, go, inOrder, noted, noteKey, results, ruled, say, search, sourceName, sources, to, trouble, writing } from "./state";
import { filtered, unfiltered } from "./Filters";
import { apart, ltr } from "./words";

const heard = () => results.value?.sources ?? [];
const names = (list: Heard[]) => say.value.and(list.map((h) => apart(sourceName(h.source))));

export function Status() {
  const words = say.value, all = heard(), open = all.filter((h) => h.ms === null), bad = all.filter((h) => h.trouble), good = all.filter((h) => h.ms !== null && !h.trouble);
  // What will say more in a moment has room for it from the start.
  const slow = useRef(false);
  slow.current ||= open.length > 0;
  if (trouble.value || !search.value.text.trim()) return null;
  const line = !results.value ? words.starting : [
    open.length > 0 && words.asking(names(open)),
    good.length > 0 && words.searched(names(good), writing.value.seconds(Math.max(...good.map((h) => h.ms!)))),
    bad.length > 0 && words.silent(names(bad)),
  ].filter(Boolean).join(". ");
  return (
    <div class="s-status" data-slow={slow.current || undefined}>
      <p role="status"><a href="#end">{line}.</a></p>
      {behind.value > 0 && <p>{words.higher(behind.value)} <button type="button" class="link" onClick={inOrder}>{words.inOrder}</button></p>}
    </div>
  );
}

/** Spelling, and what was left out or not understood, each with the way to have it otherwise. What became known only after the
 * results were drawn is `late` and stands at the end, so that it pushes nothing down. */
export function Notes({ late = false }: { late?: boolean }) {
  const r = results.value, words = say.value, s = search.value;
  if (!r) return null;
  const here = (key: string) => noted.value.includes(key) !== late;
  const named = (kind: string, what: string) => (kind === "region" ? sourceName(what) : kind === "filter" ? (words.filter[what] ?? what).toLowerCase() : kind === "lens" ? (boot.value.lenses.find((l) => l.id === s.lens)?.name ?? what) : ltr(what));
  return (
    <>
      {r.spelling && here("spelling") && (r.corrected ? (
        <p class="s-note s-spelling">{words.showing(apart(r.spelling))} <a class="link" href={to({ asTyped: true })}>{words.instead(apart(s.text))}</a></p>
      ) : <p class="s-note s-spelling"><a class="link" href={to({ text: r.spelling, asTyped: false })}>{words.meant(apart(r.spelling))}</a></p>)}
      {r.notes.map((n) => words.note[n.kind] && here(noteKey(n)) && <p key={noteKey(n)} class="s-note">{words.note[n.kind]!(apart(named(n.kind, n.what)), n.count)}</p>)}
      {s.plain ? !late && <p class="s-note">{words.rulesOff} <a class="link" href={to({ plain: false })}>{words.withRules}</a></p>
        : ruled(r) && here("rules") && <p class="s-note">{words.rulesOn} <a class="link" href={to({ plain: true })}>{words.without}</a> <button type="button" class="link" onClick={() => openSettings("sites")}>{words.yourSites}</button></p>}
    </>
  );
}

const elsewhere = (url: string, text: string) => url.replace("%s", encodeURIComponent(text));
export const Elsewhere = () => (
  <div class="s-elsewhere">
    <h3>{say.value.elsewhere}</h3>
    <p class="second">{say.value.elsewhereAbout}</p>
    <ul>{boot.value.engines.map((e) => <li key={e.id}><a class="s-else" {...linkProps(elsewhere(e.url, search.value.text))}>{e.name}<Icon name="external" size={12} /></a></li>)}</ul>
  </div>
);

/** Signs of the search language, for offering the words without them. */
const SIGNS = /["“”«»()|&+]|(^|\s)-(?=\S)|\b(AND|OR|NOT)\b|\b(site|ext|filetype|intitle|inbody|inpage|intext|inurl|lang|language|loc|location|before|after):/g;
const bare = (text: string) => text.replace(SIGNS, " ").replace(/\s+/g, " ").trim();

/** Nothing was found, or nothing could be asked: why, and what would help. */
export function Nothing() {
  const words = say.value, s = search.value, away = heard().length > 0 && heard().every((h) => h.trouble || sources.value.find((x) => x.id === h.source)?.own) && heard().some((h) => h.trouble), simple = bare(s.text);
  return (
    <section class="s-row s-nothing" data-block="nothing">
      <div class="s-says">
        <h2>{away ? words.cantReach : words.nothing(apart((results.value?.corrected && results.value.spelling) || s.text))}</h2>
        {away ? <p>{words.cantReachAbout}</p> : s.kind === "shopping" && !sources.value.some((x) => x.on && x.kinds.includes("shopping")) ? <p>{words.noOffers}</p> : <p>{filtered() ? words.nothingFiltered : words.less}</p>}
        <div class="s-ways">
          {away && <Key look="main" icon="reload" onClick={afresh}>{words.again}</Key>}
          {filtered() && <Key look="main" onClick={() => go(unfiltered(), null)}>{words.reset}</Key>}
          {simple && simple !== s.text && <Key onClick={() => go({ text: simple })}>{words.quoted}</Key>}
        </div>
      </div>
    </section>
  );
}

export const Broken = () => (
  <section class="s-row s-nothing" data-block="broken" role="alert">
    <div class="s-says">
      <h2>{say.value.broken}</h2>
      <p dir="auto">{trouble.value}</p>
      <div class="s-ways"><Key look="main" icon="reload" onClick={afresh}>{say.value.again}</Key></div>
    </div>
  </section>
);

/** At the foot: every source with the time it took, on one scale, what it gave and the credit it asks for. */
export function End() {
  const words = say.value, all = heard(), w = writing.value;
  if (!results.value?.done) return null;
  const top = Math.max(1000, Math.ceil(Math.max(...all.map((h) => h.ms ?? 0)) / 1000) * 1000);
  return (
    <section class="s-row s-end" id="end" aria-labelledby="s-end">
      <h2 class="s-from s-label" id="s-end">{words.end}</h2>
      <div class="s-says">
        <ul class="s-heard">
          {all.map((h) => {
            const source = sources.value.find((x) => x.id === h.source);
            return (
              <li key={h.source} data-bad={!!h.trouble || undefined}>
                <b dir="auto">{sourceName(h.source)}</b>
                <span>{h.trouble ? words.didNot : h.ms === null ? words.waiting : h.count ? words.foundHere(h.count) : words.none}</span>
                <span class="s-took"><Scale marks={50} long={10} height={8} value={(h.ms ?? 0) / top} /><span>{h.ms !== null && `${w.seconds(h.ms)} ${document.documentElement.lang === "ar" ? "ث" : "s"}`}</span></span>
                <small dir="auto">{h.trouble ?? source?.holds ?? ""}{source?.credit && <> {source.link ? <a class="link" {...linkProps(source.link)}>{source.credit}</a> : source.credit}</>}</small>
              </li>
            );
          })}
        </ul>
        <Notes late />
        <p class="second">{words.covers} <button type="button" class="link" onClick={() => openSettings("sources")}>{words.settings}</button></p>
        <Elsewhere />
      </div>
    </section>
  );
}
