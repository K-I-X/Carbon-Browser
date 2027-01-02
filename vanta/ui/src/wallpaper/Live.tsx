// A wallpaper in small, for a picker. All of them are drawn by one graphics context, one after another; the one that is
// pointed at comes alive, and its light is where the pointer is.
import { useEffect, useMemo, useRef } from "preact/hooks";
import { theme, worn } from "../look/look";
import { life } from "../motion/life.ts";
import { Spring } from "../motion/spring.ts";
import { wallpaperOf } from "./registry.ts";
import type { Look } from "./scene.ts";
import { Stage } from "./stage.ts";
import { lookOf, values } from "./Wallpaper";

/** How much more of the scene it shows than its own size. */
const WIDER = 3.6;
let shared: Stage | null = null, users = 0;
/** They wait for each other: there is only one canvas to draw on. */
let queue: Promise<unknown> = Promise.resolve();

export function Live({ id, source, options, look }: { id: string; source?: string; options?: Readonly<Record<string, number>>; look?: Look }) {
  const ref = useRef<HTMLCanvasElement>(null), wallpaper = wallpaperOf(id);
  const now = useMemo(() => look ?? lookOf(theme.value, worn.value), [look, theme.value, worn.value]);
  const wear = useRef(now);
  wear.current = now;
  const paint = useRef(() => {});
  useEffect(() => {
    const canvas = ref.current, { scene } = wallpaper;
    if (!canvas || !scene) return;
    users++;
    shared ??= new Stage(new OffscreenCanvas(1, 1) as unknown as HTMLCanvasElement, true);
    const stage = shared;
    let w = 0, h = 0, over = false, gone = false;
    const light = new Spring([0, 0, 0.75], [{ quick: 40, damp: 1 }, { quick: 40, damp: 1 }, { quick: 14, damp: 1 }], ([x, y, on]) => owner === canvas && stage.light(x!, y!, on!), [0.3, 0.3, 0.005]);
    const take = async () => {
      if (gone || !stage.works || !w) return;
      owner = canvas;
      stage.after = () => owner === canvas && canvas.getContext("2d")!.drawImage(stage.canvas, 0, 0);
      stage.forget();
      stage.dress(wear.current);
      // Without graphics what was painted goes, so that the still picture behind it is seen and not the last theme's.
      if (stage.lost) return canvas.getContext("2d")!.clearRect(0, 0, canvas.width, canvas.height);
      await stage.show(scene, values(scene.options, options));
      if (owner !== canvas || gone) return;
      stage.fit(w * WIDER, h * WIDER, canvas.width / (w * WIDER));
      stage.light(light.at[0]!, light.at[1]!, light.at[2]!);
      stage.draw();
    };
    paint.current = () => void (queue = queue.then(take, take));
    const size = new ResizeObserver(() => {
      [w, h] = [canvas.clientWidth, canvas.clientHeight];
      if (!w || !h) return;
      [canvas.width, canvas.height] = [Math.round(w * devicePixelRatio), Math.round(h * devicePixelRatio)];
      if (!over) light.jump([w * WIDER * 0.64, h * WIDER * 0.52, 0.75]);
      paint.current();
    });
    size.observe(canvas);
    const leave = new AbortController(), { signal } = leave;
    canvas.addEventListener("pointermove", (e) => {
      if (life.peek() === "off") return;
      if (!over) paint.current();
      over = true;
      light.to([e.offsetX * WIDER, e.offsetY * WIDER, 1]);
    }, { signal, passive: true });
    canvas.addEventListener("pointerleave", () => ((over = false), light.to([w * WIDER * 0.64, h * WIDER * 0.52, 0.75])), { signal });
    return () => {
      gone = true;
      leave.abort();
      size.disconnect();
      if (owner === canvas) owner = null;
      if (--users === 0) (stage.stop(), (shared = null));
    };
  }, [id]);
  useEffect(() => paint.current(), [now, JSON.stringify(options)]);
  if (wallpaper.kind === "picture" && source) return <img class="w-live" src={source} alt="" draggable={false} />;
  if (wallpaper.kind === "video" && source) return <video class="w-live" src={source} muted loop playsInline onPointerEnter={(e) => void e.currentTarget.play().catch(() => {})} onPointerLeave={(e) => e.currentTarget.pause()} />;
  return wallpaper.scene ? <canvas class="w-live" ref={ref} style={{ background: wallpaper.scene.still(now) }} /> : <span class="w-live" />;
}
let owner: HTMLCanvasElement | null = null;
