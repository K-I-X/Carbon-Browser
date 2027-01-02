// The keyboard in a list of tabs: one stop for the Tab key, then the arrows.
import { tabs } from "../state/store";
import * as act from "./act";

const rowsIn = (list: HTMLElement) => [...list.querySelectorAll<HTMLElement>(".t-row, .t-pic")].filter((r) => !r.dataset.leaving);
/** For the element that holds every row. They stand under each other, beside each other, or so many in each line. */
export function keyDown(e: KeyboardEvent, way: "down" | "along" | number) {
  const upright = way === "down", line = typeof way === "number" ? way : 0;
  const row = (e.target as Element).closest<HTMLElement>(".t-row, .t-pic"), list = e.currentTarget as HTMLElement;
  if (!row || e.target !== row || e.altKey) return;
  const rows = rowsIn(list), at = rows.indexOf(row), folder = row.dataset.folder ? act.folderOf(row.dataset.folder) : undefined, tab = row.dataset.tab;
  const go = (to: HTMLElement | undefined) => {
    if (!to) return;
    to.focus({ preventScroll: true });
    to.scrollIntoView({ block: "nearest", inline: "nearest" });
    if (e.shiftKey && to.dataset.tab) act.pick([tab, to.dataset.tab].filter((id) => id !== undefined));
  };
  const step = { ArrowDown: upright ? 1 : line, ArrowUp: upright ? -1 : -line, ArrowRight: !upright || row.dataset.pin ? 1 : 0, ArrowLeft: !upright || row.dataset.pin ? -1 : 0 }[e.key];
  if (e.ctrlKey && e.key !== " ") return;
  if (step) go(rows[at + step]);
  else if (e.key === "Home") go(rows[0]);
  else if (e.key === "End") go(rows.at(-1));
  else if (folder && ((e.key === "ArrowRight" && folder.collapsed) || (e.key === "ArrowLeft" && !folder.collapsed))) act.fold(folder);
  else if (e.key === "ArrowRight" && folder) go(rows[at + 1]);
  else if (e.key === "ArrowLeft") go(rows.slice(0, at).findLast((r) => r.ariaLevel! < row.ariaLevel!));
  else if (e.key === " " && e.ctrlKey && tab) act.pick([tab], !act.picked.value.has(tab));
  else if (e.key === "Enter" || e.key === " ") folder ? act.fold(folder) : tab && act.activate(tab);
  else if (e.key === "F2") act.renaming.value = folder?.id ?? tab ?? null;
  else if (e.key === "Delete" && tab) {
    // The keyboard goes on with the next one.
    const next = rows[at + 1] ?? rows[at - 1];
    next?.focus({ preventScroll: true });
    act.close(row.dataset.tabs!.split(" ").flatMap((id) => act.meant(id)));
  } else if (e.key === "Escape" && act.picked.value.size) act.pickNone();
  else return;
  e.preventDefault();
  e.stopPropagation();
}
/** Which row Tab stops at: the one with the tab in front. */
export const stopAt = (ids: readonly (readonly string[])[]) => Math.max(0, ids.findIndex((i) => i.includes(tabs.value.active ?? "")));
