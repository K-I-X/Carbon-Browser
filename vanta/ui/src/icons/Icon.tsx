import { ICONS, type IconName } from "./icons";
import "./icon.css";

/** Always next to words or inside something with a label, so it says nothing itself. */
export const Icon = ({ name, size = 16, class: more = "" }: { name: IconName; size?: number; class?: string }) => (
  <svg class={`v-icon ${more}`} viewBox="0 0 16 16" width={size} height={size} aria-hidden="true"><path d={ICONS[name]} /></svg>
);
