// What every field does where one can search or type an address: the address bar, the new tab page and Ctrl+K. The program
// reads and suggests (`address` messages); here is the typing, the completion, and going there.
import { computed, signal } from "@preact/signals";
import type { AddressCmd } from "../api/gen/AddressCmd";
import type { Engine } from "../api/gen/Engine";
import type { Suggestion } from "../api/gen/Suggestion";
import type { Suggestions } from "../api/gen/Suggestions";
import { call, on } from "../bridge";
import { tell, toast } from "../controls/say";
import type { IconName } from "../icons/icons";
import { boot, tabs, win } from "../state/store";

declare module "../bridge" {
  interface Areas {
    address: AddressCmd;
  }
}

/** How much of a completion is still right after more was typed: `git|hub.com`, then h. Null when it isn't any more. */
export function carry(before: { text: string; rest: string }, text: string): string | null {
  const more = text.slice(before.text.length);
  return more && text.startsWith(before.text) && before.rest.toLowerCase().startsWith(more.toLowerCase()) ? before.rest.slice(more.length) : null;
}

const engines = signal<Engine[]>([]);
const readEngines = () => call<Engine[], "address">("address", { cmd: "engines" }).then((list) => void (engines.value = list), (error: unknown) => console.error(error));
let known = false;
boot.subscribe((now) => {
  if (!now || known) return;
  known = true;
  void readEngines();
});
on<Record<string, unknown>>("settings.changed", (changed) => void ("search.engines" in changed && readEngines()));
export const allEngines = computed(() => engines.value);

const FROM: Record<Suggestion["kind"], [string, IconName]> = {
  go: ["Address", "globe"], search: ["Search", "search"], tab: ["Open tab", "tab"], bookmark: ["Bookmark", "bookmark"], history: ["History", "history"], answer: ["Worked out here", "calculator"],
};
/** Where a suggestion comes from, in words, and its icon when the site has none. */
export function from({ kind, url }: Suggestion): { label: string; icon: IconName } {
  const [label, icon] = FROM[kind];
  if (kind !== "search") return { label, icon };
  const engine = engines.value.find((e) => url.startsWith(e.url.split("%s")[0]!));
  return { label: !engine ? label : /search/i.test(engine.name) ? engine.name : `Search ${engine.name}`, icon };
}

/** A suggestion, or a search engine's `!` keyword still waiting for words: choosing that one puts `fill` into the field. */
export type Offer = Suggestion & { fill?: string };
/** `!` alone shows where each keyword leads, before anything is sent there. */
function keywords(text: string): Offer[] {
  const asked = text.toLowerCase(), fits = (e: Engine) => e.keyword.startsWith(asked) || (asked.length > 2 && e.name.toLowerCase().includes(asked.slice(1)));
  return !/^!\S*$/.test(text) ? [] : engines.value.filter((e) => e.keyword && fits(e)).sort((a, b) => a.keyword.length - b.keyword.length)
    .map((e) => ({ kind: "search", title: e.keyword, url: e.url, shown: "", icon: null, tab: null, fill: `${e.keyword} ` }));
}

export type Where = "here" | "tab" | "background" | "window";
/** Goes to what a suggestion, or anything typed, means. Resolves to whether it did. */
export async function go(to: Suggestion | string, where: Where = "here"): Promise<boolean> {
  const url = typeof to === "string" ? to.trim() : to.url;
  if (!url) return false;
  if (typeof to !== "string" && to.kind === "answer") {
    await navigator.clipboard.writeText(url).then(() => toast({ text: "Copied", note: url, icon: "check", name: "copied" }), () => toast({ text: "Windows didn't let VANTA copy this.", bad: true, icon: "warning" }));
    return false;
  }
  const here = tabs.value.active;
  const done = where === "window" ? call("window", { cmd: "new", ghost: !!win.value?.ghost, url })
    : typeof to !== "string" && to.tab && where === "here" ? call("tabs", { cmd: "activate", tab: to.tab })
    : where === "here" && here ? call("tabs", { cmd: "navigate", tab: here, url })
    : call("tabs", { cmd: "open", url, background: where === "background", place: null });
  tell(done);
  return done.then(() => true, () => false);
}

/** One field: what is typed in it and what it offers. */
export class Finder {
  /** Exactly what the person typed, without the completion. */
  readonly text = signal("");
  /** The rest of an address, to stand selected behind the cursor. */
  readonly rest = signal("");
  readonly items = signal<readonly Offer[]>([]);
  /** The lit one. -1 is none. */
  readonly at = signal(-1);
  readonly open = signal(false);
  /** The items belong to what stands there now. */
  private fresh = false;
  private stop: () => void;

  constructor() {
    this.stop = on<Suggestions>("address.suggestions", (more) => {
      if (!this.open.peek() || more.text !== this.text.peek()) return;
      // What a search engine adds goes below; what stands there stays where it is, so nothing moves under the mouse.
      const now = this.items.peek(), same = (a: Suggestion) => now.some((b) => b.url === a.url && b.kind === a.kind);
      this.items.value = [...now, ...more.items.filter((i) => !same(i))].slice(0, 10);
    });
  }
  end = () => this.stop();

  /** `complete`: false after deleting and while an input method is at work, so that nothing is put back into the field. */
  type(text: string, complete: boolean) {
    const was = { text: this.text.peek(), rest: this.rest.peek() };
    this.text.value = text;
    this.rest.value = (complete && carry(was, text)) || "";
    this.fresh = false;
    this.open.value = true;
    return call<Suggestions, "address">("address", { cmd: "suggest", text, complete }).then((found) => {
      if (found.text !== this.text.peek() || !this.open.peek()) return;
      this.fresh = true;
      this.items.value = [...keywords(text), ...found.items].slice(0, 10);
      this.rest.value = (complete && found.inline) || "";
      this.at.value = text.trim() && found.items.length ? 0 : -1;
    }, (error: unknown) => console.error(error));
  }
  close() {
    this.open.value = false;
    this.items.value = [];
    this.rest.value = "";
    this.at.value = -1;
  }
  move(by: number) {
    const count = this.items.peek().length, at = this.at.peek();
    if (count) this.at.value = at < 0 ? (by > 0 ? 0 : count - 1) : (at + by + count) % count;
  }
  /** A `!` keyword was chosen: it waits in the field for the words. */
  fill(item: Offer | string): boolean {
    if (typeof item === "string" || !item.fill) return false;
    void this.type(item.fill, false);
    return true;
  }
  /** What Enter means now. */
  get chosen(): Offer | string {
    const typed = this.text.peek(), item = this.items.peek()[this.at.peek()];
    // Enter can be quicker than the answer: then the program reads what was typed.
    return item && (this.fresh || this.at.peek() > 0) ? item : typed + this.rest.peek();
  }
}
