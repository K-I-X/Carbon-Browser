// The settings page, and how anything changes a setting: `set("tabs.layout", "vertical", { undo: true })`.
import { addPage } from "../pages/own";
import { SettingsPage } from "./Page";

addPage({ name: "settings", title: "Settings", body: SettingsPage });
export { attempt, defs, keep, put, reset, set, undo, type Values } from "./change";
export { addSection, type Section } from "./sections";
