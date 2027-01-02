// The map: VANTA's own file of vector tiles, drawn in the colours of the theme. Loaded only when places are shown, read in pieces
// from where the page is from, and nobody else is asked.
import { effect } from "@preact/signals";
import { addProtocol, Map as Chart, Marker, setWorkerUrl, type LngLatBoundsLike, type StyleSpecification } from "maplibre-gl";
import worker from "maplibre-gl/dist/maplibre-gl-worker.mjs?worker&url";
import { PMTiles, Protocol } from "pmtiles";
import { calm, worn } from "../look/look";

setWorkerUrl(worker);
const protocol = new Protocol(), file = new PMTiles(`${new URL("vanta-map.pmtiles", location.href)}`);
protocol.add(file);
addProtocol("pmtiles", protocol.tile);
// One file, two maps: the world in outline up to zoom 5, and Kuwait in detail from there on.
const DETAIL = 6, tiles = [`pmtiles://${file.source.getKey()}/{z}/{x}/{y}`];

type Rgb = [number, number, number];
const token = (name: string): Rgb => {
  const probe = document.createElement("i");
  probe.style.color = `var(${name})`;
  document.body.append(probe);
  const [r = 0, g = 0, b = 0] = (getComputedStyle(probe).color.match(/[\d.]+/g) ?? []).map(Number);
  probe.remove();
  return [r, g, b];
};
const css = (c: Rgb) => `rgb(${c.map(Math.round).join()})`;
const mix = (a: Rgb, b: Rgb, part: number) => css(a.map((v, i) => v + (b[i]! - v) * part) as Rgb);

