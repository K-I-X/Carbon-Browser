// What the blocker says about the tab in front. Nothing here counts or decides: the program does, and this asks it again.
import { computed, effect, signal } from "@preact/signals";
import type { BlockingCmd } from "../api/gen/BlockingCmd";
import type { BlockingState } from "../api/gen/BlockingState";
import type { Counted } from "../api/gen/Counted";
import type { Stopped } from "../api/gen/Stopped";
import { call, on } from "../bridge";
import { tell } from "../controls/say";
import { activeTab, kept } from "../state/store";

declare module "../bridge" {
  interface Areas {
    blocking: BlockingCmd;
  }
}

/** Nothing until the program has answered, and in a program that can't block. */
export const now = signal<(BlockingState & { tab: string }) | null>(null);
let last = 0, soon: ReturnType<typeof setTimeout> | undefined;
function load() {
  const tab = activeTab.peek()?.id, mine = ++last;
  clearTimeout(soon);
  if (!tab) return;
  call<BlockingState, "blocking">("blocking", { cmd: "state", tab }).then((state) => {
    if (mine !== last) return;
    now.value = { ...state, tab };
    // Nobody says when the rules are there.
    if (!state.ready && !state.failed) soon = setTimeout(load, 500);
  }, () => void (mine === last && (now.value = null)));
}
const about = computed(() => {
  const t = activeTab.value;
  return JSON.stringify([t?.id, t?.url, t?.loading, t?.blocked, kept.value["blocking.level"], kept.value["blocking.off"]]);
});
effect(() => (about.value, load()));
on<Counted>("blocking.counted", ({ tab }) => void (tab === activeTab.peek()?.id && load()));

export const all = ({ ads, trackers, other }: Stopped) => ads + trackers + other;
export const number = (n: number) => n.toLocaleString("en");
/** Switched off for good, and not only until VANTA closes. */
export const isLasting = (site: string) => ((kept.value["blocking.off"] as string[] | undefined) ?? []).some((off) => site === off || site.endsWith(`.${off}`));
export const turn = (site: string, to: boolean, lasting: boolean) => tell(call("blocking", { cmd: "site", site, on: to, lasting }).then(load));
