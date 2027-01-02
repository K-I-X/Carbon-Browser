// Where Ctrl+K finds things. A feature adds a source: its name stands in the left column, and its entries are searched here,
// with the same rules for all. What only the program can find (addresses) comes through `address/find`.
import { signal } from "@preact/signals";
import type { IconName } from "../icons/icons";
import type { Ask } from "./commands";
import { marks, query, ready, score, type Query, type Ready } from "./fuzzy.ts";

export interface Entry {
  /** Unique in the whole list, like `tab:t12`. */
  id: string;
  title: string;
  /** Quiet words after the title: an address, what it does. */
  note?: string;
  /** More words that find it, never shown. */
  words?: string;
  icon?: IconName;
  /** A site's own icon. */
  site?: string | null;
  color?: string;
  keys?: string;
  /** A switch or a choice, and whether it is this one now. */
  on?: boolean;
  /** An answer, in large figures. */
  large?: boolean;
  /** When it was last used, where that is known. */
  last?: number;
  /** What Enter does, for the foot: `switch to tab`. */
  verb?: string;
  /** Without closing the palette: a switch. */
  stays?: boolean;
  /** Says what is still needed, instead of `run`. */
  ask?: () => Ask;
  run?: () => unknown;
  /** What else can be done with it. Ctrl+Enter is the second action; a third has a key of its own. */
  more?: { keys: string; label: string; stays?: boolean; run: () => unknown }[];
  /** Shows it on the whole window while it is lit, and takes it back. */
  show?: (on: boolean) => void;
  /** Is used again under this name: commands, settings and Spaces, nothing else. */
  learn?: string;
}
export interface Source {
  id: string;
  /** The word in the left column. */
  name: string;
  /** Typed first, it searches only here: `>`, `@`. */
  sign?: string;
  /** How many at most while everything is searched. */
  most?: number;
  entries(): readonly Entry[];
  /** What is shown before anything is typed. Nothing, when it is left out. */
  first?(): readonly Entry[];
}

const sources = signal<Source[]>([]);
export const addSource = (source: Source) => void (sources.value = [...sources.value.filter((s) => s.id !== source.id), source]);
export const allSources = () => sources.value;

/** The same text is only got ready once, however often its entry is made again. */
const kept = new Map<string, Ready>();
function readyOf(entry: Entry) {
  const text = `${entry.title}\n${entry.note ?? ""}\n${entry.words ?? ""}`;
  let made = kept.get(text);
  if (!made) {
    if (kept.size > 30_000) kept.clear();
    kept.set(text, (made = ready(entry.title, entry.note ?? "", entry.words ?? "")));
  }
  return made;
}

export interface Hit {
  entry: Entry;
  score: number;
  marks: [number, number][];
}
export interface Group {
  id: string;
  name: string;
  hits: Hit[];
  /** More fit than are shown. */
  rest: number;
}
/** How much newer use weighs: 180 for a minute ago, 0 after about a month. */
const recent = (last: number | undefined, now: number) => (last ? Math.max(0, 180 - 17 * Math.log2(1 + (now - last) / 60_000)) : 0);

/** A far-fetched match (a typing mistake, letters from the middle) only when there is no better one. */
const near = <T>(all: T[], best: number, score: (one: T) => number) => (best > 1200 ? all.filter((one) => score(one) > 900) : all);

export function rank(entries: readonly Entry[], asked: Query, worth: (id: string) => number, now: number, most: number): { hits: Hit[]; rest: number } {
  const found: Hit[] = [];
  for (const entry of entries) {
    const fits = score(asked, readyOf(entry));
    if (fits) found.push({ entry, score: fits + recent(entry.last, now) + (entry.learn ? worth(entry.learn) : 0), marks: [] });
  }
  found.sort((a, b) => b.score - a.score);
  const good = near(found, found[0]?.score ?? 0, (h) => h.score), hits = good.slice(0, most);
  for (const hit of hits) hit.marks = marks(asked, readyOf(hit.entry));
  return { hits, rest: good.length - hits.length };
}

const plain = (entry: Entry): Hit => ({ entry, score: 0, marks: [] });
/** Everything that fits, the best group first. `only` is one source's id. */
export function search(text: string, only: string | null, worth: (id: string) => number, now: number): Group[] {
  const asked = query(text), groups: (Group & { best: number })[] = [];
  for (const { id, name, most = 5, entries, first } of sources.value) {
    if (only && id !== only) continue;
    if (!asked.words.length) {
      const all = (only ? entries() : (first?.() ?? [])) as readonly Entry[];
      const weight = (e: Entry) => e.last ?? (e.learn ? worth(e.learn) : 0);
      const hits = (only ? all.toSorted((a, b) => weight(b) - weight(a)) : all).slice(0, 300).map(plain);
      if (hits.length) groups.push({ id, name, hits, rest: all.length - hits.length, best: 0 });
      continue;
    }
    const { hits, rest } = rank(entries(), asked, worth, now, only ? 300 : most);
    if (hits.length) groups.push({ id, name, hits, rest, best: hits[0]!.score });
  }
  groups.sort((a, b) => b.best - a.best);
  return near(groups, groups[0]?.best ?? 0, (g) => g.best);
}
