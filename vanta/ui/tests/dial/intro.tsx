// The first launch on its own, over a clock that stands where the window has it: beside a sidebar and under a bar, so not in the
// middle. Served by `npm run dev` at /tests/dial/intro.html; `?hold=2.5` stops it, `?plain` has no clock, `?metal` has its metal.
import { render } from "preact";
import { connect } from "../../src/bridge";
import { DayDial } from "../../src/dial/DayDial";
import { Intro } from "../../src/intro/Intro";
import { Starting } from "../../src/intro/Starting";
import "../../src/look/look";
import { mock } from "../../src/mock/host";
import { start } from "../../src/state/store";
import { Wallpaper } from "../../src/wallpaper";

connect(mock);
const wants = new URLSearchParams(location.search);
if (wants.has("starting")) render(<Starting />, document.getElementById("app")!);
else {
  await start();
  const hold = wants.get("hold");
  render(
    <>
      <main style="position:absolute;inset:44px 6px 6px 240px;background:var(--page);overflow:hidden">{!wants.has("plain") && <>{wants.has("metal") && <Wallpaper id="metal" />}<DayDial /></>}</main>
      <Intro hold={hold === null ? undefined : +hold} onDone={() => (document.title = "done")}><button autofocus class="v-key" style="position:absolute;left:20px;top:80px">Begin</button></Intro>
    </>,
    document.getElementById("app")!,
  );
}
