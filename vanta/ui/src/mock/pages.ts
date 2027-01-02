// The stand-in's web pages: real elements under the interface, placed only from what the layout report says. So a hole in
// the interface, a pane in the wrong place or a preview that isn't reported shows here as it would in the program.
// Each has something that moves and a field to type in: both must survive every change of layout.
import type { LayoutReport } from "../api/gen/LayoutReport";
import type { Pane } from "../api/gen/Pane";
import type { Tab } from "../api/gen/Tab";
import { tell } from "./link";
import { world } from "./world";

const style = document.createElement("style");
style.textContent = `
  #pages { position: fixed; inset: 0; overflow: hidden; z-index: 0; background: ${world.window.backdrop ? "linear-gradient(120deg, #2c4a6e, #7a5a7e 45%, #c88a5a)" : "#000"}; }
  #app { position: relative; z-index: 1; pointer-events: none; }
  #pages > div { position: absolute; left: 0; top: 0; overflow: hidden; transform-origin: 0 0; display: none; }
  #pages .page { position: absolute; left: 0; top: 0; transform-origin: 0 0; background: #fff; color: #16171b; font: 400 17px/27px Georgia, serif; padding: 26px 40px; overflow: hidden; user-select: text; }
  #pages .page header { display: flex; gap: 26px; align-items: center; font: 600 15px/22px "Segoe UI", sans-serif; border-bottom: 1px solid #16171b; padding-bottom: 20px; }
  #pages .page header b { font-size: 20px; margin-right: auto; }
  #pages .page h1 { font: 700 54px/1.05 "Segoe UI", sans-serif; letter-spacing: -0.02em; margin: 40px 0 22px; max-width: 11em; }
  #pages .page p { max-width: 34em; margin: 0 0 14px; }
  #pages .page .sky { position: absolute; right: 40px; top: 110px; width: 44%; height: 430px; background: var(--c); overflow: hidden; }
  #pages .page i { position: absolute; width: 90px; height: 90px; border-radius: 50%; background: #fff; opacity: .85; animation: mock-go 5s infinite alternate ease-in-out; }
  @keyframes mock-go { from { transform: translate(20px, 30px); } to { transform: translate(380px, 300px); } }
  #pages .page input { font: inherit; border: 1px solid #999; padding: 4px 10px; width: 15em; user-select: text; }
  #pages .asleep .page { filter: grayscale(.85) brightness(.72); }
`;
const all = document.createElement("div");
all.id = "pages";
document.head.append(style);
document.body.prepend(all);

interface Shown {
  box: HTMLElement;
  page: HTMLElement;
  /** Counts how often it was made: a page that is made twice was reloaded. */
  size: [number, number];
}
const pages = new Map<string, Shown>();
let born = 0;
function make(tab: Tab): Shown {
  const box = document.createElement("div"), page = document.createElement("div");
  box.dataset.tab = tab.id;
  page.className = "page";
  page.dataset.born = `${++born}`;
  const hue = [...tab.id].reduce((n, c) => n + c.charCodeAt(0) * 37, 0) % 360;
  page.style.setProperty("--c", `hsl(${hue} 38% 22%)`);
  page.innerHTML = "<header><b></b><span>Archive</span><span>Letters</span></header><div class=sky><i></i></div><h1></h1><p><input placeholder='Typed text stays'></p>" + "<p>The patch sits just above the handle of the Plough, and it was chosen for being dull. No bright stars, no known radio sources, nothing that would spoil a long exposure.</p>".repeat(6);
  page.querySelector("b")!.textContent = tab.url.replace(/^\w+:\/\/([^/]*).*/, "$1");
  page.querySelector("h1")!.textContent = tab.title;
  box.append(page);
  box.addEventListener("pointerdown", () => world.tabs.active !== tab.id && ((world.tabs.active = tab.id), tell("tabs.state", world.tabs)));
  all.append(box);
  const made: Shown = { box, page, size: [1180, 840] };
  pages.set(tab.id, made);
  return made;
}

export function lay(report: LayoutReport) {
  (globalThis as { report?: LayoutReport }).report = report;
  const left = new Set(pages.keys());
  const put = ({ tab: id, rect, radius, opacity }: Pane, z: number, small: boolean) => {
    const tab = world.tabs.tabs.find((t) => t.id === id);
    if (!tab || tab.trouble === "crashed" || (small && tab.life !== "awake")) return;
    const { box, page, size } = pages.get(id) ?? make(tab);
    left.delete(id);
    if (!small) size.splice(0, 2, rect.w, rect.h);
    Object.assign(box.style, { display: "block", transform: `translate(${rect.x}px, ${rect.y}px)`, width: `${rect.w}px`, height: `${rect.h}px`, borderRadius: `${radius}px`, opacity: `${opacity}`, zIndex: `${z}` });
    box.className = tab.life;
    Object.assign(page.style, { width: `${size[0]}px`, height: `${size[1]}px`, transform: small ? `scale(${Math.max(rect.w / size[0], rect.h / size[1])})` : "" });
  };
  report.panes.forEach((p) => put(p, 1, false));
  report.previews?.forEach((p, i) => put(p, 2 + i, true));
  for (const id of left) pages.get(id)!.box.style.display = "none";
  for (const id of left) if (!world.tabs.tabs.some((t) => t.id === id)) pages.get(id)!.box.remove(), pages.delete(id);
}
