// The assistant's circle over a page, without an assistant: the seconds come from the test. Served by `npm run dev` at
// /tests/dial/circle.html.
import { signal } from "@preact/signals";
import { render } from "preact";
import { connect } from "../../src/bridge";
import { Key } from "../../src/controls";
import { addCircleAction, Circle, CircleKey, circleSize } from "../../src/dial/Circle";
import type { Second } from "../../src/dial/ring";
import { trying } from "../../src/look/look";
import { THEMES } from "../../src/look/themes";
import { mock } from "../../src/mock/host";
import { call } from "../../src/bridge";
import { start } from "../../src/state/store";

connect(mock);
await start();
const wants = new URLSearchParams(location.search);
for (const [key, value] of wants) if (key.includes(".")) await call("settings", { cmd: "set", key, value: Number(value) || value });
trying.value = THEMES.find((t) => t.id === wants.get("theme")) ?? null;
const seconds = signal<Second[]>([]), busy = signal(false), status = signal("Nothing yet"), done = signal("");
// For the test: what an assistant would have measured.
Object.assign(window, {
  measured(list: Second[], on: boolean, words: string) {
    [seconds.value, busy.value, status.value] = [list, on, words];
  },
});
if (!wants.has("empty"))
  for (const [id, title, icon] of [["read", "Sum up this page", "reader"], ["line", "Explain a line", "info"], ["language", "Translate", "language"], ["compare", "Compare two tabs", "split"], ["talk", "Talk", "mic"]] as const)
    addCircleAction({ id, title, icon, run: () => (done.value = id), ...(id === "compare" && { off: () => true }) });
circleSize.value = (wants.get("size") as "ring") ?? "bar";

const App = () => (
  <>
    <header style="position:absolute;inset:0 0 auto;height:var(--bar);background:var(--bg);display:flex;justify-content:flex-end;align-items:center;padding:0 60px;gap:8px"><Key look="quiet">Before it</Key><CircleKey seconds={seconds.value} busy={busy.value} /></header>
    <article style={`position:absolute;inset:var(--bar) 6px 6px;border-radius:7px;background:${wants.has("dark") ? "var(--page)" : "#fff"};color:${wants.has("dark") ? "var(--ink)" : "#16171b"};padding:40px;font:400 17px/27px Georgia,serif`}>
      <h1 style="font:700 44px/1.1 var(--f);margin:0 0 20px">A web page lies here</h1>
      {Array.from({ length: 5 }, (_, i) => <p key={i} style="max-width:60ch">The circle floats over it. Nothing in the page moves when it grows, and the page can be used beside it.</p>)}
      <output id="done" hidden>{done}</output>
    </article>
    <Circle seconds={seconds.value} busy={busy.value} status={status.value}>
      <div style="padding:4px 20px 20px;display:grid;gap:14px;font:var(--read)">
        <p style="margin:0">What the assistant says goes here. This page only tests where it stands.</p>
        {Array.from({ length: 12 }, (_, i) => <p key={i} style="margin:0;color:var(--soft)">Line {i + 1}, so that there is something to scroll.</p>)}
        <input autofocus class="v-field" aria-label="Ask" placeholder="Ask about this page" />
      </div>
    </Circle>
  </>
);
render(<App />, document.getElementById("app")!);
