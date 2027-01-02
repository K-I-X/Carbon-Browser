// Searching the settings: by title, by the words of the explanation, and by other words people use for the same thing.
import type { Def } from "../api/gen/Def";
import { marks, query, ready, score, type Ready } from "../command/fuzzy.ts";

const made = new WeakMap<Def, Ready>();
function readyOf(def: Def) {
  let entry = made.get(def);
  if (!entry) {
    const { kind } = def;
    made.set(def, (entry = ready(def.title, `${def.group} ${def.words}`, `${def.description} ${kind.type === "choice" ? kind.options.map((o) => o.label).join(" ") : ""}`)));
  }
  return entry;
}
export interface FoundSetting {
  def: Def;
  marks: [number, number][];
}
export function findSettings(defs: readonly Def[], text: string): FoundSetting[] {
  const asked = query(text);
  if (!asked.words.length) return [];
  const found = defs.map((def) => ({ def, score: score(asked, readyOf(def)) })).filter((f) => f.score > 0).sort((a, b) => b.score - a.score), best = found[0]?.score ?? 0;
  // One typing mistake is forgiven, but not beside something that was meant.
  return found.filter((f) => best < 1000 || f.score >= 650).map(({ def }) => ({ def, marks: marks(asked, readyOf(def)) }));
}
