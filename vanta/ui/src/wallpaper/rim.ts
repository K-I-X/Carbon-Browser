// The smoked glass: it catches the lamp, and when it is selected a light runs both ways round its rim from the point
// that was touched and settles to a soft silver glow.
import { body } from "../motion/body.ts";
import { life, pace } from "../motion/life.ts";
import { PANEL } from "../motion/spring.ts";

const SVG = "http://www.w3.org/2000/svg";
/** Where on the rim of a w by h box with round corners a point belongs: 0 to 1, clockwise, from the end of the top left corner. */
export function onRim(x: number, y: number, w: number, h: number, r: number): number {
  const turn = (Math.PI / 2) * r, a = w - 2 * r, b = h - 2 * r, whole = 2 * (a + b) + 4 * turn, clamp = (v: number, most: number) => Math.max(0, Math.min(most, v));
  const near = [y, w - x, h - y, x], side = near.indexOf(Math.min(...near));
  const along = [clamp(x - r, a), a + turn + clamp(y - r, b), a + turn + b + turn + clamp(w - r - x, a), 2 * a + b + 3 * turn + clamp(h - r - y, b)];
  return along[side]! / whole;
}

/** Makes an element smoked glass. It is selected while the keyboard is in it. For a ref: `useAttached(glass)`. */
export function glass(element: HTMLElement) {
  element.dataset.glass = "";
  element.dataset.lamp ??= "";
  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("class", "w-rim");
  svg.setAttribute("aria-hidden", "true");
  // Two of each: one runs with the clock, one against it. Tails of several lengths lie on each other, so the light fades out.
  const LONG = [0.501, 0.17, 0.11, 0.065, 0.03];
  const lines = ["set", "tail", "tail", "tail", "head"].flatMap((name) => [name, name]).map((name) => {
    const line = svg.appendChild(document.createElementNS(SVG, "rect"));
    line.setAttribute("class", name);
    line.setAttribute("pathLength", "1");
    return line;
  });
  element.append(svg);

  let touched: { x: number; y: number; at: number } | null = null, running: Animation[] = [];
  const leave = new AbortController(), { signal } = leave;
  function select() {
    if (element.dataset.selected !== undefined) return;
    element.dataset.selected = "";
    const w = element.offsetWidth, h = element.offsetHeight, r = Math.min(parseFloat(getComputedStyle(element).borderTopLeftRadius) || 0, h / 2);
    for (const line of lines) for (const [name, value] of [["x", 0.5], ["y", 0.5], ["width", w - 1], ["height", h - 1], ["rx", Math.max(0, r - 0.5)]] as const) line.setAttribute(name, String(value));
    const from = touched && performance.now() - touched.at < 500 ? onRim(touched.x, touched.y, w, h, r) : onRim(0, h / 2, w, h, r);
    for (const old of running) old.cancel();
    if (life.peek() !== "full") return void lines.slice(0, 2).forEach((line) => (line.style.strokeDasharray = "1 0"));
    const time = { duration: 760 / pace.peek(), easing: "cubic-bezier(.3,.55,.2,1)", fill: "both" } as const;
    running = lines.map((line, i) => {
      const way = i % 2 ? -1 : 1, kind = i >> 1, long = LONG[kind]!;
      // A dash from `start`, `length` long: the first two lines grow to half the rim each, the others are short and travel.
      const dash = (length: number, front: number) => ({ strokeDasharray: `${length} ${1 - length}`, strokeDashoffset: `${-(way > 0 ? from + front - length : from - front)}` });
      if (!kind) return line.animate([dash(0, 0), dash(long, long)], time);
      // The tail grows out of the touch, and where the two lights meet they go out.
      const bright = kind === 4 ? 1 : 0.3;
      return line.animate([{ ...dash(0.002, 0.002), opacity: bright }, { ...dash(long, 0.25), opacity: bright, offset: 0.5 }, { ...dash(long * 0.3, 0.5), opacity: 0 }], time);
    });
  }
  function rest() {
    delete element.dataset.selected;
    body(element).to({ y: 0 }, PANEL);
  }
  element.addEventListener("pointerdown", (e) => {
    const { left, top } = element.getBoundingClientRect();
    touched = { x: e.clientX - left, y: e.clientY - top, at: performance.now() };
  }, { signal, capture: true });
  element.addEventListener("focusin", () => (select(), void body(element).to({ y: -2 }, PANEL)), { signal });
  element.addEventListener("focusout", (e) => !element.contains(e.relatedTarget as Node) && rest(), { signal });
  // Suggestions grow out of it: the rim goes with its size.
  const size = new ResizeObserver(() => {
    // Hidden, it has no size and no rim; it is called again when it is shown.
    if (!element.offsetWidth) return;
    for (const line of lines) (line.setAttribute("width", String(element.offsetWidth - 1)), line.setAttribute("height", String(element.offsetHeight - 1)));
  });
  size.observe(element);
  return () => {
    leave.abort();
    size.disconnect();
    svg.remove();
  };
}
