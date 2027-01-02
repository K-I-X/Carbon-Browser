// The pages a person keeps, and the star at the end of the address bar. Whoever shows or arranges them reads `bookmarks`.
import { computed, signal } from "@preact/signals";
import type { Bookmark } from "../api/gen/Bookmark";
import type { BookmarksCmd } from "../api/gen/BookmarksCmd";
import type { Tab } from "../api/gen/Tab";
import { call, on } from "../bridge";
import { addCommands } from "../command/commands";
import { IconKey, tell, toast } from "../controls";
import { activeTab, boot, tabs, win } from "../state/store";
import { addPageAction } from "./Bar";

declare module "../bridge" {
  interface Areas {
    bookmarks: BookmarksCmd;
  }
}

const all = signal<Bookmark[]>([]);
/** Those of this Space and of every Space, in the order of their folders. */
export const bookmarks = computed(() => all.value.filter((b) => !b.space || b.space === tabs.value.space));
const read = () => call<Bookmark[], "bookmarks">("bookmarks", { cmd: "all" }).then((list) => void (all.value = list), (error: unknown) => console.error(error));
let asked = false;
boot.subscribe((now) => {
  if (!now || asked) return;
  asked = true;
  void read();
});
// A file with a thousand bookmarks changes them a thousand times: they are read again at most every 40 ms.
let waiting: ReturnType<typeof setTimeout> | undefined;
on("bookmarks.changed", () => void (waiting ??= setTimeout(() => ((waiting = undefined), void read()), 40)));

const starOf = (tab?: Tab) => bookmarks.value.find((b) => b.url === tab?.url);
/** A website, in a window that may leave something behind. */
const can = (tab?: Tab): tab is Tab => !!tab && /^(https?|file):/.test(tab.url) && !win.value?.ghost;
function star(tab: Tab) {
  const old = starOf(tab);
  return old ? unstar(old) : call("bookmarks", { cmd: "save", bookmark: { id: "", parent: "bar", title: tab.title || tab.url, url: tab.url, icon: tab.icon, tags: [], space: null, added: 0 } });
}
export async function unstar(old: Bookmark) {
  const removed = await call<string, "bookmarks">("bookmarks", { cmd: "remove", ids: [old.id] });
  toast({ text: "Bookmark taken away", note: old.title, icon: "star", name: "star", action: { label: "Undo", run: () => tell(call("bookmarks", { cmd: "putBack", removed })) } });
}
addPageAction({
  id: "star", last: true,
  draw: ({ tab }) => can(tab) ? <IconKey icon="star" size="small" class="a-star" label={starOf(tab) ? "Take the bookmark away" : "Bookmark this page"} pressed={!!starOf(tab)} onClick={() => tell(star(tab))} /> : null,
});
addCommands([{ id: "page.star", title: "Bookmark this page", group: "Page", icon: "star", words: "favourite favorite keep save star", on: () => !!starOf(activeTab.value), off: () => !can(activeTab.value), run: () => star(activeTab.value!) }]);
