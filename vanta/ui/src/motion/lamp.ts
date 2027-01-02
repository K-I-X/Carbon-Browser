// The lamp your cursor carries. One listener for the whole window. Any element with `data-lamp` catches its light when the
// pointer is near: three variables on that element, read by motion.css. Only elements within reach are written to, and
// when the pointer rests nothing runs.
import { awake, life } from "./life.ts";
import { run } from "./loop.ts";
import { Spring } from "./spring.ts";

const REACH = 120;
/** Rects are measured again after this long while the pointer moves: things may have moved without telling. */
const STALE = 160;

/** Where the light is, in the window, and how bright, 0 to 1. */
export const lamp = { x: 0, y: 0, on: 0 };
const watchers = new Set<() => void>();
/** Called in every frame in which the light moved or changed. For canvases; elements use `data-lamp`. */
export function onLamp(watch: () => void) {
  watchers.add(watch);
  return () => void watchers.delete(watch);
}

interface Near {
  element: HTMLElement;
  rect: DOMRect;
}
let near: Near[] = [], measured = -1e9;
const lit = new Set<HTMLElement>();

// Light has hardly any weight, but a trace of it hides the steps of a slow mouse.
const spring = new Spring([0, 0, 0], [{ quick: 75, damp: 1 }, { quick: 75, damp: 1 }, { quick: 14, damp: 1 }], ([x, y, on]) => {
  [lamp.x, lamp.y, lamp.on] = [x!, y!, on!];
  light();
  for (const watch of watchers) watch();
}, [0.2, 0.2, 0.004]);

/** All reading, before anything in this frame is written. */
function measure() {
  measured = performance.now();
  near = [];
  for (const element of document.querySelectorAll<HTMLElement>("[data-lamp]")) {
    const rect = element.getBoundingClientRect();
    // Everything the light could reach before the next measurement.
    if (rect.width && rect.right > lamp.x - 420 && rect.left < lamp.x + 420 && rect.bottom > lamp.y - 420 && rect.top < lamp.y + 420) near.push({ element, rect });
  }
  return false;
}
function light() {
  const now = new Set<HTMLElement>();
  for (const { element, rect } of near) {
    const dx = Math.max(rect.left - lamp.x, 0, lamp.x - rect.right), dy = Math.max(rect.top - lamp.y, 0, lamp.y - rect.bottom);
    const close = 1 - Math.hypot(dx, dy) / REACH;
    if (close <= 0 || lamp.on < 0.005) continue;
    now.add(element);
    const { style } = element;
    style.setProperty("--lamp-x", `${(lamp.x - rect.left).toFixed(1)}px`);
    style.setProperty("--lamp-y", `${(lamp.y - rect.top).toFixed(1)}px`);
    style.setProperty("--lamp", (lamp.on * close * close * (3 - 2 * close)).toFixed(3));
  }
  for (const element of lit) if (!now.has(element)) (lit.delete(element), element.style.setProperty("--lamp", "0"));
  for (const element of now) lit.add(element);
}

function move(e: PointerEvent) {
  if (e.pointerType === "touch" && e.type !== "pointerdown") return;
  if (life.peek() === "off" || !awake.peek()) return;
  const stale = performance.now() - measured > STALE;
  // After a pause it lights up where the pointer is now, not where it was.
  if (spring.goal[2] === 0 && spring.at[2]! < 0.05) spring.jump([e.clientX, e.clientY, undefined]);
  if (stale) run(measure, "measure");
  spring.to([e.clientX, e.clientY, 1]);
}
export const lampOut = () => spring.to([undefined, undefined, 0]);

/** Starts listening. `index.ts` does this once. */
export function startLamp() {
  for (const [name, syntax, value] of [["--lamp-x", "<length>", "0px"], ["--lamp-y", "<length>", "0px"], ["--lamp", "<number>", "0"]] as const)
    // Not inherited, so lighting a card doesn't work out the styles of everything in it again.
    CSS.registerProperty({ name, syntax, inherits: false, initialValue: value });
  addEventListener("pointermove", move, { passive: true });
  addEventListener("pointerdown", move, { passive: true });
  addEventListener("pointerup", (e) => e.pointerType === "touch" && lampOut(), { passive: true });
  document.documentElement.addEventListener("pointerleave", lampOut);
  const moved = () => {
    measured = -1e9;
    if (spring.goal[2]) {
      run(measure, "measure");
      run(() => (light(), false));
    }
  };
  addEventListener("scroll", moved, { capture: true, passive: true });
  addEventListener("resize", moved);
}
