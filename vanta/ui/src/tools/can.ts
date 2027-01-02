// What this VANTA's engine can do for the Browser Tools. A tool it can't do isn't drawn anywhere.
import { signal } from "@preact/signals";
import type { Tool } from "../api/gen/Tool";
import type { ToolsCmd } from "../api/gen/ToolsCmd";
import { call } from "../bridge";
import { boot } from "../state/store";

declare module "../bridge" {
  interface Areas {
    tools: ToolsCmd;
  }
}

const tools = signal<ReadonlySet<Tool>>(new Set());
export const can = (tool: Tool) => tools.value.has(tool);

let asked = false;
boot.subscribe((now) => {
  if (!now || asked) return;
  asked = true;
  // A program without these messages says so with an error: then there is none of it.
  call<Tool[], "tools">("tools", { cmd: "can" }).then((list) => void (tools.value = new Set(list)), () => {});
});