function style(arabic: boolean, tall: boolean): StyleSpecification {
  const page = token("--page"), ink = token("--ink"), ink2 = token("--ink2"), dark = document.documentElement.dataset.tone === "dark";
  const shade = (part: number) => mix(page, ink, part), road = (part: number) => (dark ? shade(part) : mix(page, [255, 255, 255], 0.9));
  const name = arabic ? ["coalesce", ["get", "name:ar"], ["get", "name"]] : ["coalesce", ["get", "name:en"], ["get", "name:latin"], ["get", "name"]];
  const text = (colour: string) => ({ "text-color": colour, "text-halo-color": css(page), "text-halo-width": 1.4 });
  const line = (id: string, classes: string[], colour: string, from: number, widths: [number, number][], min = 0) => ({
    id, type: "line", source: "kuwait", "source-layer": "transportation", minzoom: min || from, filter: ["in", ["get", "class"], ["literal", classes]],
    layout: { "line-cap": "round", "line-join": "round" }, paint: { "line-color": colour, "line-width": ["interpolate", ["exponential", 1.5], ["zoom"], ...widths.flat()] },
  });
  const land = shade(dark ? 0.045 : 0.03), sea = dark ? mix(page, [0, 0, 0], 0.65) : shade(0.14);
  const drawn = (source: string, minzoom: number) => [
    { id: `${source} water`, type: "fill", source, "source-layer": "water", minzoom, paint: { "fill-color": sea } },
    { id: `${source} river`, type: "line", source, "source-layer": "waterway", minzoom, paint: { "line-color": sea, "line-width": 1.2 } },
    { id: `${source} border`, type: "line", source, "source-layer": "boundary", minzoom, filter: ["<=", ["get", "admin_level"], 4], paint: { "line-color": shade(0.34), "line-width": 1, "line-dasharray": [3, 3] } },
  ];
  const towns = (source: string, zooms: { minzoom?: number; maxzoom?: number }) => ({ id: `${source} town`, type: "symbol", source, "source-layer": "place", ...zooms, filter: ["in", ["get", "class"], ["literal", ["country", "state", "city", "town"]]], layout: { ...FONT, "text-field": name, "text-size": ["interpolate", ["linear"], ["zoom"], 4, 11.5, 12, 16], "text-max-width": 8 }, paint: text(css(ink)) });
  return {
    version: 8,
    sources: {
      world: { type: "vector", tiles, minzoom: 0, maxzoom: DETAIL - 1 },
      kuwait: { type: "vector", tiles, minzoom: DETAIL, maxzoom: 14, bounds: [46.5, 28.45, 48.95, 30.15] },
    },
    light: { anchor: "viewport", intensity: 0.25 },
    layers: [
      { id: "land", type: "background", paint: { "background-color": land } },
      ...drawn("world", 0),
      // The world's rough coast would show beside the exact one.
      { id: "covered", type: "fill", source: "kuwait", "source-layer": "covered", minzoom: DETAIL, paint: { "fill-color": land } },
      { id: "green", type: "fill", source: "kuwait", "source-layer": "landcover", filter: ["in", ["get", "class"], ["literal", ["wood", "grass", "wetland"]]], paint: { "fill-color": shade(0.07) } },
      { id: "park", type: "fill", source: "kuwait", "source-layer": "park", paint: { "fill-color": shade(0.075) } },
      ...drawn("kuwait", DETAIL),
      { id: "runway", type: "line", source: "kuwait", "source-layer": "aeroway", minzoom: 11, paint: { "line-color": shade(0.16), "line-width": ["interpolate", ["exponential", 1.5], ["zoom"], 11, 1, 16, 16] } },
      line("path", ["path", "track"], shade(0.16), 14, [[14, 0.6], [18, 2]]),
      line("small", ["minor", "service"], road(0.13), 12, [[12, 0.4], [15, 3], [18, 14]]),
      line("middle", ["secondary", "tertiary"], road(0.17), 9, [[9, 0.5], [14, 4], [18, 20]]),
      line("large", ["motorway", "trunk", "primary"], dark ? shade(0.25) : shade(0.3), 5, [[5, 0.6], [10, 1.6], [14, 5], [18, 24]]),
      { ...line("rail", ["rail", "transit"], shade(0.42), 11, [[11, 0.7], [18, 2.4]]), paint: { "line-color": shade(0.42), "line-width": 1.2, "line-dasharray": [6, 3] } },
      { id: "house", type: "fill", source: "kuwait", "source-layer": "building", minzoom: 14, layout: { visibility: tall ? "none" : "visible" }, paint: { "fill-color": shade(dark ? 0.1 : 0.09), "fill-outline-color": shade(0.18) } },
      { id: "house-tall", type: "fill-extrusion", source: "kuwait", "source-layer": "building", minzoom: 13, layout: { visibility: tall ? "visible" : "none" }, paint: { "fill-extrusion-color": shade(dark ? 0.2 : 0.16), "fill-extrusion-height": ["coalesce", ["get", "render_height"], 4], "fill-extrusion-base": ["coalesce", ["get", "render_min_height"], 0], "fill-extrusion-opacity": 0.92 } },
      { id: "street", type: "symbol", source: "kuwait", "source-layer": "transportation_name", minzoom: 13, layout: { "symbol-placement": "line", ...FONT, "text-field": name, "text-size": 11.5 }, paint: text(css(ink2)) },
      // The number on the signs of a large road.
      { id: "sign", type: "symbol", source: "kuwait", "source-layer": "transportation_name", minzoom: 8, filter: ["all", ["has", "ref"], ["in", ["get", "class"], ["literal", ["motorway", "trunk", "primary"]]]], layout: { "symbol-placement": "line", "symbol-spacing": 420, ...FONT, "text-field": ["get", "ref"], "text-size": 10.5, "text-rotation-alignment": "viewport" }, paint: { ...text(css(ink)), "text-halo-width": 3, "text-halo-color": shade(0.3) } },
      { id: "station", type: "symbol", source: "kuwait", "source-layer": "poi", minzoom: 13, filter: ["in", ["get", "class"], ["literal", ["railway", "bus", "ferry_terminal", "airport"]]], layout: { ...FONT, "text-field": name, "text-size": 11, "text-max-width": 8 }, paint: text(css(ink2)) },
      { id: "sea", type: "symbol", source: "kuwait", "source-layer": "water_name", layout: { ...FONT, "text-field": name, "text-size": 12, "text-letter-spacing": 0.06 }, paint: text(css(ink2)) },
      { id: "district", type: "symbol", source: "kuwait", "source-layer": "place", minzoom: 10, filter: ["in", ["get", "class"], ["literal", ["suburb", "neighbourhood", "quarter", "village"]]], layout: { ...FONT, "text-field": name, "text-size": 12, "text-max-width": 8 }, paint: text(css(ink2)) },
      // Below the detail the world's names, above it Kuwait's: never both.
      towns("world", { maxzoom: DETAIL }),
      towns("kuwait", { minzoom: DETAIL }),
    ],
  } as StyleSpecification;
}

