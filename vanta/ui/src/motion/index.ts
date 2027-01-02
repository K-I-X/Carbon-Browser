// Everything that moves in VANTA's interface starts here. Import from this file; it also follows the settings.
import { effect } from "@preact/signals";
import { settings, win } from "../state/store";
import { awake, life, pace, type Life } from "./life.ts";
import { lampOut, startLamp } from "./lamp.ts";
import "./motion.css";

export { body, type Body, type Pose } from "./body.ts";
export { carried, sort, target, type Sort, type SortWish, type TargetWish } from "./drag.ts";
export { useAttached, useMoves, usePlate, useSort } from "./hooks.ts";
export { lamp, onLamp } from "./lamp.ts";
export { awake, life, type Life } from "./life.ts";
export { halt, run } from "./loop.ts";
export { moves } from "./moves.ts";
export { plate } from "./plate.ts";
export { ripple, tilt } from "./press.ts";
export { CARD, NEEDLE, PANEL, PLATE, Spring, type Feel } from "./spring.ts";

const less = matchMedia("(prefers-reduced-motion: reduce)");
const text = (key: string) => String(settings.value[key] ?? "");

function follow() {
  const wanted = text("appearance.life"), motion = text("accessibility.motion"), speed = Number(settings.value["appearance.speed"] ?? 1);
  // Windows' own setting means off, unless the person told VANTA otherwise.
  const system = (motion === "" || motion === "system") && (less.matches || !!win.value?.reducedMotion);
  life.value = motion === "less" || system || speed === 0 ? "off" : wanted === "calm" || wanted === "off" ? (wanted as Life) : "full";
  pace.value = speed > 0 ? speed : 1;
  document.documentElement.dataset.life = life.value;
}
effect(follow);
less.addEventListener("change", follow);

function look() {
  awake.value = !document.hidden && win.value?.focused !== false;
  if (!awake.value) lampOut();
}
effect(look);
document.addEventListener("visibilitychange", look);
startLamp();
