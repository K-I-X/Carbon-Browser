// Makes every brand file from the logo's numbers in ui/src/dial. Run: node brand/make.mjs  (needs Playwright's Chromium)
import { execSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { fan } from "../ui/src/dial/metal.ts";
import { FLAT, FLAT_SMALL, metalSvg, SMALL } from "../ui/src/dial/mark.ts";
import { WORD, WORD_SMALL } from "../ui/src/dial/word.ts";

const here = new URL("./", import.meta.url);
const save = (name, data) => writeFileSync(new URL(name, here), data);
const svg = (box, body, more = "") => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${box}"${more}>${body}</svg>`;
const path = (fill, d) => `<path fill="${fill}" d="${d}"/>`;

// ---- The logo ----
const small = ([lit, shade, needle]) => svg("100 100", path(lit, SMALL.lit) + path(shade, SMALL.shade) + path(needle, SMALL.needle));
const word = ({ width, letters }, fill = "currentColor") =>
  svg(`${width} 100`, letters.map(([x, d]) => `<path transform="translate(${x})" d="${d}"/>`).join(""), ` fill="${fill}"`);
save("mark.svg", metalSvg());
save("mark-on-light.svg", metalSvg(true));
save("mark-small.svg", small(["#F5F6F8", "#8C8F99", "#DCDEE3"]));
save("mark-small-on-light.svg", small(["#6B6E78", "#17181C", "#3A3C44"]));
save("mark-flat.svg", svg("100 100", `<path d="${FLAT}"/>`, ' fill="currentColor"'));
save("mark-flat-small.svg", svg("100 100", `<path d="${FLAT_SMALL}"/>`, ' fill="currentColor"'));
save("wordmark.svg", word(WORD));
save("wordmark-small.svg", word(WORD_SMALL));

// ---- Icons ----
// Up to 48 pixels the mark is set on whole pixels by hand: blade from, ridge, blade to, needle from, needle to, top, point x, point y.
const GRID = {
  16: [3, 5, 7, 11, 13, 4, 8, 13],
  20: [4, 7, 9, 14, 17, 5, 10.5, 16.5],
  24: [4, 7, 10, 17, 20, 5, 12, 20],
  32: [6, 10, 14, 23, 27, 7, 16.5, 27],
  40: [7, 12, 17, 28, 33, 8, 20, 33],
  48: [9, 15, 20, 34, 39, 10, 24, 39],
};
const SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256];
const placed = (mark, x, y, size) => mark.replace("<svg ", `<svg x="${x}" y="${y}" width="${size}" height="${size}" `);
const hands = ([a, ridge, b, c, d, top, x, y], [lit, shade, needle]) =>
  path(lit, `M${a} ${top}H${ridge}L${x} ${y}Z`) + path(shade, `M${ridge} ${top}H${b}L${x} ${y}Z`) + path(needle, `M${c} ${top}H${d}L${x} ${y}Z`);

/** The program: a silver mark on a black plate, so it stands out on a light taskbar, with a lit edge for a dark one. */
function program(s) {
  const r = s * 0.2, line = Math.max(1, s / 90);
  const plate =
    `<defs><linearGradient id="p" x2="0" y2="1"><stop stop-color="#26262C"/><stop offset=".5" stop-color="#121215"/><stop offset="1" stop-color="#0A0A0C"/></linearGradient>` +
    `<linearGradient id="e" x2="0" y2="1"><stop stop-color="#8A8C96"/><stop offset=".3" stop-color="#4A4B53"/><stop offset="1" stop-color="#3A3B42"/></linearGradient></defs>` +
    `<rect width="${s}" height="${s}" rx="${r}" fill="url(#e)"/><rect x="${line}" y="${line}" width="${s - 2 * line}" height="${s - 2 * line}" rx="${r - line}" fill="url(#p)"/>`;
  return svg(`${s} ${s}`, plate + (GRID[s] ? hands(GRID[s], ["#FFFFFF", "#80838D", "#E6E8EC"]) : placed(metalSvg(), s * 0.13, s * 0.14, s * 0.74)));
}

