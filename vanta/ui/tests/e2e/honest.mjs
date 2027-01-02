// What the interface says about a page it knows nothing about, and that undoing puts things back. Needs `npm run dev` and Playwright.
import assert from "node:assert/strict";
import { book, done, open, report, row, until } from "./kit.mjs";

const shot = async (page, name) => process.env.SHOTS && (await page.waitForTimeout(500), await page.screenshot({ path: `${process.env.SHOTS}/${name}.png` }));

{ // A page without a server never claims to be on this computer.
  const page = await open("set=tabs.layout:vertical"), { active } = await book(page);
  const shows = async (to, title, name) => {
    await page.evaluate(async ([id, to]) => (await import("/src/mock/tabs.ts")).change(id, to), [active, { stage: undefined, ...to }]);
    await page.locator(".a-lock").click();
    await until(`${to.url} (${to.security}): ${title}`, async () => (await page.locator(".a-site h3").textContent()) === title);
    const text = await page.locator(".a-site").textContent();
    assert.ok(!/your computer/.test(text), text);
    await shot(page, name);
    await page.keyboard.press("Escape");
    await until("closed", async () => !(await page.locator(".a-site").count()));
  };
  await shows({ url: "about:blank", security: "unknown" }, "It isn't known who made this page", "about-blank");
  await shows({ url: "blob:https://evil.example/0f1e", security: "unknown" }, "It isn't known who made this page", "blob");
  await shows({ url: "https://slow.example/", security: "unknown" }, "This page hasn't arrived yet", "not-arrived");
  await page.close();
}

{ // Undo after removing a Space one isn't in: the same order, the same page in front.
  const page = await open("set=tabs.layout:vertical"), was = await book(page), spaces = () => page.evaluate(() => globalThis.stand.world.spaces.map((s) => s.id));
  const order = await spaces(), other = order[1];
  assert.ok(order.length > 2 && was.space !== other, "the second of three, in the background");
  const call = (area, args) => page.evaluate(async ([area, args]) => (await import("/src/bridge.ts")).call(area, args), [area, args]);
  await call("spaces", { cmd: "remove", space: other });
  await call("tabs", { cmd: "reopen", closed: null });
  const now = await book(page);
  assert.deepEqual([await spaces(), now.space, now.active, now.tabs.length], [order, was.space, was.active, was.tabs.length]);
  await page.close();
}

{ // A small page fills its box in a window of any shape.
  for (const size of [{ width: 1920, height: 1000 }, { width: 900, height: 1000 }]) {
    const page = await open("", size);
    // A page has the shape of the window only once it was on the screen.
    const front = (await book(page)).active;
    await row(page, "Flights").click();
    await until("shown", async () => (await book(page)).active !== front);
    await page.evaluate(async (tab) => (await import("/src/bridge.ts")).call("tabs", { cmd: "activate", tab }), front);
    await page.mouse.move(size.width / 2, 600);
    await page.waitForTimeout(400);
    await row(page, "Flights").hover();
    const [preview] = await until("its page comes", async () => ((await report(page)).previews.length ? (await report(page)).previews : null));
    const boxes = await page.evaluate((id) => [...document.querySelectorAll(`#pages [data-tab="${id}"], #pages [data-tab="${id}"] .page`)].map((e) => e.getBoundingClientRect().toJSON()), preview.tab);
    await shot(page, `card-${size.width}`);
    const [box, inner] = boxes;
    assert.ok(inner.bottom >= box.bottom - 1 && inner.right >= box.right - 1, `${size.width}x${size.height}: the page ends at ${inner.right}, ${inner.bottom} in a box to ${box.right}, ${box.bottom}`);
    await page.close();
  }
}
await done("honest");
