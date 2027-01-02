// The Browser Tools. Each is a command, so menus, shortcuts, Ctrl+K and both bars have it by itself. What each is, where it
// is reached and how far it is: docs/TOOLS.md.
import { effect } from "@preact/signals";
import { bookmarks } from "../address";
import { call } from "../bridge";
import { addCommands, type NewCommand } from "../command/commands";
import { toast } from "../controls";
import { addPage } from "../pages/own";
import { activeTab, isOwnPage, tabs, win } from "../state/store";
import { addToMenu } from "../window/commands";
import { barShown } from "./BookmarksBar";
import { BookmarksPage } from "./BookmarksPage";
import { canFind } from "./can";
import { openClear } from "./Clear";
import { canDownload } from "./downloads";
import { DownloadsKey, DownloadsPage } from "./DownloadsPage";
import { find, step } from "./FindBar";
import { HistoryPage } from "./HistoryPage";
import { exportBookmarks, importBookmarks } from "./import";
import { openPage } from "./Library";
import { openTools } from "./Menu";
import "./tools.css";

addPage({ name: "history", title: "History", body: HistoryPage });
addPage({ name: "bookmarks", title: "Bookmarks", body: BookmarksPage });

/** The pages of this Space that can be kept, each once. */
const keepable = () => [...new Map(tabs.value.tabs.filter((t) => t.space === tabs.value.space && /^https?:/.test(t.url)).map((t) => [t.url, t])).values()];
async function keepAll() {
  const list = keepable(), title = `Tabs of ${new Intl.DateTimeFormat("en-GB", { day: "numeric", month: "long" }).format(new Date())}`;
  const folder = await call<{ id: string }, "bookmarks">("bookmarks", { cmd: "save", bookmark: { id: "", parent: "other", title, url: null, icon: null, tags: [], space: null, added: 0 } });
  for (const t of list) await call("bookmarks", { cmd: "save", bookmark: { id: "", parent: folder.id, title: t.name ?? (t.title || t.url), url: t.url, icon: t.icon, tags: [], space: null, added: 0 } });
  toast({ text: `${list.length} pages kept`, note: title, icon: "bookmark", action: { label: "Show them", run: () => void openPage("bookmarks") } });
}
const noPage = () => !activeTab.value || isOwnPage(activeTab.value.url);

addCommands([
  { id: "tools.open", title: "Browser Tools", group: "VANTA", icon: "more", quiet: true, run: openTools },
  { id: "history.open", icon: "history", words: "visited pages past", run: () => openPage("history") },
  { id: "history.clear", icon: "trash", words: "delete cookies cache passwords privacy", run: openClear },
  { id: "bookmarks.open", icon: "bookmark", words: "favourites favorites manager folders", run: () => openPage("bookmarks") },
  { id: "bookmarks.addAll", icon: "folderAdd", words: "favourites keep save", off: () => !!win.value?.ghost || !keepable().length, run: keepAll },
  { id: "bookmarks.bar", icon: "tabsTop", words: "favourites toolbar show hide", on: () => barShown.value, run: () => barShown.set(!barShown.value) },
  { id: "bookmarks.import", title: "Bring in bookmarks from a file", group: "Library", icon: "upload", words: "import html chrome firefox edge favourites", run: importBookmarks },
  { id: "bookmarks.export", title: "Write all bookmarks to a file", group: "Library", icon: "download", words: "export html backup save", off: () => !bookmarks.value.some((b) => b.url), run: exportBookmarks },
]);
addToMenu("library", "history.open", "bookmarks.open");

// What needs the program appears when the program says that it can.
const when = (is: () => boolean, then: () => void) => {
  let done = false;
  effect(() => void (!done && is() && ((done = true), queueMicrotask(then))));
};
when(() => canDownload.value, () => {
  addPage({ name: "downloads", title: "Downloads", body: DownloadsPage });
  addCommands([{ id: "downloads.open", icon: "download", words: "files saved", button: DownloadsKey, run: () => openPage("downloads") } satisfies NewCommand]);
  addToMenu("library", "downloads.open");
});
when(() => canFind.value, () => addCommands([
  { id: "page.find", icon: "find", words: "search text words", off: () => !activeTab.value, run: find },
  { id: "page.findNext", icon: "down", off: noPage, run: () => step("next") },
  { id: "page.findPrevious", icon: "up", off: noPage, run: () => step("previous") },
]));

export { BookmarksBar } from "./BookmarksBar";
export { LiveDownloads } from "./DownloadsPage";
export { FindBar } from "./FindBar";
export { ToolsKey } from "./Menu";
