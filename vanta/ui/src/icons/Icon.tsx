import { ICONS, type IconName } from "./icons";
import "./icon.css";

/** Always next to words or inside something with a label, so it says nothing itself. */
export const Icon = ({ name, size = 16, class: more = "" }: { name: IconName; size?: number; class?: string }) => (
  <svg class={`v-icon ${more}`} viewBox="0 0 16 16" width={size} height={size} aria-hidden="true"><path d={ICONS[name]} /></svg>
);

/** VANTA's mark in one colour: a broad blade and a needle. It is also the pointer on every scale. */
export const MARK = "M0 0H5L6.7 15ZM11 0H13L6.7 15Z";
export const Mark = ({ size = 17, class: more = "" }: { size?: number; class?: string }) => (
  <svg class={`v-mark ${more}`} viewBox="0 0 13 15" width={(size * 13) / 15} height={size} aria-hidden="true"><path d={MARK} /></svg>
);
