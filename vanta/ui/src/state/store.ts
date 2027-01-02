// The interface's copy of what the program says is true. Only events from the program change it.
import { computed, signal } from "@preact/signals";
import type { Boot } from "../api/gen/Boot";
import type { Tab } from "../api/gen/Tab";
import type { TabsState } from "../api/gen/TabsState";
import type { WindowState } from "../api/gen/WindowState";
import type { Space } from "../api/gen/Space";
import type { SpacesCmd } from "../api/gen/SpacesCmd";
import { call, on } from "../bridge";

declare module "../bridge" {
  interface Areas {
    spaces: SpacesCmd;
  }
}

export const boot = signal<Boot | null>(null);
export const win = signal<WindowState | null>(null);
export const tabs = signal<TabsState>({ tabs: [], folders: [], splits: [], space: "", active: null });

/** Every Space, in order. A Ghost window has none. */
export const spaces = signal<Space[]>([]);

/** Settings as the program has them. Only for putting one back: what the window wears is `settings`. */
export const kept = signal<Boot["settings"]>({});
/** Settings being looked at before they are chosen, shown on the whole window until this is null again. */
export const trial = signal<Boot["settings"] | null>(null);
export const settings = computed(() => (trial.value ? { ...kept.value, ...trial.value } : kept.value));

export const activeTab = computed(() => tabs.value.tabs.find((tab) => tab.id === tabs.value.active));
/** The split the active tab is in, if any. */
export const activeSplit = computed(() => tabs.value.splits.find((split) => split.tabs.includes(tabs.value.active ?? "")));
/** The tabs on screen now: one, or up to four side by side. */
export const shown = computed(() => activeSplit.value?.tabs ?? (tabs.value.active ? [tabs.value.active] : []));

/** VANTA's own pages are drawn by the interface, so no web page goes there. VANTA Search is the exception: a real page. */
export const isOwnPage = (url: string) => url.startsWith("vanta://") && !url.startsWith("vanta://search/");

export async function start() {
  // Listen first: anything that happens between the reply and the first draw must not be lost.
  on<WindowState>("window.state", (state) => void (win.value = state));
  on<TabsState>("tabs.state", (state) => void (tabs.value = state));
  on<Tab>("tabs.tab", (tab) => void (tabs.value = { ...tabs.value, tabs: tabs.value.tabs.map((old) => (old.id === tab.id ? tab : old)) }));
  on<Space[]>("spaces.changed", (list) => void (spaces.value = list));
  on<Boot["settings"]>("settings.changed", (changed) => void (kept.value = { ...kept.value, ...changed }));
  const now = await call<Boot, "window">("window", { cmd: "ready" });
  win.value = now.window;
  tabs.value = now.tabs;
  kept.value = now.settings;
  spaces.value = now.spaces ?? [];
  boot.value = now;
}
