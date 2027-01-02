// The menu of a web page: what the engine offers there, in VANTA's own look, with VANTA's tools beside it. The program
// asks with `tools.menu` and waits for the answer.
import type { PageMenu } from "../api/gen/PageMenu";
import type { PageMenuEntry } from "../api/gen/PageMenuEntry";
import { call, on } from "../bridge";
import { go } from "../address";
import { line } from "../command/commands";
import { openMenu, type IconName, type Items } from "../controls";
import { win } from "../state/store";
import { openQr } from "./Share";

/** The engine's own names for its entries. One it has that isn't here is shown without an icon. */
const ICONS: Record<string, IconName> = {
  back: "back", forward: "forward", reload: "reload", print: "print", saveAs: "save", cut: "cut", copy: "copy", paste: "paste", undo: "undo", redo: "redo", selectAll: "select", inspectElement: "code",
  copyLinkLocation: "link", saveLinkAs: "save", copyImage: "copy", copyImageLocation: "link", saveImageAs: "save", saveMediaAs: "save", copyVideoFrame: "image", share: "share",
};
const short = (text: string, most = 30) => (text.length > most ? `${text.slice(0, most).trimEnd()}…` : text);

on<PageMenu>("tools.menu", (menu) => {
  let pick: number | null = null;
  const entries = (list: PageMenuEntry[]): Items => list.map((e) => (e.pick === null && !e.entries.length ? "-" : {
    label: e.label, icon: ICONS[e.name], off: !e.enabled, on: e.on ?? undefined, ...(e.entries.length ? { items: entries(e.entries) } : { run: () => void (pick = e.pick) }),
  }));
  const { link } = menu, words = menu.editable ? "" : (menu.selection ?? "").replace(/\s+/g, " ").trim(), web = !!link && /^https?:/.test(link);
  const plain = !link && !menu.image && !words && !menu.editable;
  const items: Items = [
    web && { label: "Open link in a new tab", icon: "tab", run: () => void go(link, "background") },
    web && { label: "Open link in a new window", icon: "window", run: () => void go(link, "window") },
    web && !win.value?.ghost && { label: "Open link in a Ghost window", icon: "ghost", run: () => void call("window", { cmd: "new", ghost: true, url: link }) },
    web && { label: "QR code for this link", icon: "qr", run: () => openQr(link) }, "-",
    !!words && { label: `Search for “${short(words)}”`, icon: "search", run: () => void go(`? ${words.slice(0, 1000)}`, "tab") }, "-",
    // The engine's line for a link says "window" and opens a tab. VANTA's are above.
    ...entries(menu.entries.filter((e) => !(web && e.name === "openLinkInNewWindow"))), "-",
    ...(plain ? [line("page.reader"), line("page.translate"), line("page.picture"), line("page.qr")] : []),
  ];
  // A menu closes before its line runs, so the program hears a moment later, once, and hears what it was.
  const closed = () => queueMicrotask(() => void call("tools", { cmd: "menu", id: menu.id, pick }).catch(() => {}));
  openMenu({ x: menu.x, y: menu.y }, items, "Page", { closed });
});
