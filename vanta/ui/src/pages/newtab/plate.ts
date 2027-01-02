// A dark glass card on the wallpaper: readable whatever lies behind it, and its rim catches the lamp.
import { onWallpaper } from "../../wallpaper";

export function glassPlate(element: HTMLElement) {
  element.dataset.glass = "";
  element.dataset.lamp = "rim";
  return onWallpaper(element);
}
