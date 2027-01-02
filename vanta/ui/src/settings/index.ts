// The settings page, and how anything changes a setting: `set("tabs.layout", "vertical", { undo: true })`.
import { effect } from "@preact/signals";
import { call } from "../bridge";
import { theme, worn } from "../look/look";
import { isDark } from "../look/theme";
import { addPage } from "../pages/own";
import { boot } from "../state/store";
import { SettingsPage } from "./Page";

// Windows' own parts of the window, and the first colour of the next start, go with the theme.
let told = "";
effect(() => {
  const dark = isDark(theme.value), page = worn.value.page.slice(0, 7), now = `${dark} ${page}`;
  if (!boot.value || now === told) return;
  told = now;
  call("window", { cmd: "dress", dark, page }).catch((error: unknown) => console.error(error));
});

addPage({ name: "settings", title: "Settings", body: SettingsPage });
export { attempt, defs, keep, put, reset, set, undo, type Values } from "./change";
export { addSection, type Section } from "./sections";
