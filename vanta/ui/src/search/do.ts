// What one can do with a result: each of these is in its menu, and the everyday ones have a key.
import { batch } from "@preact/signals";
import type { Found } from "../api/gen/Found";
import { call } from "../bridge";
import { tell, toast } from "../controls";
import { chosen, isChosen, main, say } from "./state";
import type { Part } from "./settings";
import { plain } from "./words";

/** The settings come when they are opened, so the results don't wait for them. */
export const openSettings = (part?: Part) => tell(import("./settings").then((m) => m.openSettings(part)));

/** As a click with Ctrl, so the engine does what it does with any link. */
export function openBehind(url: string) {
  const link = document.createElement("a");
  [link.href, link.rel] = [url, "noreferrer"];
  link.dispatchEvent(new MouseEvent("click", { ctrlKey: true, bubbles: true, cancelable: true }));
}
/** Only addresses of websites ever become links; a source can send anything. */
export const safe = (url: string) => (/^https?:\/\//i.test(url) ? url : undefined);

export const openBeside = (found: Found) => tell(call("search", { cmd: "compare", urls: [found.url], keepResults: true }));
export const MOST = 4;
export function choose(found: Found, on = !isChosen(found.url)) {
  if (on && chosen.value.length >= MOST) return void toast({ text: say.value.most, icon: "split", name: "most" });
  chosen.value = on ? [...chosen.value, found] : chosen.value.filter((f) => f.url !== found.url);
}
export const compare = () => {
  if (chosen.value.length < 2) return void toast({ text: say.value.oneMore, icon: "split", name: "most" });
  tell(call("search", { cmd: "compare", urls: chosen.value.map((f) => f.url), keepResults: false }));
};

export const copy = (text: string) => navigator.clipboard.writeText(text).then(() => toast({ text: say.value.copied, icon: "check", name: "copied" }), () => toast({ text: say.value.noCopy, bad: true, icon: "warning" }));

export function bookmark(found: Found, mark = true) {
  tell(call("search", { cmd: "bookmark", url: found.url, title: plain(found.title), mark }).then(() =>
    void toast({ text: mark ? say.value.bookmarked : say.value.unmarked, icon: "bookmark", name: "bookmark", action: mark ? { label: say.value.undo, run: () => bookmark(found, false) } : undefined })));
}

/** Its results go at once, and come back to the very same places. */
export function hideSite(site: string) {
  const before = main.value, held = chosen.value;
  batch(() => {
    main.value = before.flatMap((b) => (b.is === "found" ? (b.found.shown.host === site ? [] : b) : b.is === "group" ? { ...b, group: { ...b.group, items: b.group.items.filter((f) => f.shown.host !== site) } } : b));
    chosen.value = held.filter((f) => f.shown.host !== site);
  });
  const undo = () => {
    batch(() => ([main.value, chosen.value] = [before, held]));
    tell(call("search", { cmd: "hide", domain: site, hide: false }));
  };
  call("search", { cmd: "hide", domain: site, hide: true }).then(
    () => toast({ text: say.value.hidden(site), icon: "eyeOff", name: `site ${site}`, action: { label: say.value.undo, run: undo } }),
    (error: Error) => (batch(() => ([main.value, chosen.value] = [before, held])), toast({ text: error.message, bad: true, icon: "warning" })),
  );
}
export function weigh(site: string, weight: number) {
  call<number, "search">("search", { cmd: "weigh", domain: site, weight }).then((before) => {
    const words = say.value;
    toast({
      text: weight > 0 ? words.raised(site) : weight < 0 ? words.lowered(site) : words.unhidden(site), note: words.fromNow, icon: weight < 0 ? "down" : "up", name: `site ${site}`,
      action: { label: words.undo, run: () => tell(call("search", { cmd: "weigh", domain: site, weight: before ?? 0 })) },
    });
  }, (error: Error) => void toast({ text: error.message, bad: true, icon: "warning" }));
}
