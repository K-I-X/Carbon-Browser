// Bookmarks out to a file, and in from one that any browser wrote.
import { signal } from "@preact/signals";
import type { Bookmark } from "../api/gen/Bookmark";
import { call } from "../bridge";
import { Answers, ask, Key, openDialog, Progress, tell, toast } from "../controls";
import { type Entry, MOST, read, write } from "./netscape.ts";
import { openPage } from "./Library";
import { count } from "./words";

const all = () => call<Bookmark[], "bookmarks">("bookmarks", { cmd: "all" });
export async function exportBookmarks() {
  const list = await all(), d = new Date(), name = `bookmarks-${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}.html`;
  const url = URL.createObjectURL(new Blob([write(list)], { type: "text/html" }));
  Object.assign(document.createElement("a"), { href: url, download: name }).click();
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

export function importBookmarks() {
  const input = Object.assign(document.createElement("input"), { type: "file", accept: ".html,.htm,text/html" });
  input.addEventListener("change", () => input.files?.[0] && tell(bring(input.files[0])));
  input.click();
}
async function bring(file: File) {
  const found = file.size > MOST.letters ? null : read(await file.text());
  if (!found?.bookmarks) return void toast({ text: "There are no bookmarks in this file.", note: "In the other browser, export the bookmarks as an HTML file.", bad: true, icon: "warning" });
  const name = `Imported, ${new Intl.DateTimeFormat("en-GB", { day: "numeric", month: "long" }).format(new Date())}`;
  const { yes } = await ask({
    title: `Bring in ${count(found.bookmarks, "bookmark")}?`, yes: "Bring them in",
    text: `They come from “${file.name}”${found.folders ? `, with ${count(found.folders, "folder")},` : ""} and go into a new folder, “${name}”, under Other bookmarks.${found.left ? ` ${count(found.left, "entry", "entries")} ${found.left === 1 ? "stays" : "stay"} out: only addresses of websites are taken.` : ""}`,
  });
  if (!yes) return;

  const done = signal(0);
  let stop = false;
  const dialog = openDialog("Bringing in bookmarks", (close) => (
    <>
      <Progress label="Bookmarks brought in" value={done.value / found.bookmarks} /><p class="second">{done.value.toLocaleString("en")} of {found.bookmarks.toLocaleString("en")}</p>
      <Answers><Key look="quiet" onClick={close}>Stop here</Key></Answers>
    </>
  ), { icon: "bookmark", closed: () => void (stop = true) });
  const save = (title: string, parent: string, url: string | null) => call<Bookmark, "bookmarks">("bookmarks", { cmd: "save", bookmark: { id: "", parent, title, url, icon: null, tags: [], space: null, added: 0 } });
  const walk = async (entries: readonly Entry[], parent: string) => {
    for (const { title, url, inside } of entries) {
      if (stop) return;
      const made = await save(title, parent, url ?? null);
      if (url) done.value++;
      else await walk(inside ?? [], made.id);
    }
  };
  const into = await save(name, "other", null);
  try {
    await walk(found.entries, into.id);
  } finally {
    dialog.close();
  }
  toast({ text: `${count(done.value, "bookmark")} brought in`, note: name, icon: "bookmark", action: { label: "Show them", run: () => tell(openPage("bookmarks").then(() => show(into.id))) } });
}
/** The bookmarks page puts itself here, to be sent to a folder. */
export const shown: { go?: (folder: string) => void } = {};
const show = (folder: string) => setTimeout(() => shown.go?.(folder), 50);
