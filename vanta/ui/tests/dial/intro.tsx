// The first launch on its own, with a stand-in for what follows it. Served by `npm run dev` at /tests/dial/intro.html; `?hold=2.5` stops it.
import { render } from "preact";
import { connect } from "../../src/bridge";
import { Mark } from "../../src/dial/Mark";
import { Intro } from "../../src/intro/Intro";
import { Starting } from "../../src/intro/Starting";
import "../../src/look/look";
import { mock } from "../../src/mock/host";
import { start } from "../../src/state/store";

connect(mock);
const wants = new URLSearchParams(location.search);
if (wants.has("starting")) render(<Starting />, document.getElementById("app")!);
else {
  await start();
  const hold = wants.get("hold");
  const Next = () => (
    <main style="position:absolute;inset:0;background:var(--page);padding:40px 56px">
      <span data-intro-mark={wants.has("plain") ? undefined : ""} style="display:block;width:64px;height:64px"><Mark size={64} /></span>
      <h1 style="font:var(--title);margin-top:20px">Welcome</h1>
      <button autofocus class="v-key">Begin</button>
    </main>
  );
  render(<Intro hold={hold === null ? undefined : +hold} onDone={() => (document.title = "done")}><Next /></Intro>, document.getElementById("app")!);
}
