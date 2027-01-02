// Places: a numbered list, and the same numbers on a map. The list is complete without the map.
import { useEffect, useRef, useState } from "preact/hooks";
import type { Found } from "../api/gen/Found";
import { IconKey, Key, Tick } from "../controls";
import { Mark } from "../dial/Mark";
import { Icon } from "../icons/Icon";
import { choose } from "./do";
import type { Spot, View } from "./map";
import { linkProps, openResultMenu, Site, sourcesOf } from "./Result";
import { openSettings } from "./settings";
import { go, isChosen, MAP, say, sources, viewed, writing } from "./state";
import { isArabic, plain } from "./words";

const real = (f: Found) => !!f.place && Math.abs(f.place.latitude) <= 85 && Math.abs(f.place.longitude) <= 180;
/** About a kilometre: near enough to search around, too far to say whose door it is. */
export const roughly = (lat: number, long: number) => `${lat.toFixed(2)},${long.toFixed(2)}`;
const openStreetMap = ({ latitude, longitude }: { latitude: number; longitude: number }) => `https://www.openstreetmap.org/?mlat=${latitude.toFixed(5)}&mlon=${longitude.toFixed(5)}#map=17/${latitude.toFixed(5)}/${longitude.toFixed(5)}`;

export function Places({ items: all }: { items: Found[] }) {
  const words = say.value, items = all.filter((f) => f.place), map = sources.value.find((s) => s.id === MAP), shown = items.some(real);
  return (
    <div class="s-places" data-map={(map?.on && shown) || undefined}>
      <div>
        {!map?.on && <p class="s-note s-nomap">{map ? words.mapOff : words.mapNone}{map && <> <button type="button" class="link" onClick={() => openSettings("sources")}>{words.settings}</button></>}</p>}
        <ol>
          {items.map((found, i) => {
            const { kind, address, hours, phone } = found.place!, on = isChosen(found.url), here = viewed.value === found.url;
            return (
              <li key={found.url} class="s-place" data-block={found.url} data-chosen={on || undefined} data-viewed={here || undefined} onFocusIn={() => void (viewed.value = found.url)} onClick={() => void (viewed.value = found.url)}>
                <span class="s-number">{writing.value.number(i + 1)}</span>
                <div class="s-says">
                  <h2 dir="auto"><a {...linkProps(found.url)} data-result>{plain(found.title)}</a></h2>
                  <p class="s-read" dir="auto">{[kind, address].filter(Boolean).join(isArabic(address || kind) ? "، " : ", ")}</p>
                  <p class="second" dir="auto">{hours || words.noHours}{phone && <>, <a class="link" href={`tel:${phone.replace(/[^\d+]/g, "")}`} dir="ltr">{phone}</a></>}</p>
                  <p class="s-source"><Site of={found.shown} path={false} /><span>{sourcesOf(found)}</span><a class="s-else" {...linkProps(openStreetMap(found.place!))}>{words.directions}<Icon name="external" size={12} /></a></p>
                </div>
                <Tick on={on} label={words.choose(found.shown.host)} onChange={(on) => choose(found, on)} />
                <IconKey icon="more" label={words.more} class="s-more" aria-haspopup="menu" data-menu onClick={(e) => openResultMenu(e.currentTarget, found)} />
              </li>
            );
          })}
        </ol>
      </div>
      {map?.on && shown && <MapView items={items} credit={map.credit} link={map.link} holds={map.holds} />}
    </div>
  );
}

function MapView({ items, credit, link, holds }: { items: Found[]; credit: string; link: string; holds: string | null }) {
  const words = say.value, box = useRef<HTMLDivElement>(null), view = useRef<View | null>(null);
  const [state, setState] = useState<"coming" | "there" | "gone">("coming"), [tall, setTall] = useState(false), [bearing, setBearing] = useState(0), [middle, setMiddle] = useState<string | null>(null);
  const spots = items.flatMap((f, i): Spot[] => (real(f) ? [{ key: f.url, number: writing.value.number(i + 1), label: plain(f.title), at: [f.place!.longitude, f.place!.latitude] }] : []));
  useEffect(() => {
    let ended = false;
    import("./map").then(({ open }) => {
      if (ended) return;
      view.current = open(box.current!, {
        spots, arabic: document.documentElement.lang === "ar", moved: (lat, long) => setMiddle(roughly(lat, long)), turned: setBearing, failed: () => setState("gone"),
        pick: (key) => {
          viewed.value = key;
          document.querySelector(`.s-place[data-block="${CSS.escape(key)}"]`)?.scrollIntoView({ block: "nearest" });
        },
      });
      setState("there");
    }).catch(() => setState("gone"));
    return () => ((ended = true), view.current?.end());
  }, []);
  const chosen = viewed.value;
  useEffect(() => view.current?.show(spots, chosen), [state, items, chosen]);
  return (
    <section class="s-map" aria-label={words.map} data-state={state}>
      <div ref={box} class="s-chart" />
      {state === "gone" ? <p role="status">{words.noMap}</p> : (
        <>
          <div class="s-map-keys">
            <IconKey icon="zoomIn" label={words.zoomIn} onClick={() => view.current?.zoom(1)} />
            <IconKey icon="zoomOut" label={words.zoomOut} onClick={() => view.current?.zoom(-1)} />
            <button type="button" class="v-icon-key" aria-label={words.north} data-tip={words.north} onClick={() => view.current?.north()}><span style={{ rotate: `${180 - bearing}deg` }}><Mark size={14} flat /></span></button>
            <button type="button" class="v-icon-key" aria-label={words.tilted} data-tip={words.tilted} aria-pressed={tall} onClick={() => (setTall(!tall), view.current?.tilt(!tall))}>3D</button>
          </div>
          {middle && <Key class="s-here" icon="search" onClick={() => go({ near: middle })}>{words.searchHere}</Key>}
          <p class="s-credit">{holds && <span dir="auto">{holds}</span>}<a {...linkProps(link)} dir="ltr">{credit}</a></p>
        </>
      )}
    </section>
  );
}
