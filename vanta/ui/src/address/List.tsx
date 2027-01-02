// The suggestions of a field. The field keeps the keyboard and names the lit line; here is only what is seen and the mouse.
import { useLayoutEffect, useRef } from "preact/hooks";
import { SiteIcon } from "../controls";
import { Icon } from "../icons/Icon";
import { usePlate } from "../motion";
import { from, type Finder, type Offer } from "./find";

/** Parts of a text in bold: every word that was typed, where it begins a word. */
function Marked({ text, words }: { text: string; words: string }) {
  const wanted = words.toLowerCase().split(/\s+/).filter(Boolean), low = text.toLowerCase();
  // A few letters change their length when they are made small; then nothing is marked rather than the wrong thing.
  if (low.length !== text.length) return <>{text}</>;
  const cuts: [number, number][] = [];
  for (const word of wanted) for (let at = low.indexOf(word); at >= 0; at = low.indexOf(word, at + word.length)) if (at === 0 || /[^\p{L}\p{N}]/u.test(low[at - 1]!)) cuts.push([at, at + word.length]);
  cuts.sort((a, b) => a[0] - b[0]);
  const out = [];
  let at = 0;
  for (const [a, b] of cuts) {
    if (a < at) continue;
    out.push(text.slice(at, a), <b key={a}>{text.slice(a, b)}</b>);
    at = b;
  }
  return <>{out}{text.slice(at)}</>;
}

export const lineId = (list: string, i: number) => `${list}-${i}`;
/** What a line is called by a screen reader, and why it is there. */
const say = (item: Offer) => [item.title, item.shown !== item.title && item.shown, from(item).label].filter(Boolean).join(", ");

export function Suggestions({ of, id, pick }: { of: Finder; id: string; pick: (item: Offer, e: MouseEvent) => void }) {
  const items = of.items.value, at = of.at.value, box = useRef<HTMLDivElement | null>(null);
  const [plate, tool] = usePlate<HTMLDivElement>({ items: ".a-line", kind: "silver", follow: false });
  useLayoutEffect(() => {
    const line = at < 0 ? null : box.current!.querySelectorAll<HTMLElement>(".a-line")[at] ?? null;
    tool.current?.show(line);
    line?.scrollIntoView({ block: "nearest" });
  }, [at, items]);
  const words = of.text.value.trim();
  return (
    <div class="a-list scroll" ref={box}>
      <div ref={plate} id={id} role="listbox" aria-label="Suggestions" onMouseDown={(e) => e.preventDefault()}>
        {items.map((item, i) => {
          const { label, icon } = from(item), large = item.kind === "answer";
          return (
            <div
              key={`${item.kind} ${item.url}`} id={lineId(id, i)} class="a-line" role="option" aria-selected={i === at} aria-label={say(item)} data-large={large || undefined}
              onPointerMove={(e) => (e.movementX || e.movementY) && (of.at.value = i)} onClick={(e) => pick(item, e)} onAuxClick={(e) => e.button === 1 && pick(item, e)}
            >
              {item.icon ? <SiteIcon src={item.icon} /> : <Icon name={icon} />}
              <span class="a-title cut" dir="auto"><Marked text={item.title} words={words} /></span>
              {item.shown && item.shown !== item.title && <span class="a-shown cut" dir="ltr"><Marked text={item.shown} words={words} /></span>}
              <small>{large ? "Copy" : label}</small>
            </div>
          );
        })}
      </div>
    </div>
  );
}
