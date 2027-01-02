// The file every browser reads and writes bookmarks as, "NETSCAPE-Bookmark-file-1". It comes from anywhere, so it is read
// letter by letter and never as a page: only names, folders and web addresses are taken out of it.
import type { Bookmark } from "../api/gen/Bookmark";

export interface Entry {
  title: string;
  /** Missing for a folder. */
  url?: string;
  /** What is in the folder. */
  inside?: Entry[];
}
export interface Found {
  entries: Entry[];
  bookmarks: number;
  folders: number;
  /** Addresses that aren't of the web: scripts, files, settings of another browser. */
  left: number;
}
/** More than this is no person's list. */
export const MOST = { letters: 20_000_000, bookmarks: 20_000, title: 500, url: 8_000, deep: 20 };

const NAMED: Record<string, string> = { amp: "&", lt: "<", gt: ">", quot: '"', apos: "'", nbsp: " " };
const plain = (text: string) =>
  text.replace(/<[^<>]*>/g, "").replace(/&(?:#(\d{1,7})|#x([\da-f]{1,6})|([a-z]{2,4}));/gi, (all, ten, hex, name) => {
    const code = ten ? Number(ten) : hex ? parseInt(hex, 16) : 0;
    return name ? (NAMED[name.toLowerCase()] ?? all) : code > 0 && code <= 0x10ffff && (code < 0xd800 || code > 0xdfff) ? String.fromCodePoint(code) : "";
  });
const titleOf = (text: string) => plain(text).replace(/[\p{Cc}\u202a-\u202e\u2066-\u2069]+/gu, " ").replace(/\s+/g, " ").trim().slice(0, MOST.title);

/** Only http and https, written the way the engine would. */
export function webAddress(text: string): string | undefined {
  try {
    const url = new URL(text.trim());
    return /^https?:$/.test(url.protocol) && url.href.length <= MOST.url ? url.href : undefined;
  } catch {
    return undefined;
  }
}

/** One walk from the start to the end, whatever the file holds. Nothing when it is no such file. */
export function read(file: string): Found | null {
  if (!/<dl[\s>]/i.test(file.slice(0, 200_000)) || file.length > MOST.letters) return null;
  const found: Found = { entries: [], bookmarks: 0, folders: 0, left: 0 }, lower = file.toLowerCase();
  // The lists that are open, and the folder whose list begins next.
  const open: Entry[][] = [found.entries];
  let next: Entry | undefined, deeper = 0;
  for (let at = 0; (at = file.indexOf("<", at)) >= 0; ) {
    const tag = /^<(\/?)(dl|h3|a)(?=[\s>])/.exec(lower.slice(at, at + 5))?.slice(1);
    if (!tag) {
      at++;
      continue;
    }
    const [end, name] = tag as [string, string], attributes: Record<string, string> = {};
    at += 1 + end.length + name.length;
    // Its attributes, up to the `>` that isn't inside one.
    for (;;) {
      while (/[\s/]/.test(file[at] ?? "")) at++;
      if (at >= file.length || file[at] === ">") break;
      const from = at;
      while (at < file.length && !/[\s=>]/.test(file[at]!)) at++;
      const key = lower.slice(from, at);
      if (file[at] !== "=") {
        if (at === from) at++;
        continue;
      }
      const mark = file[++at], quoted = mark === '"' || mark === "'", start = quoted ? at + 1 : at;
      if (quoted) at = file.indexOf(mark!, start);
      else while (at < file.length && !/[\s>]/.test(file[at]!)) at++;
      if (at < 0) at = file.length;
      attributes[key] = file.slice(start, at);
      if (quoted) at++;
    }
    at++;
    if (name === "dl") {
      if (end) deeper ? deeper-- : open.length > 1 && open.pop();
      else if (next && open.length <= MOST.deep) open.push((next.inside = [])), (next = undefined);
      // The list around everything, or one that is too deep: its entries stay with what is around it.
      else if (open.length > 1 || found.entries.length) deeper++;
      continue;
    }
    if (end) continue;
    const close = lower.indexOf(`</${name}`, at), title = titleOf(file.slice(at, close < 0 ? at + MOST.title : Math.min(close, at + 20 * MOST.title)));
    if (close >= 0) at = close;
    if (name === "h3") {
      open.at(-1)!.push((next = { title: title || "Folder", inside: [] }));
      found.folders++;
    } else {
      const url = webAddress(plain(attributes.href ?? ""));
      if (!url || found.bookmarks >= MOST.bookmarks) found.left++;
      else open.at(-1)!.push({ title: title || url, url }), found.bookmarks++;
    }
  }
  return found;
}

const escaped = (text: string) => text.replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]!);
/** The same file, from what the person has. */
export function write(all: readonly Bookmark[]): string {
  const list = (parent: string | null, pad: string): string => all.filter((b) => b.parent === parent).map((b) => {
    const added = Math.round(b.added / 1000);
    return b.url !== null ? `${pad}<DT><A HREF="${escaped(b.url)}" ADD_DATE="${added}">${escaped(b.title)}</A>\n`
      : `${pad}<DT><H3 ADD_DATE="${added}"${b.id === "bar" ? ' PERSONAL_TOOLBAR_FOLDER="true"' : ""}>${escaped(b.title)}</H3>\n${pad}<DL><p>\n${list(b.id, `${pad}    `)}${pad}</DL><p>\n`;
  }).join("");
  return `<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<META HTTP-EQUIV="Content-Type" CONTENT="text/html; charset=UTF-8">\n<TITLE>Bookmarks</TITLE>\n<H1>Bookmarks</H1>\n<DL><p>\n${list(null, "    ")}</DL><p>\n`;
}
