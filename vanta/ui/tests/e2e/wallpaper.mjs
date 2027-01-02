// The metal under the dial turns with it. Needs `npm run dev` and Playwright. The page is the wallpaper's own, where the dial can be turned from here.
import assert from "node:assert/strict";
import { browser, done, errors, URL_UI, until } from "./kit.mjs";

const page = await browser.newPage({ viewport: { width: 900, height: 600 } });
page.on("pageerror", (e) => errors.push(e.message));
await page.routeWebSocket(/./, () => {});
await page.goto(`${URL_UI}src/wallpaper/play.html`);
await page.waitForFunction(() => globalThis.play);
await page.mouse.move(2, 2);

/** The same picture twice: nothing moves any more. */
const rest = async () => {
  let last = Buffer.alloc(0);
  return until("the metal comes to rest", async () => {
    const before = last;
    await page.waitForTimeout(300);
    last = await page.locator("canvas").first().screenshot();
    return before.equals(last) && last;
  }, 20_000);
};
const before = await rest();
const marks = () => page.locator(".q-dial").innerHTML(), scale = await marks();
await page.evaluate(() => (globalThis.play.dialTurn.value += 0.2));
await until("the dial turns", async () => (await marks()) !== scale);
// Only the metal, far below the scale's own lines.
const { width, height } = await page.evaluate(() => ({ width: innerWidth, height: innerHeight }));
const metal = (picture) => page.evaluate(async ([png, w, h]) => {
  const image = new Image(), canvas = document.createElement("canvas");
  image.src = `data:image/png;base64,${png}`;
  await image.decode();
  canvas.width = w / 2, canvas.height = 40;
  const pen = canvas.getContext("2d");
  pen.drawImage(image, w / 4, h - 60, w / 2, 40, 0, 0, w / 2, 40);
  return [...pen.getImageData(0, 0, w / 2, 40).data];
}, [picture.toString("base64"), width, height]);
const [a, b] = [await metal(before), await metal(await rest())];
const change = a.reduce((sum, value, i) => sum + Math.abs(value - b[i]), 0) / a.length;
console.log(`the metal changed by ${change.toFixed(2)} steps of 255`);
assert.ok(change > 0.5, "the metal turns with the dial");
await done("wallpaper");
