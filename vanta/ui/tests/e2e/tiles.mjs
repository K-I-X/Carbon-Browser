// A made-up city by a made-up sea, as vector tiles, so that the map can be tested without a map server.
import { fromGeojsonVt } from "@maplibre/vt-pbf";
import { GeoJSONVT } from "@maplibre/geojson-vt";
import { zxyToTileId } from "pmtiles";

const MIDDLE = [47.99, 29.365];
const at = (x, y) => [MIDDLE[0] + x / 100, MIDDLE[1] + y / 110];
const line = (points, properties) => ({ type: "Feature", properties, geometry: { type: "LineString", coordinates: points.map(([x, y]) => at(x, y)) } });
const area = (points, properties = {}) => ({ type: "Feature", properties, geometry: { type: "Polygon", coordinates: [[...points, points[0]].map(([x, y]) => at(x, y))] } });
const spot = (x, y, properties) => ({ type: "Feature", properties, geometry: { type: "Point", coordinates: at(x, y) } });
const coast = Array.from({ length: 60 }, (_, i) => [-15 + i * 0.5, 2.2 + Math.sin(i / 5) * 0.9 - i * 0.055]);
const streets = [], houses = [];
for (let i = -24; i <= 24; i++) {
  const kind = i % 8 === 0 ? "primary" : i % 4 === 0 ? "secondary" : "minor", y = (x) => i * 0.3 + Math.sin(x / 3) * 0.3 - 6.4, names = { class: kind, "name:en": `Sample Street ${i + 25}`, "name:ar": `شارع المثال ${i + 25}`, ...(kind === "primary" && { ref: `${30 + i / 8}` }) };
  streets.push(line(Array.from({ length: 30 }, (_, k) => [k - 15, y(k - 15)]), names), line([[i * 0.5, -14], [i * 0.5 + 0.4, 0.6 + Math.sin(i / 4) * 0.4]], names));
}
for (let x = -30; x < 30; x++) for (let y = -30; y < 0; y++) if ((x * 7 + y * 13) % 5) {
  const [a, b] = [x * 0.125 + 0.5, y * 0.125 + 0.9];
  houses.push(area([[a, b], [a + 0.08, b], [a + 0.08, b + 0.07], [a, b + 0.07]], { render_height: 8 + ((x * x * 31 + y * y * 17) % 90), render_min_height: 0 }));
}
const LAYERS = {
  covered: [area([[-15, -14], [15, -14], [15, 20], [-15, 20]])],
  water: [area([...coast, [15, 20], [-15, 20]])],
  park: [area([[-3, -3], [-1.6, -3.1], [-1.5, -2], [-2.8, -1.8]])],
  transportation: [...streets, line([[-15, -5], [0, -4.2], [15, -6]], { class: "motorway" }), line([[-15, -3], [4, -2.4], [6, -14]], { class: "rail" })],
  transportation_name: streets,
  building: houses,
  place: [spot(0, -1, { class: "city", "name:en": "Sample City", "name:ar": "مدينة المثال" }), spot(3, -3, { class: "suburb", "name:en": "Example Quarter", "name:ar": "حي المثال" }), spot(-4, -4, { class: "suburb", "name:en": "Muster Heights", "name:ar": "مرتفعات" })],
  water_name: [spot(2, 6, { "name:en": "Made-up Gulf", "name:ar": "خليج مصنوع" })],
  poi: [spot(0.9, -2.6, { class: "railway", "name:en": "Sample Station", "name:ar": "محطة المثال" })],
};
// The world is drawn in outline up to zoom 5, and what only Kuwait has begins after that.
const WORLD = ["water", "waterway", "boundary", "place"];
const made = Object.fromEntries(Object.entries(LAYERS).map(([name, features]) => [name, new GeoJSONVT({ type: "FeatureCollection", features }, { maxZoom: 14, indexMaxZoom: 6, indexMaxPoints: 0, buffer: 64 })]));
// PMTiles version 3, uncompressed: a head of 127 bytes, one list of tiles, a few words about it, and the tiles.
const whole = (n) => (n < 128 ? [n] : [(n % 128) | 128, ...whole(Math.floor(n / 128))]);
function archive() {
  const tiles = [], [long, lat] = MIDDLE, reach = 0.17;
  for (let z = 0; z <= 14; z++) {
    const x = (at) => Math.floor(((at + 180) / 360) * 2 ** z), y = (at) => Math.floor(((1 - Math.asinh(Math.tan((at * Math.PI) / 180)) / Math.PI) / 2) * 2 ** z);
    for (let a = x(long - reach); a <= x(long + reach); a++) for (let b = y(lat + reach); b <= y(lat - reach); b++) {
      const layers = Object.fromEntries(Object.entries(made).filter(([name]) => z > 5 || WORLD.includes(name)).flatMap(([name, index]) => ((tile) => (tile ? [[name, tile]] : []))(index.getTile(z, a, b))));
      if (Object.keys(layers).length) tiles.push({ id: zxyToTileId(z, a, b), body: Buffer.from(fromGeojsonVt(layers, { version: 2 })) });
    }
  }
  tiles.sort((a, b) => a.id - b.id);
  const list = Buffer.from([...whole(tiles.length), ...tiles.flatMap((t, i) => whole(t.id - (tiles[i - 1]?.id ?? 0))), ...tiles.flatMap(() => [1]), ...tiles.flatMap((t) => whole(t.body.length)), ...tiles.flatMap((_, i) => (i ? [0] : [1]))]);
  const about = Buffer.from(JSON.stringify({ name: "A made-up city" })), body = Buffer.concat(tiles.map((t) => t.body)), head = Buffer.alloc(127);
  head.write("PMTiles");
  head[7] = 3;
  [127, list.length, 127 + list.length, about.length, 0, 0, 127 + list.length + about.length, body.length, tiles.length, tiles.length, tiles.length].forEach((n, i) => head.writeBigUInt64LE(BigInt(n), 8 + i * 8));
  // In order; nothing is packed; vector tiles; zoom 0 to 14.
  [1, 1, 1, 1, 0, 14].forEach((n, i) => (head[96 + i] = n));
  [-180, -85, 180, 85].forEach((n, i) => head.writeInt32LE(n * 1e7, 102 + i * 4));
  return Buffer.concat([head, list, about, body]);
}
let file;
export const MAP = "**/vanta-map.pmtiles";
/** Answers for the map's file as the program does: in pieces. */
export async function serveTiles(context) {
  file ??= archive();
  await context.route(MAP, (route) => {
    const [, from, to] = /bytes=(\d+)-(\d+)/.exec(route.request().headers().range ?? "") ?? [], part = file.subarray(+from, +to + 1);
    return from === undefined ? route.fulfill({ status: 416 }) : route.fulfill({ status: 206, headers: { "Content-Range": `bytes ${from}-${+from + part.length - 1}/${file.length}` }, contentType: "application/octet-stream", body: part });
  });
}