/** A file: a sheet with its corner turned. A PDF has a red foot, with its name once there is room to read it. */
function sheet(s, pdf) {
  const u = s / 16, w = s - 2 * Math.round(2 * u), x = (s - w) / 2, fold = Math.round(4 * u), line = Math.max(1, s / 64), h = line / 2;
  const foot = Math.round(pdf ? 5 * u : 0), mark = 2 * Math.round((pdf ? 3 : 3.75) * u), top = Math.round((pdf ? 4.6 : 5.5) * u);
  const edge = `M${x + h} ${h}H${x + w - fold}L${x + w - h} ${fold}V${s - h}H${x + h}Z`;
  const k = foot / 10.5, tx = s / 2 - 9.6 * k, ty = s - foot / 2 - 3.1 * k;
  const name = s >= 32 ? `<path fill="none" stroke="#fff" stroke-width="1.5" transform="translate(${tx} ${ty}) scale(${k})" d="M1 5.6V.6H3.2A1.6 1.6 0 0 1 3.2 3.7H1M7.4 .7H8.8A2.2 2.2 0 0 1 8.8 5H7.4ZM14.4 5.600V.700H18.200M14.4 3.200H17.600"/>` : "";
  const ink = ["#5A5D67", "#15161A", "#33353C"];
  const logo = placed(small(ink), (s - mark) / 2, top, mark);
  return svg(
    `${s} ${s}`,
    `<path fill="#F4F5F7" d="${edge}"/>` + (pdf ? `<path fill="#C93C37" d="M${x + h} ${s - foot}H${x + w - h}V${s - h}H${x + h}Z"/>` : "") +
      `<path fill="none" stroke="#7C7F89" stroke-width="${line}" d="${edge}"/><path fill="#C3C5CC" stroke="#7C7F89" stroke-width="${line}" d="M${x + w - fold} ${h}V${fold}H${x + w - h}Z"/>` + name + logo,
  );
}

/** One .ico. Small pictures are plain bitmaps, which every part of Windows reads; large ones are PNG, which is smaller. */
function ico(pictures) {
  const files = pictures.map(({ size, rgba, png }) => {
    if (size > 48) return png;
    const mask = Math.ceil(size / 32) * 4 * size, out = Buffer.alloc(40 + size * size * 4 + mask);
    out.writeUInt32LE(40, 0), out.writeInt32LE(size, 4), out.writeInt32LE(size * 2, 8), out.writeUInt16LE(1, 12), out.writeUInt16LE(32, 14);
    for (let y = 0; y < size; y++)
      for (let x = 0; x < size; x++) {
        const from = ((size - 1 - y) * size + x) * 4, to = 40 + (y * size + x) * 4;
        out[to] = rgba[from + 2], out[to + 1] = rgba[from + 1], out[to + 2] = rgba[from], out[to + 3] = rgba[from + 3];
      }
    return out;
  });
  const head = Buffer.alloc(6 + 16 * files.length);
  head.writeUInt16LE(1, 2), head.writeUInt16LE(files.length, 4);
  let offset = head.length;
  files.forEach((file, i) => {
    const at = 6 + 16 * i, size = pictures[i].size % 256;
    head[at] = head[at + 1] = size;
    head.writeUInt16LE(1, at + 4), head.writeUInt16LE(32, at + 6), head.writeUInt32LE(file.length, at + 8), head.writeUInt32LE(offset, at + 12);
    offset += file.length;
  });
  return Buffer.concat([head, ...files]);
}

const require = createRequire(import.meta.url);
const { chromium } = require(require.resolve("playwright", { paths: [execSync("npm root -g").toString().trim()] }));
const browser = await chromium.launch();
const page = await browser.newPage();
/** Draws an SVG on `w` by `h` real pixels. */
async function draw(source, w, h, type) {
  const [url, rgba] = await page.evaluate(
    async ([source, w, h, type]) => {
      const image = new Image();
      image.src = `data:image/svg+xml,${encodeURIComponent(source.replace("<svg ", `<svg width="${w}" height="${h}" `))}`;
      await image.decode();
      const canvas = Object.assign(document.createElement("canvas"), { width: w, height: h }), g = canvas.getContext("2d");
      g.drawImage(image, 0, 0);
      return [canvas.toDataURL(type, 0.9), [...g.getImageData(0, 0, w, h).data]];
    },
    [source, w, h, type],
  );
  return { size: w, rgba, png: Buffer.from(url.split(",")[1], "base64") };
}
for (const [name, icon] of [["vanta", program], ["page", (s) => sheet(s, false)], ["pdf", (s) => sheet(s, true)]]) {
  const pictures = [];
  for (const s of SIZES) pictures.push(await draw(icon(s), s, s));
  save(`${name}.ico`, ico(pictures));
}

