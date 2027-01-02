// Every wallpaper there is, in the order they are offered.
import { aurora } from "./scenes/aurora.ts";
import { filings } from "./scenes/filings.ts";
import { glass } from "./scenes/glass.ts";
import { metal } from "./scenes/metal.ts";
import { silver } from "./scenes/silver.ts";
import type { Option, Scene } from "./scene.ts";

/** scene: drawn live. picture, video: the person's own. none: the theme's plain ground. */
export type Kind = "scene" | "picture" | "video" | "none";
export interface Wallpaper {
  id: string;
  name: string;
  about: string;
  kind: Kind;
  options: readonly Option[];
  scene?: Scene;
}
const live = [metal, silver, glass, filings, aurora].map((scene): Wallpaper => ({ id: scene.id, name: scene.name, about: scene.about, kind: "scene", options: scene.options, scene }));
/** How a picture or video lies in the window: in parts of it, from 0 to 1. */
const PLACE: readonly Option[] = [
  { key: "x", name: "From the left", min: 0, max: 1, value: 0.5 },
  { key: "y", name: "From the top", min: 0, max: 1, value: 0.5 },
];
export const WALLPAPERS: readonly Wallpaper[] = [
  ...live,
  { id: "picture", name: "Your picture", about: "From a file", kind: "picture", options: PLACE },
  { id: "video", name: "Your video", about: "From a file, without sound", kind: "video", options: PLACE },
  { id: "none", name: "None", about: "The theme's own ground", kind: "none", options: [] },
];
export const wallpaperOf = (id: string): Wallpaper => WALLPAPERS.find((w) => w.id === id) ?? WALLPAPERS[0]!;
