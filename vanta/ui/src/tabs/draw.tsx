// The rows of a list as they are drawn: the same for pinned tabs and the rest, at the side and along the top.
import type { Folder } from "../api/gen/Folder";
import { tabs } from "../state/store";
import * as act from "./act";
import type { Row } from "./rows";
import { FolderRow, SplitRow, TabRow, type Where } from "./Tab";

const linesOf = (path: readonly Folder[]) => path.map((f) => act.colourOf(f.color)).join("|");

/** `stop`: the one the Tab key goes to. `more`: what else a row is given. */
export function draw(rows: readonly Row[], where: Where, size: number, stop: number, more: (row: Row) => object = () => ({})) {
  const { active } = tabs.value, picked = act.picked.value, renaming = act.renaming.value;
  return rows.map((row, i) => {
    const common = { where, depth: row.depth, lines: linesOf(row.path), stop: i === stop, size, rename: renaming === row.id, ...more(row) };
    if (row.kind === "folder") return <FolderRow key={row.id} {...common} folder={row.folder} count={row.tabs.length} holds={row.tabs.some((t) => t.id === active)} />;
    if (row.kind === "split") return <SplitRow key={row.id} {...common} split={row.split} tabs={row.tabs.map((t) => t.id).join(" ")} faces={row.tabs.map((t) => `${act.nameOf(t)}${t.icon}${t.customIcon}${t.life}`).join()} active={active} />;
    return <TabRow key={row.id} {...common} tab={row.tabs[0]} on={row.id === active} picked={picked.has(row.id)} />;
  });
}

