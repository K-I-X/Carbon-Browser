// The Browser Tools. Each is a command, so menus, shortcuts, Ctrl+K and both bars have it by itself. What each is, where it
// is reached and how far it is: docs/TOOLS.md.
import { effect } from "@preact/signals";
import { addSitePart, bookmarks } from "../address";
import { call } from "../bridge";
import { openSettings } from "../command";
import { addCommands, type NewCommand } from "../command/commands";
import { toast } from "../controls";
import { addPage } from "../pages/own";
import { sections } from "../settings/sections";
import { activeTab, isOwnPage, tabs, win } from "../state/store";
import { addToMenu } from "../window/commands";
import { barShown } from "./BookmarksBar";
import { BookmarksPage } from "./BookmarksPage";
import { openCalculator } from "./Calculator";
import { can, canFind } from "./can";
import { openClear } from "./Clear";
import { canDownload } from "./downloads";
import { DownloadsKey, DownloadsPage } from "./DownloadsPage";
import { ExtensionsPage } from "./ExtensionsPage";
import { find, step } from "./FindBar";
import { HistoryPage } from "./HistoryPage";
import { exportBookmarks, importBookmarks } from "./import";
import { openPage } from "./Library";
import { openTools } from "./Menu";
import "./pageMenu";
import { hasPermissions, openPermissions, SiteMay } from "./Permissions";
import { openPicture, savePdf } from "./Picture";
import { openPlaying, pictureInPicture } from "./Playing";
import { canSpeak, isReading, isSpeaking, readAloud, toggleReader } from "./Reader";
import { canShare, copyLink, openQr, openTranslate, share } from "./Share";
import { TasksPage } from "./TasksPage";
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
/** A page that somebody else could open too. */
const noSite = () => !/^https?:/.test(activeTab.value?.url ?? "");

addCommands([
  { id: "tools.open", title: "Browser Tools", group: "VANTA", icon: "more", quiet: true, run: openTools },
  { id: "history.open", icon: "history", words: "visited pages past", run: () => openPage("history") },
  { id: "history.clear", icon: "trash", words: "delete cookies cache passwords privacy", run: openClear },
  { id: "bookmarks.open", icon: "bookmark", words: "favourites favorites manager folders", run: () => openPage("bookmarks") },
  { id: "bookmarks.addAll", icon: "folderAdd", words: "favourites keep save", off: () => !!win.value?.ghost || !keepable().length, run: keepAll },
  { id: "bookmarks.bar", icon: "tabsTop", words: "favourites toolbar show hide", on: () => barShown.value, run: () => barShown.set(!barShown.value) },
  { id: "bookmarks.import", title: "Bring in bookmarks from a file", group: "Library", icon: "upload", words: "import html chrome firefox edge favourites", run: importBookmarks },
  { id: "bookmarks.export", title: "Write all bookmarks to a file", group: "Library", icon: "download", words: "export html backup save", off: () => !bookmarks.value.some((b) => b.url), run: exportBookmarks },
  { id: "page.copyLink", icon: "link", words: "address url share", off: noPage, run: copyLink },
  { id: "page.qr", icon: "qr", words: "phone code share", off: noSite, run: () => openQr() },
  { id: "page.translate", icon: "language", words: "language arabic english google", off: noSite, run: openTranslate },
  { id: "page.media", icon: "music", words: "media sound video film controls player", run: openPlaying },
  { id: "tools.calculator", icon: "calculator", words: "sum units convert maths", run: openCalculator },
  { id: "accessibility.open", icon: "accessibility", words: "text size contrast movement screen reader", run: () => openSettings("accessibility") },
  ...(canShare ? [{ id: "page.share", icon: "share", words: "send windows mail nearby", off: noSite, run: share } satisfies NewCommand] : []),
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

when(() => can("pdf"), () => addCommands([{ id: "page.pdf", icon: "page", words: "print file", off: noPage, run: savePdf }]));
when(() => can("picture"), () => addCommands([{ id: "page.picture", icon: "camera", words: "screenshot capture image", off: noPage, run: openPicture }]));
when(() => can("article"), () => addCommands([{ id: "page.reader", icon: "reader", words: "read article text only", on: isReading, off: noPage, run: toggleReader }]));
when(() => can("article") && canSpeak.value, () => addCommands([{ id: "page.readAloud", icon: "sound", words: "speak voice listen", on: isSpeaking, off: noPage, run: readAloud }]));
when(() => can("media"), () => addCommands([{ id: "page.pictureInPicture", icon: "pip", words: "video film float", off: noPage, run: pictureInPicture }]));
when(() => can("permissions"), () => {
  addSitePart(SiteMay);
  addCommands([{ id: "page.permissions", icon: "shield", words: "camera microphone location notifications site settings", off: () => !hasPermissions(activeTab.value), run: openPermissions }]);
});
when(() => can("processes"), () => {
  addPage({ name: "tasks", title: "Task manager", body: TasksPage });
  addCommands([{ id: "tools.tasks", icon: "gauge", words: "memory processor cpu processes kill end", run: () => openPage("tasks") }]);
});
when(() => can("extensions"), () => {
  addPage({ name: "extensions", title: "Extensions", body: ExtensionsPage });
  addCommands([{ id: "extensions.open", icon: "extension", words: "add-ons plugins", run: () => openPage("extensions") }]);
});
when(() => sections.value.some((s) => s.id === "privacy"), () => addCommands([{ id: "passwords.open", icon: "key", words: "autofill sign in forms login", run: () => openSettings("privacy") }]));

export { BookmarksBar } from "./BookmarksBar";
export { LiveDownloads } from "./DownloadsPage";
export { FindBar } from "./FindBar";
export { ToolsKey } from "./Menu";
export { PartOfPage } from "./Picture";
export { Reader } from "./Reader";
