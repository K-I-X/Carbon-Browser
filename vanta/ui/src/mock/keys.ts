// The stand-in's shortcuts. It also hears them, as the program would, and does the few that don't need the interface.
import type { Command } from "../api/gen/Command";
import { pressed } from "../controls/words";
import { answer, tell } from "./link";
import { world } from "./world";
import lists from "./lists.json";
import { change } from "./settings";

const KEY = "keyboard.shortcuts";
const own = () => (world.settings[KEY] ?? {}) as Record<string, string[]>;
const list = (): Command[] => {
  const taken = new Set(Object.values(own()).flat());
  return (lists.commands as Command[]).map((c) => (own()[c.id] ? { ...c, keys: own()[c.id]!, changed: true } : { ...c, keys: c.keys.filter((k) => !taken.has(k)) }));
};
answer("keys", (c) => {
  if (c.cmd === "list") return list();
  if (c.cmd === "reset") {
    const { [c.command ?? ""]: _, ...rest } = own();
    return change({ [KEY]: c.command ? rest : {} }), null;
  }
  // Here the keys come by themselves, and what only Windows can do is left to the real program.
  if (c.cmd === "record" || c.cmd === "run") return null;
  if (c.cmd !== "set") throw new Error(`The stand-in can't do "${(c as { cmd: string }).cmd}".`);
  const has = list().find((other) => other.id !== c.command && other.keys.some((k) => c.keys.includes(k)));
  if (has && !c.take) throw new Error(`${c.keys.at(-1)} is already for “${has.title}”.`);
  const next = { ...own(), [c.command]: c.keys };
  if (has) next[has.id] = has.keys.filter((k) => !c.keys.includes(k));
  change({ [KEY]: next });
  return null;
});

const PROGRAM = /^(tabs\.(new|close|reopen|duplicate|pin|mute)|window\..*|page\..*)$/;
addEventListener("keydown", (e) => {
  if (e.target instanceof HTMLElement && e.target.matches(".v-shortcut[data-on]")) return;
  const shortcut = pressed(e), command = shortcut && list().find((c) => c.keys.includes(shortcut));
  // In the program these are done before the interface hears of them; here the interface does them itself.
  if (!command || command.id.startsWith("page.find") || (PROGRAM.test(command.id) && /page\.(print|save|source|openFile|devtools)/.test(command.id))) return;
  e.preventDefault();
  e.stopPropagation();
  tell("command", command.id);
}, true);
