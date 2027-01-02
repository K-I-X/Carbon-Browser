// The stand-in's settings: the program's own list (lists.json, see vanta-core/examples/stand_in.rs), kept until the page is reloaded.
import type { Def } from "../api/gen/Def";
import { answer, tell } from "./link";
// First, because it answers for the settings too until this does.
import "./window";
import { world } from "./world";
import lists from "./lists.json";

export const defs = lists.settings as unknown as Def[];
const values = lists.values as unknown as Record<string, unknown>;
world.settings = { ...values, ...world.settings } as typeof world.settings;

const fits = ({ kind, title }: Def, value: unknown): string | undefined => {
  if (kind.type === "toggle" && typeof value !== "boolean") return `${title}: this is either on or off.`;
  if (kind.type === "choice" && !kind.options.some((o) => o.value === value)) return `${title}: pick one of the choices.`;
  if (kind.type === "number" && !(typeof value === "number" && value >= kind.min && value <= kind.max)) return `${title}: pick a number from ${kind.min} to ${kind.max} ${kind.unit}.`;
  if (kind.type === "color" && !/^#[0-9a-f]{6}$/i.test(String(value))) return `${title}: a colour looks like #c0c4cc.`;
  if (kind.type === "engines") {
    const wrong = (value as { name: string; url: string }[]).find((e) => !/^https?:\/\/[^/]+\/.*%s|^https?:\/\/.*%s/.test(e.url));
    return wrong && `The address of “${wrong.name}” has to be a website's, with %s where the words go.`;
  }
  return;
};
export function change(to: Record<string, unknown>) {
  Object.assign(world.settings, to);
  tell("settings.changed", to);
}
answer("settings", (c) => {
  if (c.cmd === "list") return defs;
  // There is no Windows here to ask, so the person always changes their mind.
  if (c.cmd === "pickFolder" || c.cmd === "pickWallpaper") return null;
  if (c.cmd === "reset") return change(Object.fromEntries(c.keys.map((key) => [key, values[key]]))), null;
  if (c.cmd === "setKey") {
    const who = (world.settings["search.keys"] as string[]).filter((id) => id !== c.service);
    return change({ "search.keys": c.key ? [...who, c.service] : who }), null;
  }
  const def = defs.find((d) => d.key === c.key);
  // Settings whose feature is still being built are kept too, as in the program.
  if (!def && !(c.key in values)) throw new Error(`There is no setting called “${c.key}”.`);
  const wrong = def && fits(def, c.value);
  if (wrong) throw new Error(wrong);
  change({ [c.key]: c.value });
  return null;
});
