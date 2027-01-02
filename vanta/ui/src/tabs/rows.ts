// What stands in the list of tabs, and where something put down in it goes. Only arithmetic, so it is tested without a window.
import type { Folder } from "../api/gen/Folder";
import type { Split } from "../api/gen/Split";
import type { Tab } from "../api/gen/Tab";
import type { TabsState } from "../api/gen/TabsState";

interface Any {
  /** The tab's, folder's or split's own id. */
  id: string;
  depth: number;
  /** The folders it is in, outermost first. */
  path: Folder[];
}
export type TabRow = Any & { kind: "tab"; tabs: [Tab] };
export type SplitRow = Any & { kind: "split"; tabs: Tab[]; split: Split };
/** `tabs`: every tab in it, however deep. */
export type FolderRow = Any & { kind: "folder"; tabs: Tab[]; folder: Folder };
export type Row = TabRow | SplitRow | FolderRow;

const here = (state: TabsState, space: string) => state.tabs.filter((t) => t.space === space && t.snoozedUntil === null);
export const pinsOf = (state: TabsState, space: string): Row[] => group(here(state, space).filter((t) => t.pinned), state, null, 0, [], "open");

/** Every row of a Space without its pinned tabs. `all`: inside closed folders too. */
export const rowsOf = (state: TabsState, space: string, all: "open" | "all" = "open"): Row[] =>
  group(here(state, space).filter((t) => !t.pinned), state, null, 0, [], all, space);

function group(tabs: Tab[], state: TabsState, parent: string | null, depth: number, path: Folder[], all: "open" | "all", space?: string): Row[] {
  const rows: Row[] = [], folders = new Map(state.folders.map((f) => [f.id, f])), done = new Set<string>();
  /** The folder right under `parent` that this tab is in, at any depth. */
  const under = (id: string | null): Folder | undefined => {
    const seen = new Set<string>();
    for (let f = id ? folders.get(id) : undefined; f && !seen.has(f.id); f = f.parent ? folders.get(f.parent) : undefined) {
      if (f.parent === parent) return f;
      seen.add(f.id);
    }
    return;
  };
  const folder = (f: Folder, inside: Tab[]) => {
    rows.push({ id: f.id, kind: "folder", depth, path, folder: f, tabs: inside });
    if (!f.collapsed || all === "all") rows.push(...group(inside, state, f.id, depth + 1, [...path, f], all, space));
  };
  for (const tab of tabs) {
    if (done.has(tab.id)) continue;
    const f = tab.folder === parent ? undefined : under(tab.folder), split = f ? undefined : state.splits.find((s) => s.tabs.includes(tab.id));
    if (f) {
      const inside = tabs.filter((t) => under(t.folder) === f);
      for (const t of inside) done.add(t.id);
      done.add(f.id);
      folder(f, inside);
    } else if (split) {
      const parts = split.tabs.flatMap((id) => tabs.find((t) => t.id === id) ?? []);
      for (const t of parts) done.add(t.id);
      if (parts.length > 1) rows.push({ id: split.id, kind: "split", depth, path, split, tabs: parts });
      else rows.push({ id: tab.id, kind: "tab", depth, path, tabs: [tab] });
    } else rows.push({ id: tab.id, kind: "tab", depth, path, tabs: [tab] });
  }
  // Folders without tabs have no place among the tabs: they stand at the end, in their own order.
  for (const f of state.folders) if (f.space === space && f.parent === parent && !done.has(f.id)) folder(f, []);
  return rows;
}

/** Where a row put down before row `k` goes. `rows` is the list without what is carried. `deep`: how many folders deep the
 * hand points, for the places where several would be right; without it, it stays as far out as it can. */
export function landing(rows: readonly Row[], k: number, deep = 0): { folder: string | null; before: string | null; depth: number } {
  const above = rows[k - 1], below = rows[k];
  const open = above?.kind === "folder" && !above.folder.collapsed;
  const most = !above ? 0 : above.depth + (open ? 1 : 0), least = Math.min(below?.depth ?? 0, most);
  const depth = Math.max(least, Math.min(most, deep));
  const path = !above ? [] : open ? [...above.path, above.folder] : above.path;
  return { folder: path[depth - 1]?.id ?? null, before: rows.slice(k).find((r) => r.tabs.length)?.tabs[0]!.id ?? null, depth };
}

/** The rows from one to the other, for Shift and a click. */
export function between(order: readonly string[], from: string | null, to: string): string[] {
  const b = order.indexOf(to), a = from === null ? b : order.indexOf(from);
  return a < 0 || b < 0 ? [to] : order.slice(Math.min(a, b), Math.max(a, b) + 1);
}
