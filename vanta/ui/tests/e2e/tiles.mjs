// A made-up city by a made-up sea, as vector tiles, so that the map can be tested without a map server.
import { fromGeojsonVt } from "@maplibre/vt-pbf";
import { GeoJSONVT } from "@maplibre/geojson-vt";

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
  water: [area([...coast, [15, 20], [-15, 20]])],
  park: [area([[-3, -3], [-1.6, -3.1], [-1.5, -2], [-2.8, -1.8]])],
  transportation: [...streets, line([[-15, -5], [0, -4.2], [15, -6]], { class: "motorway" }), line([[-15, -3], [4, -2.4], [6, -14]], { class: "rail" })],
  transportation_name: streets,
  building: houses,
  place: [spot(0, -1, { class: "city", "name:en": "Sample City", "name:ar": "مدينة المثال" }), spot(3, -3, { class: "suburb", "name:en": "Example Quarter", "name:ar": "حي المثال" }), spot(-4, -4, { class: "suburb", "name:en": "Muster Heights", "name:ar": "مرتفعات" })],
  water_name: [spot(2, 6, { "name:en": "Made-up Gulf", "name:ar": "خليج مصنوع" })],
  poi: [spot(0.9, -2.6, { class: "railway", "name:en": "Sample Station", "name:ar": "محطة المثال" })],
};
const made = Object.fromEntries(Object.entries(LAYERS).map(([name, features]) => [name, new GeoJSONVT({ type: "FeatureCollection", features }, { maxZoom: 14, indexMaxZoom: 6, indexMaxPoints: 0, buffer: 64 })]));
export async function serveTiles(context) {
  await context.route("https://tiles.openfreemap.org/**", (route) => {
    const [, z, x, y] = /\/(\d+)\/(\d+)\/(\d+)\.pbf/.exec(route.request().url()) ?? [], headers = { "Access-Control-Allow-Origin": "*" };
    if (!z) return route.fulfill({ headers, contentType: "application/json", body: JSON.stringify({ tilejson: "3.0.0", tiles: ["https://tiles.openfreemap.org/sample/{z}/{x}/{y}.pbf"], minzoom: 0, maxzoom: 14 }) });
    const layers = Object.fromEntries(Object.entries(made).flatMap(([name, index]) => ((tile) => (tile ? [[name, tile]] : []))(index.getTile(+z, +x, +y))));
    return route.fulfill({ headers, contentType: "application/x-protobuf", body: Buffer.from(fromGeojsonVt(layers, { version: 2 })) });
  });
}
