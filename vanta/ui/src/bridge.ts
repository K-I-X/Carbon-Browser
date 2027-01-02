// The link to the Rust program: `call` asks it to do something, `on` hears what happened. Nothing else in the interface
// talks to the program. The message types are generated from Rust (api/gen).
import type { SettingsCmd } from "./api/gen/SettingsCmd";
import type { TabsCmd } from "./api/gen/TabsCmd";
import type { WindowCmd } from "./api/gen/WindowCmd";

/** Every area and its commands. A feature adds its own line by declaring this interface again in its own file. */
export interface Areas {
  window: WindowCmd;
  tabs: TabsCmd;
  settings: SettingsCmd;
}

export type Incoming = { re: number; ok?: unknown; err?: string } | { ev: string; data: unknown };
export interface Host {
  post(message: { id: number; area: string; args: unknown }): void;
  listen(hear: (message: Incoming) => void): void;
}

const waiting = new Map<number, { resolve(value: unknown): void; reject(error: Error): void }>();
const listeners = new Map<string, Set<(data: never) => void>>();
let host: Host | undefined;
let last = 0;

export function connect(to: Host) {
  host = to;
  to.listen((message) => {
    if ("ev" in message) {
      for (const hear of [...(listeners.get(message.ev) ?? [])]) hear(message.data as never);
      return;
    }
    const asked = waiting.get(message.re);
    waiting.delete(message.re);
    if (message.err !== undefined) asked?.reject(new Error(message.err));
    else asked?.resolve(message.ok);
  });
}

/** Rejects with a sentence that can be shown to the person as it is. */
export function call<Reply = void, Area extends keyof Areas = keyof Areas>(area: Area, args: Areas[Area]): Promise<Reply> {
  return new Promise((resolve, reject) => {
    if (!host) return reject(new Error("VANTA isn't connected to its window."));
    const id = ++last;
    waiting.set(id, { resolve: resolve as (value: unknown) => void, reject });
    host.post({ id, area, args });
  });
}

export function on<Data>(event: string, hear: (data: Data) => void): () => void {
  const set = listeners.get(event) ?? new Set();
  listeners.set(event, set.add(hear as (data: never) => void));
  return () => set.delete(hear as (data: never) => void);
}

interface WebView {
  postMessage(message: unknown): void;
  addEventListener(type: "message", hear: (event: MessageEvent<Incoming>) => void): void;
}

export function webview(): Host | undefined {
  const view = (globalThis as { chrome?: { webview?: WebView } }).chrome?.webview;
  return view && { post: (message) => view.postMessage(message), listen: (hear) => view.addEventListener("message", (e) => hear(e.data)) };
}
