// A canvas that is always drawn on the screen's real pixels, and only when something changed.
import { signal } from "@preact/signals";
import type { RefObject } from "preact";
import { useEffect, useLayoutEffect, useRef } from "preact/hooks";
import { run } from "../motion";

/** Windows' high contrast: its few colours and no others. */
const contrast = matchMedia("(forced-colors: active)");
export const forced = signal(contrast.matches);

const drawers = new Set<() => void>();
const again = () => {
  for (const draw of [...drawers]) draw();
  // While a new theme fades in, the canvases fade with it.
  return document.documentElement.getAnimations().some((a) => a.playState === "running");
};
/** Draw every canvas again before the next frame: the theme or the typeface changed. */
export const lookChanged = () => run(again, "draw");

contrast.addEventListener("change", () => {
  forced.value = contrast.matches;
  lookChanged();
});

let watching = false;
/** Calls `draw` when the theme changes, or the canvas changes size in real pixels: also when the window moves to a screen
 * with another scale. */
function follow(canvas: HTMLCanvasElement, draw: () => void) {
  if (!watching) {
    watching = true;
    new MutationObserver(lookChanged).observe(document.documentElement, { attributes: true });
    document.fonts.addEventListener("loadingdone", lookChanged);
  }
  drawers.add(draw);
  const size = new ResizeObserver(draw);
  size.observe(canvas, { box: "device-pixel-content-box" });
  return () => {
    size.disconnect();
    drawers.delete(draw);
  };
}

/** Reads a CSS variable from where the canvas stands, so a small picture of another theme is drawn in that theme. */
export type Token = (name: string) => string;
const tokens = (canvas: HTMLCanvasElement): Token => {
  const style = getComputedStyle(canvas);
  // The browser changes the page's colours by itself, but not a canvas's.
  if (forced.peek()) return (name) => (name === "--mark-off" || name === "--ink2" ? "GrayText" : name.startsWith("--f") ? style.getPropertyValue(name) : "CanvasText");
  return (name) => style.getPropertyValue(name).trim() || "#888";
};

/** Draws in CSS pixels. `px` is the size of one real pixel, for lines that must be sharp. */
export type Draw = (g: CanvasRenderingContext2D, width: number, height: number, token: Token, px: number) => void;
/** `deps`: what the drawing depends on, besides its size and the theme. What moves by itself calls `.draw()` instead. */
export function useCanvas(draw: Draw, deps: readonly unknown[]): RefObject<HTMLCanvasElement | null> & { draw(): void } {
  const ref = useRef(null as HTMLCanvasElement | null) as ReturnType<typeof useCanvas>;
  ref.draw ??= () => redraw.current();
  const redraw = useRef(() => {});
  useLayoutEffect(() => {
    const canvas = ref.current!;
    redraw.current = () => {
      // From the layout, so an animation that scales a parent doesn't change the drawing.
      const width = canvas.offsetWidth, height = canvas.offsetHeight, ratio = devicePixelRatio;
      if (!width || !height) return;
      const w = Math.round(width * ratio), h = Math.round(height * ratio), g = canvas.getContext("2d")!;
      if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
      g.reset();
      g.scale(w / width, h / height);
      draw(g, width, height, tokens(canvas), 1 / ratio);
    };
    redraw.current();
  }, deps);
  useLayoutEffect(() => follow(ref.current!, () => redraw.current()), []);
  return ref;
}

/** Finished pixels, worked out after the first frame is on screen and then faded in. `key` names what they depend on besides
 * their size, so nothing is worked out twice. */
export function usePixels(key: string, paint: (ratio: number) => ImageData) {
  const ref = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const canvas = ref.current!;
    let drawn = "", timer = 0;
    const draw = () => {
      const now = `${devicePixelRatio} ${canvas.offsetWidth} ${canvas.offsetHeight}`;
      if (now === drawn || !canvas.offsetWidth) return;
      drawn = now;
      const pixels = paint(devicePixelRatio);
      [canvas.width, canvas.height] = [pixels.width, pixels.height];
      canvas.getContext("2d")!.putImageData(pixels, 0, 0);
      canvas.dataset.ready = "";
    };
    let stop = () => {};
    const frame = requestAnimationFrame(() => (timer = window.setTimeout(() => (stop = follow(canvas, draw)))));
    return () => (cancelAnimationFrame(frame), clearTimeout(timer), stop());
  }, [key]);
  return ref;
}
