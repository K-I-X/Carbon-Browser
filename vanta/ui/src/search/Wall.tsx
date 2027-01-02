// Pictures as a wall, with a large view beside it.
import { useEffect, useLayoutEffect, useRef, useState } from "preact/hooks";
import type { Found } from "../api/gen/Found";
import { IconKey, Tick } from "../controls";
import { Icon } from "../icons/Icon";
import { useAttached } from "../motion";
import { choose, copy, safe } from "./do";
import { linkProps, openResultMenu, Site, sourcesOf } from "./Result";
import { rows } from "./rows";
import { isChosen, results, say, viewed, writing } from "./state";
import { plain } from "./words";

const GAP = 10;
const alt = (found: Found) => plain(found.title) || found.shown.host;
const shape = (found: Found) => found.picture ?? { width: 0, height: 0 };
/** An address only the sources' own servers or this page can have; the page's policy allows no others. */
const src = (address: string) => (/^(https:\/\/|data:image\/|blob:)/.test(address) ? address : undefined);

/** Rounded down, or a row that fills it to the pixel would break. */
const widthOf = (element: Element) => Math.floor(element.getBoundingClientRect().width);

export function Wall({ items: all }: { items: Found[] }) {
  const items = all.filter((f) => f.picture);
  const [width, setWidth] = useState(0), list = useRef<HTMLUListElement | null>(null);
  const ref = useAttached<HTMLUListElement>((element) => {
    list.current = element;
    setWidth(widthOf(element));
    const watch = new ResizeObserver(() => setWidth(widthOf(element)));
    watch.observe(element);
    return () => watch.disconnect();
  });
  const height = width > 900 ? 190 : width > 560 ? 160 : 130;
  const wall = width ? rows(items.map(shape), width, height, GAP, !results.value?.done) : [];
  const large = items.find((f) => f.url === viewed.value);
  const tile = (url: string) => list.current?.querySelector<HTMLElement>(`[data-block="${CSS.escape(url)}"]`);

  // Opening the large view makes the wall narrower. What was picked stays under the eye.
  const before = useRef<number | null>(null), eye = useRef(viewed.value);
  const view = (url: string | null) => {
    const held = url ?? viewed.value;
    eye.current = held;
    before.current = held ? (tile(held)?.getBoundingClientRect().top ?? null) : null;
    viewed.value = url;
  };
  useLayoutEffect(() => {
    // The large view has just taken or given back its room: first lay the rows out again.
    if (list.current && width && widthOf(list.current) !== width) return setWidth(widthOf(list.current));
    const now = eye.current && tile(eye.current);
    if (!now) return;
    if (before.current !== null) scrollBy(0, now.getBoundingClientRect().top - before.current);
    before.current = null;
    now.scrollIntoView({ block: "nearest" });
  }, [width, viewed.value]);

  const step = (by: number) => {
    const next = items[items.findIndex((f) => f.url === viewed.value) + by];
    if (next) view(next.url);
  };
  const close = () => {
    const url = viewed.value;
    view(null);
    if (url) tile(url)?.querySelector<HTMLElement>("a")?.focus({ preventScroll: true });
  };
  const keyDown = (e: KeyboardEvent) => {
    const tiles = [...list.current!.querySelectorAll<HTMLElement>("[data-result]")], at = tiles.indexOf(document.activeElement as HTMLElement);
    if (at < 0 || e.ctrlKey || e.altKey || !e.key.startsWith("Arrow")) return;
    const side = (e.key === "ArrowRight") === (document.documentElement.dir !== "rtl") ? 1 : -1;
    let next = at + side;
    if (e.key === "ArrowUp" || e.key === "ArrowDown") {
      const box = tiles[at]!.getBoundingClientRect(), middle = box.left + box.width / 2, down = e.key === "ArrowDown";
      const far = (t: HTMLElement) => ((r) => Math.abs(r.top - box.top) * 10 + Math.max(0, r.left - middle, middle - r.right))(t.getBoundingClientRect());
      const there = tiles.filter((t) => (down ? t.getBoundingClientRect().top > box.bottom : t.getBoundingClientRect().bottom < box.top)).sort((a, b) => far(a) - far(b))[0];
      if (!there) return;
      next = tiles.indexOf(there);
    }
    e.preventDefault();
    tiles[next]?.focus({ preventScroll: true });
    tiles[next]?.scrollIntoView({ block: "nearest" });
  };
  let n = 0;
  return (
    <div class="s-wall" data-viewing={!!large || undefined}>
      <ul ref={ref} onKeyDown={keyDown} style={{ "--tall": `${height}px` }}>
        {wall.flat().map((wide) => {
          const found = items[n++]!, on = isChosen(found.url);
          return (
            <li key={found.url} class="s-tile" data-block={found.url} data-chosen={on || undefined} data-viewed={found.url === viewed.value || undefined} style={{ width: `${wide}px` }}>
              <a {...linkProps(found.url)} data-result aria-label={`${alt(found)}, ${found.shown.host}`} onClick={(e) => {
                if (e.ctrlKey || e.shiftKey || e.metaKey) return;
                e.preventDefault();
                view(found.url === viewed.value ? null : found.url);
              }}>
                <img src={src(found.picture?.small ?? "")} alt="" loading={n > 24 ? "lazy" : undefined} decoding="async" referrerpolicy="no-referrer" onError={(e) => void (e.currentTarget.dataset.gone = "")} />
              </a>
              <Tick on={on} label={say.value.choose(found.shown.host)} onChange={(on) => choose(found, on)} />
              <p><span class="cut" dir="ltr">{found.shown.host}</span>{wide > 190 && !!found.picture?.width && <span dir="ltr">{found.picture.width} × {found.picture.height}</span>}</p>
            </li>
          );
        })}
      </ul>
      {large && <Large key="large" found={large} step={step} close={close} first={items[0] === large} last={items.at(-1) === large} />}
    </div>
  );
}