// ---- Pictures: the mark standing on the day dial, as on the new tab page ----
/** Pixels as a picture an SVG can hold. */
const picture = ({ width, height, data }) => page.evaluate(async ([bytes, width, height]) => {
  const canvas = Object.assign(document.createElement("canvas"), { width, height });
  const data = Uint8ClampedArray.from(atob(bytes), (c) => c.charCodeAt(0));
  canvas.getContext("2d").putImageData(new ImageData(data, width, height), 0, 0);
  return canvas.toDataURL();
}, [Buffer.from(data.buffer).toString("base64"), width, height]);

/** `u` is how many pixels one unit is; everything else is in units: where the point stands, the mark, the dial's radius, and the name's top and width. */
async function scene(w, h, u, { tip, mark, R, deep, name, wide }) {
  const cx = w / 2, cy = (tip + 3 + R) * u, line = Math.max(1, Math.round(u));
  const metal = fan(Math.round((R - 24) * u), Math.round(deep * u), { tint: [1, 1, 1.045], dark: 0.05, lamp: 0.5 });
  let marks = "";
  // An hour is as wide as it is on the new tab page, whatever the radius.
  const step = 8.6 / R, count = Math.ceil(w / u / 2 / 8.6) + 4;
  for (let m = -count; m <= count; m++) {
    const a = m * step, long = (m % 12 ? (m % 3 ? 5 : 8) : 13) * u, r = (R - 4) * u;
    const p = (r) => `${(cx + Math.sin(a) * r).toFixed(1)} ${(cy - Math.cos(a) * r).toFixed(1)}`;
    marks += `<path stroke="#F5F5F7" stroke-opacity="${((m % 3 ? 0.5 : 0.95) * (1 - (m / count) ** 2)).toFixed(2)}" stroke-width="${line}" d="M${p(r)}L${p(r - long)}"/>`;
  }
  return svg(`${w} ${h}`,
    `<defs><linearGradient id="r"><stop stop-color="#fff" stop-opacity="0"/><stop offset=".45" stop-color="#fff" stop-opacity=".9"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>` +
      `<linearGradient id="e" gradientUnits="userSpaceOnUse" x2="${w}"><stop stop-color="#fff" stop-opacity="0"/><stop offset=".45" stop-color="#fff" stop-opacity=".8"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient></defs>` +
      `<rect width="${w}" height="${h}" fill="#09090B"/><image href="${await picture(metal)}" x="${cx - metal.width / 2}" y="${cy - Math.round((R - 24) * u)}" width="${metal.width}" height="${metal.height}"/>` +
      `<g fill="none"><circle cx="${cx}" cy="${cy}" r="${R * u}" stroke="url(#e)" stroke-width="${line}"/>${marks}</g>` +
      placed(metalSvg(), cx - (mark / 2) * u, (tip - mark * 0.97) * u, mark * u) +
      `<svg x="${cx - (wide / 2) * u}" y="${name * u}" width="${wide * u}" height="${(wide * u * 100) / WORD.width}" viewBox="0 0 ${WORD.width} 100" fill="#F5F5F7">${word(WORD).replace(/^<svg[^>]*>|<\/svg>$/g, "")}</svg>`);
}

// Inno Setup's own sizes for 100, 125, 150, 175, 200, 225 and 250 %.
mkdirSync(new URL("installer/", here), { recursive: true });
const PERCENT = [100, 125, 150, 175, 200, 225, 250];
const SIDE = [[164, 314], [192, 386], [246, 459], [273, 556], [328, 604], [355, 700], [410, 797]], CORNER = [58, 71, 85, 99, 112, 127, 143];
for (const [i, percent] of PERCENT.entries()) {
  const [w, h] = SIDE[i], u = w / 164;
  save(`installer/side-${percent}.png`, (await draw(await scene(w, h, u, { tip: 142, mark: 92, R: 330, deep: 170, name: h / u - 44, wide: 96 }), w, h)).png);
  save(`installer/corner-${percent}.png`, (await draw(program(CORNER[i]), CORNER[i], CORNER[i])).png);
}
save("readme.webp", (await draw(await scene(1920, 800, 1.5, { tip: 240, mark: 190, R: 1180, deep: 330, name: 352, wide: 220 }), 1920, 800, "image/webp")).png);
await browser.close();
