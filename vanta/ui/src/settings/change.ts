// Changing settings: saving, trying before choosing, and taking back. Everything that changes one goes through here.
import { computed, effect, signal } from "@preact/signals";
import type { Boot } from "../api/gen/Boot";
import type { Def } from "../api/gen/Def";
import { call } from "../bridge";
import { toast } from "../controls/say";
import { boot, kept, trial } from "../state/store";
import { side, type SideState } from "../window/frame";

export type Values = Boot["settings"];
export const defs = signal<Def[]>([]);
let asked = false;
boot.subscribe((now) => {
  if (!now || asked) return;
  asked = true;
  void call<Def[], "settings">("settings", { cmd: "list" }).then((list) => void (defs.value = list), (error: unknown) => console.error(error));
});
const byKey = computed(() => new Map(defs.value.map((d) => [d.key, d])));
/** Nothing for a setting whose feature isn't there yet. */
export const defOf = (key: string) => byKey.value.get(key);

export const same = (a: unknown, b: unknown): boolean => a === b || JSON.stringify(a) === JSON.stringify(b);

// shortcut: the window keeps `tabs.side` beside the interface, so it isn't shared between profiles; gone when the program has it
const sideKept = signal(side.value);
effect(() => {
  if (!trial.value || !("tabs.side" in trial.value)) sideKept.value = side.value;
});
/** What is chosen, also while something else is being tried. */
export const now = (key: string) => kept.value[key] ?? (key === "tabs.side" ? sideKept.value : defOf(key)?.default);
export const isDefault = (def: Def) => same(kept.value[def.key] ?? def.default, def.default);

/** What was there before each change, the newest last. Only for as long as the window is open. */
const past = signal<Values[]>([]);
export const canUndo = computed(() => past.value.length > 0);

interface How {
  /** Offer Undo in a notice: for changes made where nothing else shows that it happened. */
  undo?: boolean;
  /** What the notice says. */
  words?: string;
}
async function save(values: Values) {
  await Promise.all(Object.entries(values).map(([key, value]) => (key === "tabs.side" && !defOf(key) ? side.set(value as SideState) : call("settings", { cmd: "set", key, value }))));
}
const sorry = (error: unknown) => void toast({ text: (error as Error).message, bad: true, icon: "warning", name: "setting" });

/** Saves several settings as one change. Resolves to whether all were. */
export async function put(values: Values, { undo: offer, words }: How = {}): Promise<boolean> {
  const before = Object.fromEntries(Object.keys(values).filter((key) => !same(now(key), values[key])).map((key) => [key, now(key) ?? null]));
  const keys = Object.keys(before);
  if (!keys.length) return true;
  try {
    await save(Object.fromEntries(keys.map((key) => [key, values[key]!])));
  } catch (error) {
    sorry(error);
    return false;
  }
  past.value = [...past.value, before].slice(-50);
  if (offer) toast({ text: words ?? `${keys.map((k) => defOf(k)?.title ?? k).join(", ")} changed`, icon: "check", name: "setting", action: { label: "Undo", run: () => void undo(before) } });
  return true;
}
export const set = (key: string, value: unknown, how?: How) => put({ [key]: value } as Values, how);

/** Takes back the last change, or that one. */
export async function undo(which = past.peek().at(-1)) {
  if (!which) return;
  past.value = past.value.filter((p) => p !== which);
  await save(which).catch(sorry);
}
export async function reset(keys: string[], words: string) {
  const before = Object.fromEntries(keys.filter((key) => kept.peek()[key] !== undefined).map((key) => [key, kept.peek()[key]!]));
  try {
    await call("settings", { cmd: "reset", keys });
  } catch (error) {
    return sorry(error);
  }
  past.value = [...past.value, before].slice(-50);
  toast({ text: words, icon: "reset", name: "setting", action: { label: "Undo", run: () => void undo(before) } });
}

let waiting: ReturnType<typeof setTimeout>;
/** Shows settings on the whole window without keeping them; `null` puts back what was chosen. */
export function attempt(values: Values | null, wait = 0) {
  clearTimeout(waiting);
  if (!wait) return void (trial.value = values);
  waiting = setTimeout(() => void (trial.value = values), wait);
}
/** Keeps them. The trial ends only when the program has answered, so the window doesn't flicker back in between. */
export async function keep(values: Values, how: How = { undo: true }) {
  clearTimeout(waiting);
  trial.value = { ...trial.value, ...values };
  const done = await put(values, how);
  if (trial.value && Object.keys(values).every((key) => same(trial.value?.[key], values[key]))) trial.value = null;
  return done;
}
