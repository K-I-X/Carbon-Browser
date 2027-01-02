import { openDialog } from "../controls";
import { say } from "./state";
export type Part = "results" | "sites" | "lenses" | "shortcuts" | "sources";
export const openSettings = (_: Part = "results") => openDialog(say.value.settings, () => null);
