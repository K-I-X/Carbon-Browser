// The page by keyboard. Single letters only work outside of fields, and nothing but these keys ever scrolls the page.
import { openDialog } from "../controls";
import { choose, compare, hideSite, openBeside } from "./do";
import { openResultMenu } from "./Result";
import { at, main, say, side, viewed } from "./state";
import { openWhy } from "./Why";

const links = () => [...document.querySelectorAll<HTMLElement>("[data-result]")];
/** The result the keyboard is on, or was last on. */
const here = () => {
  const block = document.activeElement?.closest<HTMLElement>("[data-block]")?.dataset.block ?? at.value;
  return [...main.value, ...side.value].flatMap((b) => (b.is === "found" ? b.found : b.is === "group" ? b.group.items : [])).find((f) => f.url === block);
};

function step(by: number) {
  const all = links(), block = document.activeElement?.closest("[data-result]") as HTMLElement | null;
  let now = block ? all.indexOf(block) : all.findIndex((l) => l.closest<HTMLElement>("[data-block]")?.dataset.block === at.value);
  // Starting, it takes the first one that can be seen.
  if (now < 0) now = Math.max(0, all.findIndex((l) => l.getBoundingClientRect().bottom > 80)) - (by > 0 ? 1 : 0);
  const next = all[Math.max(0, Math.min(all.length - 1, now + by))];
  next?.focus({ preventScroll: true });
  next?.closest("[data-block]")?.scrollIntoView({ block: "nearest" });
}

export const openKeys = () => openDialog(say.value.keys, () => (
  <dl class="s-keys" tabIndex={0}>{say.value.keyList.map(([keys, what]) => <div key={keys}><dt dir="ltr">{keys.split(" ").filter(Boolean).map((k) => <kbd key={k}>{k}</kbd>)}</dt><dd>{what}</dd></div>)}</dl>
), { width: 420 });

export function startKeys() {
  addEventListener("focusin", (e) => {
    const block = (e.target as Element).closest?.("[data-result]") && (e.target as Element).closest<HTMLElement>("[data-block]");
    if (block) at.value = block.dataset.block!;
  });
  addEventListener("keydown", (e) => {
    const target = e.target as HTMLElement;
    // A menu, a dialog and a field keep their own keys.
    if (e.defaultPrevented || e.ctrlKey || e.altKey || e.metaKey || e.isComposing || target.closest("input, textarea, select, #layers, [role=listbox], [role=slider], .s-map canvas")) return;
    const found = here(), key = e.key.length === 1 ? e.key.toLowerCase() : e.key;
    const arrow = (key === "ArrowDown" || key === "ArrowUp") && !target.closest("[role=radiogroup], [role=combobox], [aria-haspopup]");
    if (key === "j" || (arrow && key === "ArrowDown")) step(1);
    else if (key === "k" || (arrow && key === "ArrowUp")) step(-1);
    else if (key === "/") {
      const field = document.querySelector<HTMLInputElement>("#s-words")!;
      field.focus();
      field.select();
    } else if (e.key === "?") openKeys();
    else if (key === "c" && !viewed.value) compare();
    else if (!found || viewed.value) return;
    else if (key === "x") choose(found);
    else if (key === "b") openBeside(found);
    else if (key === "h") (step(1), hideSite(found.shown.host));
    else if (key === "w") openWhy(found);
    else if (key === "m") openResultMenu(document.querySelector(`[data-block="${CSS.escape(found.url)}"] [data-menu]`) ?? document.activeElement!, found);
    else return;
    e.preventDefault();
  });
}