function Large({ found, step, close, first, last }: { found: Found; step: (by: number) => void; close: () => void; first: boolean; last: boolean }) {
  const words = say.value, picture = found.picture!, [state, setState] = useState<"small" | "full" | "gone">("small"), box = useRef<HTMLElement>(null);
  useEffect(() => box.current!.focus({ preventScroll: true }), []);
  // The small picture is there at once; the real one takes its place when it has arrived whole.
  useEffect(() => {
    setState("small");
    const full = new Image();
    full.referrerPolicy = "no-referrer";
    full.onload = () => setState("full");
    full.onerror = () => setState("gone");
    full.src = src(picture.full) ?? "";
    return () => void (full.onload = full.onerror = null);
  }, [found.url]);
  const keyDown = (e: KeyboardEvent) => {
    const on = (e.key === "ArrowRight") === (document.documentElement.dir !== "rtl") ? 1 : -1;
    if (e.key === "Escape") close();
    else if (e.key === "ArrowRight" || e.key === "ArrowLeft") step(on);
    else if (e.key === "j" || e.key === "k") step(e.key === "j" ? 1 : -1);
    else return;
    e.preventDefault();
  };
  const rows: [string, preact.ComponentChildren][] = [
    [words.author, picture.author && <span dir="auto">{picture.author}</span>],
    [words.licence, picture.licence ? <span dir="ltr">{picture.licence}</span> : words.unknownLicence],
    [words.sizeOf, picture.width > 0 && <span dir="ltr">{picture.width} × {picture.height}</span>],
    [words.date, found.date !== null && writing.value.when(found.date)],
    [words.source, sourcesOf(found)],
  ];
  return (
    <section class="s-large" ref={box} tabIndex={-1} aria-label={`${words.picture}: ${alt(found)}`} onKeyDown={keyDown}>
      <div class="s-stage">
        <img src={state === "full" ? src(picture.full) : src(picture.small)} alt={alt(found)} style={{ aspectRatio: picture.width > 0 && picture.height > 0 ? `${picture.width} / ${picture.height}` : undefined }} data-small={state !== "full" || undefined} referrerpolicy="no-referrer" />
      </div>
      <div class="s-bar">
        <IconKey icon="back" label={words.previousPicture} disabled={first} onClick={() => step(-1)} />
        <IconKey icon="forward" label={words.nextPicture} disabled={last} onClick={() => step(1)} />
        <span />
        <IconKey icon="link" label={words.copyLink} onClick={() => void copy(found.url)} />
        <IconKey icon="more" label={words.more} aria-haspopup="menu" onClick={(e) => openResultMenu(e.currentTarget, found)} />
        <IconKey icon="close" label={words.shut} keys="Esc" onClick={close} />
      </div>
      <h2 dir="auto">{alt(found)}</h2>
      <p class="s-where"><Site of={found.shown} /></p>
      {state === "gone" && <p role="status">{words.noPicture}</p>}
      <dl class="s-facts">{rows.map(([name, value]) => value && <div key={name}><dt>{name}</dt><dd>{value}</dd></div>)}</dl>
      <div class="s-ways">
        <a class="v-key" data-look="main" {...linkProps(found.url)}>{words.openPage}</a>
        {safe(picture.full) && <a class="v-key" {...linkProps(picture.full)}>{words.openPicture}<Icon name="external" size={12} /></a>}
      </div>
    </section>
  );
}
