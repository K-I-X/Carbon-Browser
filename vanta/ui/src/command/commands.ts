// The one list of everything VANTA can do by name. Shortcuts, menus, Ctrl+K and the toolbar all read it. The program knows
// the titles and shortcuts (`keys` messages); here is how each is done, and each feature adds its own with `addCommands`.
import { computed, signal } from "@preact/signals";
import type { FunctionComponent } from "preact";
import type { Command as Known } from "../api/gen/Command";
import type { KeysCmd } from "../api/gen/KeysCmd";
import { call, on } from "../bridge";
import type { IconName } from "../icons/icons";
import { tell } from "../controls/say";
import type { Item } from "../controls/menu";
import { boot } from "../state/store";
import type { Entry } from "./sources";

declare module "../bridge" {
  interface Areas {
    keys: KeysCmd;
  }
}

/** What a command still needs to know before it can be done: Ctrl+K asks for it. */
export interface Ask {
  title: string;
  /** What stands in the field at first, selected. */
  text?: string;
  hint?: string;
  /** What can be picked for what is typed. Called at every letter. */
  items(text: string): Entry[];
}
export interface Command {
  id: string;
  title: string;
  /** The heading it stands under in the list of shortcuts. */
  group: string;
  keys: string[];
  icon?: IconName;
  /** More words that should find it. */
  words?: string;
  /** It is a switch, and this is what it is now. */
  on?: () => boolean;
  /** It can't be done now. */
  off?: () => boolean;
  /** `about` is what it is done to, a tab's id say. Without it, to what is in front. */
  run?: (about?: string) => unknown;
  ask?: (about?: string) => Ask;
  /** For the toolbar, when an icon isn't enough: a download's progress. */
  button?: FunctionComponent;
  /** Not worth a line in Ctrl+K: `Go to tab 3`. */
  quiet?: boolean;
}
/** Title, group and shortcuts can be left out for a command the program knows. */
export type NewCommand = Pick<Command, "id"> & Partial<Omit<Command, "id" | "keys">>;

const known = signal<Known[]>([]);
const added = signal<NewCommand[]>([]);

export function addCommands(list: readonly NewCommand[]) {
  const ids = new Set(list.map((c) => c.id));
  added.value = [...added.value.filter((c) => !ids.has(c.id)), ...list];
}
/** All that can be done, in the program's order. */
export const commands = computed((): Command[] => {
  const order = new Map(known.value.map((k, i) => [k.id, i]));
  return added.value
    .map((c) => ({ title: c.id, group: "VANTA", ...known.value[order.get(c.id) ?? -1], ...c, keys: known.value[order.get(c.id) ?? -1]?.keys ?? [] }))
    .sort((a, b) => (order.get(a.id) ?? 999) - (order.get(b.id) ?? 999));
});
const byId = computed(() => new Map(commands.value.map((c) => [c.id, c])));
export const command = (id: string) => byId.value.get(id);

/** Set by the palette, which would otherwise have to be loaded for every menu. */
export const asker: { show?: (ask: Ask) => void } = {};
/** Does it. Nothing happens when it can't be done now, or when this VANTA doesn't know it. */
export function run(id: string, about?: string) {
  const c = command(id);
  if (!c || c.off?.()) return;
  if (c.ask) return asker.show?.(c.ask(about));
  const done = c.run?.(about);
  if (done instanceof Promise) tell(done);
}
/** A menu's line for it. `false` when there is no such command, so the line is left out. */
export function line(id: string, about?: string): Item | false {
  const c = command(id);
  return !!c && { label: c.title + (c.ask ? "…" : ""), icon: c.icon, keys: c.keys[0], off: c.off?.(), on: c.on?.(), run: () => run(id, about) };
}

const load = () => call<Known[], "keys">("keys", { cmd: "list" }).then((list) => void (known.value = list), (error: unknown) => console.error(error));
/** Every command that something does, with its title and shortcuts. One that this VANTA's engine can't do isn't here. */
export const shortcuts = computed(() => known.value.filter((k) => byId.value.has(k.id)));
let asked = false;
boot.subscribe((now) => {
  if (!now || asked) return;
  asked = true;
  void load();
});
on<Record<string, unknown>>("settings.changed", (changed) => void ("keyboard.shortcuts" in changed && load()));
on<string>("command", (id) => run(id));
