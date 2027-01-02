// What a person uses, so that Ctrl+K puts it first. Only commands, settings and Spaces are remembered, never an address or a
// title, and nothing at all in a Ghost window. It stays in the interface's own storage on this computer.
import { win } from "../state/store";
import { count, type Used } from "./count.ts";

const KEY = "vanta.used";

function read(): Used {
  try {
    const kept: unknown = JSON.parse(localStorage.getItem(KEY) ?? "{}");
    return Object.fromEntries(Object.entries(kept as Used).filter(([, v]) => Array.isArray(v) && v.length === 2 && v.every(Number.isFinite)));
  } catch {
    return {};
  }
}
let now: Used | undefined;
export const used = () => (now ??= typeof localStorage === "undefined" ? {} : read());
export function learn(id: string) {
  if (win.value?.ghost) return;
  // Read again: another window may have learnt something meanwhile.
  now = count(read(), id, Date.now());
  try {
    localStorage.setItem(KEY, JSON.stringify(now));
  } catch {
    // Full or not allowed: then it is known only until the window closes.
  }
}
/** For "forget what Ctrl+K learnt". */
export function forget() {
  now = {};
  localStorage.removeItem(KEY);
}
