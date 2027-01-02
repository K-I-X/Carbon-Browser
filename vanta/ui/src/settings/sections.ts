// The pages of the settings. The program says which settings there are and on which page; here are the pages' names, icons and
// order, and a feature adds a page of its own (or something below a page) with `addSection`.
import { computed, signal } from "@preact/signals";
import type { FunctionComponent } from "preact";
import type { IconName } from "../icons/icons";
import { defs } from "./change";

export interface Section {
  id: string;
  title: string;
  icon: IconName;
  /** In one sentence, under the title. */
  about?: string;
  /** Begins a new group in the list at the left. */
  gap?: boolean;
  /** Something of its own, below the settings the program has for this page. */
  body?: FunctionComponent;
  /** Words that find the page itself. */
  words?: string;
}
const NAMES: Section[] = [
  { id: "general", title: "General", icon: "settings" },
  { id: "startup", title: "Startup", icon: "power" },
  { id: "appearance", title: "Appearance", icon: "finish", about: "Themes change colours and metal, never where things are or how well they read.", gap: true },
  { id: "tabs", title: "Tabs", icon: "tab" },
  { id: "search", title: "Search", icon: "search" },
  { id: "downloads", title: "Downloads", icon: "download", gap: true },
  { id: "blocking", title: "Ads and trackers", icon: "shield" },
  { id: "privacy", title: "Privacy", icon: "shield" },
  { id: "accessibility", title: "Accessibility", icon: "accessibility" },
  { id: "keyboard", title: "Keyboard", icon: "keyboard" },
];
const added = signal<Section[]>([]);
export const addSection = (section: Section) => void (added.value = [...added.value.filter((s) => s.id !== section.id), section]);

const nameOf = (id: string): Section => NAMES.find((s) => s.id === id) ?? { id, title: id.charAt(0).toUpperCase() + id.slice(1), icon: "settings" };
export const sectionOf = (id: string): Section => added.value.find((s) => s.id === id) ?? nameOf(id);
/** Only pages with something on them: those the program has settings for, then the others. */
export const sections = computed(() => {
  const order = (id: string) => NAMES.findIndex((s) => s.id === id) + 1 || 50, ids = [...new Set([...defs.value.map((d) => d.section), ...added.value.map((s) => s.id)])];
  return ids.sort((a, b) => order(a) - order(b)).map(sectionOf);
});
