// What lies behind the new tab page: a live scene, the person's own picture or video, or nothing.
import { effect, signal } from "@preact/signals";
import { useLayoutEffect, useMemo, useRef } from "preact/hooks";
import { awake, life, pace } from "../motion/life.ts";
import { theme, worn } from "../look/look";
import { isDark, metalOf, rgb, type Colours, type Theme } from "../look/theme";
import { behind } from "./readable.ts";
import { wallpaperOf } from "./registry.ts";
import type { Dial, Look, Option, RGB } from "./scene.ts";
import { Stage } from "./stage.ts";
import "./wallpaper.css";

/** Where the day dial is, in the wallpaper's own pixels, and how far it is turned, in radians. The dial writes these. */
export const dialPlace = signal<Dial | null>(null);
export const dialTurn = signal(0);

const unit = (hex: string) => rgb(hex).map((v) => v / 255) as unknown as RGB;
export function lookOf(theme: Theme, colours: Colours): Look {
  const { tint, dark, lamp } = metalOf(theme);
  return { bg: unit(colours.page), ink: unit(colours.ink), accent: unit(theme.accent), tint, dark, shine: lamp / 0.34, day: isDark(theme) ? 0 : 1 };
}
/** Every option's value, in order: the person's, or the scene's own. */
export const values = (options: readonly Option[], set: Readonly<Record<string, number>> = {}) => options.map(({ key, value, min, max }) => Math.min(max, Math.max(min, set[key] ?? value)));

export interface WallpaperProps {
  /** See registry.ts. */
  id: string;
  options?: Readonly<Record<string, number>>;
  /** The address of the picture or video. */
  source?: string;
}

/** Everything here happens beside Preact: pictures load, shaders compile and old ones fade, in their own time. */
class Wall {
  private box: HTMLElement;
  private canvas = document.createElement("canvas");
  private stage: Stage | null = null;
  private media: HTMLImageElement | HTMLVideoElement | null = null;
  private wanted = "";
  private busy = 0;
  private ends: (() => void)[];

  constructor(box: HTMLElement) {
    this.box = box;
    this.canvas.dataset.wait = "";
    box.append(this.canvas);
    this.ends = [
      effect(() => this.stage?.dial(dialPlace.value)), effect(() => this.stage?.turn(dialTurn.value)),
      effect(() => void (awake.value && life.value !== "off" ? this.media instanceof HTMLVideoElement && this.media.play().catch(() => {}) : this.media instanceof HTMLVideoElement && this.media.pause())),
    ];
  }
  private fade(old: HTMLElement | null, opacity: [number, number]) {
    if (!old) return;
    const done = () => opacity[1] === 0 && old.remove();
    old.animate({ opacity }, { duration: life.peek() === "off" ? 0 : 260 / pace.peek(), easing: "linear", fill: "both" }).finished.then(done, done);
  }

