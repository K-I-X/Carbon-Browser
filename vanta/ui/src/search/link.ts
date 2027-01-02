// How this page talks: with the program's own messages in VANTA, and with the same messages over http when `vanta-index serve`
// shows the page in any browser. This is the only file that knows the difference.
import type { SearchBoot } from "../api/gen/SearchBoot";
import type { SearchCmd } from "../api/gen/SearchCmd";
import { connect, webview, type Host, type Incoming } from "../bridge";

declare module "../bridge" {
  interface Areas {
    search: SearchCmd;
  }
}

const NOTHING: SearchBoot = { results: null, sources: [], settings: {}, fixed: [], space: "", spaces: [], engines: [], lenses: [] };
/** Over http nobody keeps the person's settings, so the page does. */
const KEPT = "settings";
const keptHere = (): SearchBoot["settings"] => {
  try {
    return JSON.parse(localStorage.getItem(KEPT) ?? "{}") as SearchBoot["settings"];
  } catch {
    return {};
  }
};

/** What the shared parts of the interface ask of the window is answered here: this page may only speak about searching. */
function only(host: Host, boot: SearchBoot): Host {
  let hear: (message: Incoming) => void = () => {};
  const say = (re: number, ok: unknown = null) => queueMicrotask(() => hear({ re, ok }));
  return {
    listen: (to) => host.listen((hear = to)),
    post({ id, area, args }) {
      const asked = args as { cmd: string; text: string };
      if (area === "search") host.post({ id, area, args });
      else if (area === "address" && asked.cmd === "suggest") host.post({ id, area: "search", args: { cmd: "suggest", text: asked.text, kind: "web" } satisfies SearchCmd });
      else say(id, area === "address" && asked.cmd === "engines" ? boot.engines : null);
    },
  };
}

function http(): Host {
  const view = crypto.randomUUID();
  let hear: (message: Incoming) => void = () => {};
  return {
    listen(to) {
      hear = to;
      const events = new EventSource(`/events?view=${view}`);
      events.onmessage = (e: MessageEvent<string>) => hear(JSON.parse(e.data) as Incoming);
      addEventListener("pagehide", () => events.close());
    },
    async post({ id, area, args }) {
      const asked = args as SearchCmd;
      if (asked.cmd === "set") {
        localStorage.setItem(KEPT, JSON.stringify({ ...keptHere(), [asked.key]: asked.value }));
        return queueMicrotask(() => hear({ re: id }));
      }
      try {
        const reply = await fetch(`/call?view=${view}`, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ area, args }) });
        hear({ re: id, ...((await reply.json()) as { ok?: unknown; err?: string }) });
      } catch {
        hear({ re: id, err: "The search service doesn't answer. Is it still running?" });
      }
    },
  };
}

/** Connects, and gives what the program put into the page. `settled`: whether the program knows this person's settings, so that
 * an address needs to say only what differs from them. */
export async function begin(): Promise<{ boot: SearchBoot; settled: boolean }> {
  const text = document.getElementById("boot")?.textContent;
  let boot = NOTHING;
  try {
    boot = { ...NOTHING, ...(JSON.parse(text || "null") as SearchBoot | null) };
  } catch (error) {
    console.error(error);
  }
  const view = webview();
  if (view) connect(only(view, boot));
  else if (import.meta.env.DEV) {
    const { standIn } = await import("./stand-in/host");
    boot = standIn.boot();
    connect(only(standIn.host, boot));
  } else {
    boot = { ...boot, settings: { ...boot.settings, ...keptHere() } };
    connect(only(http(), boot));
  }
  return { boot, settled: !!view || import.meta.env.DEV };
}
