// How much VANTA moves, in one place. Everything in motion/ and wallpaper/ asks here and nowhere else. `index.ts` fills
// these from the settings; this file knows nothing of them, so springs can be tested without a window.
import { signal } from "@preact/signals";

/** full: everything. calm: things answer, without overshoot, tilt, ripples or movement of their own. off: they change at once. */
export type Life = "full" | "calm" | "off";
export const life = signal<Life>("full");
/** Animation speed from the settings, 1 is normal. */
export const pace = signal(1);
/** False while the window is hidden or another one has the keyboard: then no light is drawn and no scene runs. */
export const awake = signal(true);
