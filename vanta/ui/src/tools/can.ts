// What this VANTA's engine can do for the Browser Tools. A tool it can't do isn't drawn anywhere.
import { effect, signal } from "@preact/signals";
import type { FindCmd } from "../api/gen/FindCmd";
import type { Tool } from "../api/gen/Tool";
import type { ToolsCmd } from "../api/gen/ToolsCmd";
import { call } from "../bridge";
import { activeTab, boot, isOwnPage } from "../state/store";

declare module "../bridge" {
  interface Areas {
    tools: ToolsCmd;
    find: FindCmd;
  }
}

const tools = signal<ReadonlySet<Tool>>(new Set());
export const can = (tool: Tool) => tools.value.has(tool);
/** Until then Ctrl+F is the engine's own. */
export const canFind = signal(false);

let asked = false;
boot.subscribe((now) => {
  if (!now || asked) return;
  asked = true;
  // A program without these messages says so with an error: then there is none of it.
  call<Tool[], "tools">("tools", { cmd: "can" }).then((list) => void (tools.value = new Set(list)), () => {});
});
/** Stopping where nothing was looked for does nothing, and says whether the program knows how. It takes a web page to ask. */
effect(() => {
  const tab = activeTab.value;
  if (canFind.value || !tab || isOwnPage(tab.url)) return;
  call("find", { cmd: "stop", tab: tab.id }).then(() => void (canFind.value = true), () => {});
});