  dress(look: Look, id: string) {
    this.stage?.dress(look);
    const { scene } = wallpaperOf(id);
    this.box.style.background = scene ? scene.still(look) : "";
  }
  show({ id, options, source }: WallpaperProps, look: Look) {
    const wallpaper = wallpaperOf(id), given = values(wallpaper.options, options), key = `${id} ${source ?? ""}`, changed = key !== this.wanted, old = this.media;
    this.wanted = key;
    if (wallpaper.kind === "scene") {
      if (changed) {
        this.media = null;
        this.fade(old, [1, 0]);
      }
      if (!this.stage) {
        this.stage = new Stage(this.canvas);
        this.stage.dial(dialPlace.peek());
        this.stage.turn(dialTurn.peek());
        this.stage.fit(this.box.clientWidth, this.box.clientHeight);
        this.stage.watch((ground) => this.canvas.dataset.wait === undefined && !this.media && behind(ground, this.box, this.busy));
      }
      this.dress(look, id);
      this.busy = wallpaper.scene!.busy ?? 0;
      const { stage, canvas } = this;
      stage.show(wallpaper.scene!, given, () => {
        if (canvas.dataset.wait !== undefined) return;
        const last = document.createElement("canvas");
        [last.width, last.height] = [canvas.width, canvas.height];
        stage.draw();
        last.getContext("2d")!.drawImage(canvas, 0, 0);
        canvas.after(last);
        this.fade(last, [1, 0]);
      }).then(() => key === this.wanted && stage.works && delete canvas.dataset.wait, (error: unknown) => console.error(error));
      return;
    }
    this.dress(look, id);
    if (wallpaper.kind === "none" || !source) {
      this.media = null;
      this.fade(old, [1, 0]);
      this.canvas.dataset.wait = "";
      return behind(null, this.box);
    }
    const [x, y] = given as [number, number];
    if (!changed && old) return void ((old.style.objectPosition = `${x * 100}% ${y * 100}%`), this.judge(old));
    const now = wallpaper.kind === "video" ? document.createElement("video") : new Image();
    now.style.objectPosition = `${x * 100}% ${y * 100}%`;
    this.media = now;
    const ready = () => {
      if (this.media !== now) return;
      this.box.append(now);
      this.fade(now, [0, 1]);
      // What it covers goes when it is covered.
      setTimeout(() => this.media === now && ((this.canvas.dataset.wait = ""), old?.remove()), 300);
      this.judge(now);
    };
    if (now instanceof HTMLVideoElement) {
      Object.assign(now, { muted: true, loop: true, playsInline: true, disablePictureInPicture: true, src: source });
      now.addEventListener("loadeddata", () => (ready(), awake.peek() && life.peek() !== "off" && void now.play().catch(() => {})), { once: true });
      // A film changes slowly enough to look at it now and then.
      const again = setInterval(() => (now.isConnected || this.media === now ? !now.paused && this.judge(now) : clearInterval(again)), 2000);
    } else {
      now.alt = "";
      now.draggable = false;
      now.src = source;
      now.decode().then(ready, () => console.error("This picture can't be shown as a wallpaper."));
    }
  }
  /** The same small copy of a picture or film, cut and placed as it is shown. */
  private judge(media: HTMLImageElement | HTMLVideoElement) {
    const pen = new OffscreenCanvas(64, 32).getContext("2d", { willReadFrequently: true })!, { clientWidth: w, clientHeight: h } = this.box;
    const [mw, mh] = media instanceof HTMLVideoElement ? [media.videoWidth, media.videoHeight] : [media.naturalWidth, media.naturalHeight];
    if (!mw || !mh || !w || !h) return;
    const scale = Math.max(w / mw, h / mh), [x, y] = media.style.objectPosition.split(" ").map((v) => parseFloat(v) / 100) as [number, number], sw = w / scale, sh = h / scale;
    pen.imageSmoothingQuality = "high";
    pen.drawImage(media, (mw - sw) * x, (mh - sh) * y, sw, sh, 0, 0, 64, 32);
    try {
      behind({ w: 64, h: 32, data: pen.getImageData(0, 0, 64, 32).data }, this.box);
    } catch {
      // From another address the browser won't let us look; then assume the worst.
      behind({ w: 2, h: 1, data: new Uint8Array([0, 0, 0, 255, 255, 255, 255, 255]) }, this.box);
    }
  }
  stop() {
    for (const end of this.ends) end();
    this.stage?.stop();
    if (this.media instanceof HTMLVideoElement) this.media.removeAttribute("src"), this.media.load();
    this.media = null;
    this.box.replaceChildren();
    behind(null, this.box);
  }
}

/** Fills its positioned parent. Lay everything else after it. */
export function Wallpaper(props: WallpaperProps) {
  const box = useRef<HTMLDivElement>(null), wall = useRef<Wall | null>(null);
  const look = useMemo(() => lookOf(theme.value, worn.value), [theme.value, worn.value]);
  useLayoutEffect(() => {
    wall.current = new Wall(box.current!);
    return () => (wall.current!.stop(), void (wall.current = null));
  }, []);
  useLayoutEffect(() => wall.current!.show(props, look), [props.id, props.source, JSON.stringify(props.options), look]);
  return <div class="w-wall" ref={box} aria-hidden="true" />;
}