/** The page's own letters. Nobody is asked for a font. */
const FONT = { "text-font": ["National Park", "Readex Pro", "Segoe UI", "sans-serif"] };
export interface Spot {
  key: string;
  number: string;
  label: string;
  at: [long: number, lat: number];
}
export interface Wish {
  spots: Spot[];
  arabic: boolean;
  pick: (key: string) => void;
  /** The person moved the map, and this is its middle now. */
  moved: (lat: number, long: number) => void;
  /** It looks this many degrees away from north now. */
  turned: (degrees: number) => void;
  failed: () => void;
}
export interface View {
  show(spots: Spot[], chosen: string | null): void;
  zoom(by: number): void;
  tilt(on: boolean): void;
  north(): void;
  end(): void;
}

const around = (spots: Spot[]): LngLatBoundsLike => {
  const long = spots.map((s) => s.at[0]), lat = spots.map((s) => s.at[1]);
  return [[Math.min(...long), Math.min(...lat)], [Math.max(...long), Math.max(...lat)]];
};

export function open(container: HTMLElement, { spots, arabic, pick, moved, turned, failed }: Wish): View {
  let tall = false, loaded = false;
  const fit = { padding: 56, maxZoom: 15 };
  const chart = new Chart({
    container, style: style(arabic, tall), bounds: around(spots), fitBoundsOptions: fit, attributionControl: false, maxPitch: 70,
  });
  const time = () => (calm.peek() ? 0 : 380);
  const marks = new Map<string, Marker>();
  chart.on("load", () => void (loaded = true));
  // One missing tile is no reason to give up; without the head of the file there is no map.
  file.getHeader().catch(() => void failed());
  chart.on("error", (e) => loaded || "tile" in e || failed());
  chart.on("moveend", (e) => {
    if (!(e as { originalEvent?: Event }).originalEvent) return;
    const { lat, lng } = chart.getCenter();
    moved(lat, lng);
  });
  chart.on("rotate", () => turned(chart.getBearing()));
  let first = true;
  const stop = effect(() => {
    void worn.value;
    if (!first) requestAnimationFrame(() => chart.setStyle(style(arabic, tall)));
    first = false;
  });
  return {
    show(next, chosen) {
      for (const [key, mark] of marks) if (!next.some((s) => s.key === key)) marks.delete(key), mark.remove();
      for (const { key, number, label, at } of next) {
        let mark = marks.get(key);
        if (!mark) {
          const element = document.createElement("button");
          element.type = "button";
          element.className = "s-mark-on";
          element.onclick = () => pick(key);
          marks.set(key, (mark = new Marker({ element, anchor: "bottom" }).setLngLat(at).addTo(chart)));
        }
        const element = mark.getElement();
        element.textContent = number;
        element.ariaLabel = `${number}. ${label}`;
        element.toggleAttribute("data-on", key === chosen);
      }
      const spot = next.find((s) => s.key === chosen);
      if (spot && !chart.getBounds().contains(spot.at)) chart.easeTo({ center: spot.at, duration: time() });
    },
    zoom: (by) => void chart.easeTo({ zoom: chart.getZoom() + by, duration: time() }),
    tilt(on) {
      tall = on;
      if (chart.getLayer("house")) {
        chart.setLayoutProperty("house", "visibility", on ? "none" : "visible");
        chart.setLayoutProperty("house-tall", "visibility", on ? "visible" : "none");
      }
      chart.easeTo({ pitch: on ? 58 : 0, duration: time() });
    },
    north: () => void chart.easeTo({ bearing: 0, pitch: tall ? 58 : 0, duration: time() }),
    end: () => (stop(), chart.remove()),
  };
}
