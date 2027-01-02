// Every dial on one page, for looking at and for tests/e2e/dial.mjs. Served by `npm run dev` at /tests/dial/bench.html.
import { signal } from "@preact/signals";
import { render } from "preact";
import { useState } from "preact/hooks";
import { call, connect } from "../../src/bridge";
import { HOUR, SLICE, dayStart, type Planned, type Slice } from "../../src/dial/day";
import { DayDial } from "../../src/dial/DayDial";
import { DialTime } from "../../src/dial/DialTime";
import type { Moment } from "../../src/dial/Moments";
import type { Second } from "../../src/dial/ring";
import { AssistantDial, FocusDial, Swatch } from "../../src/dial/Ring";
import { LoadingScale, MemoryScale, type Stage } from "../../src/dial/Scale";
import { Wallpaper } from "../../src/wallpaper";
import { trying } from "../../src/look/look";
import { THEMES } from "../../src/look/themes";
import { mock } from "../../src/mock/host";
import { start } from "../../src/state/store";

connect(mock);
await start();
const wants = new URLSearchParams(location.search);
for (const [key, value] of wants) if (key.includes(".")) await call("settings", { cmd: "set", key, value: Number(value) || value });
await call("settings", { cmd: "set", key: "appearance.wallpaper", value: wants.get("w") ?? "metal" });
trying.value = THEMES.find((t) => t.id === wants.get("theme")) ?? null;

const seeded = (s: number) => () => (s = (s * 16807) % 2147483647) / 2147483647;
const TITLES = ["Drizzle: joining dithered frames", "Invoice 0412", "משאבים לצילום אסטרונומי", "🌌 Deep field 🌌", "", "A very long title that goes on about the handle of the Plough until it does not fit anywhere at all"];
/** A believable week: mornings and evenings, and nothing at night. */
function week(now: number): Slice[] {
  const random = seeded(9), slices: Slice[] = [];
  for (let day = 7; day >= 0; day--)
    for (const [from, to] of [[7.25, 7.75], [8.35, 9.95], [10.15, 12.2], [14, 17], [20, 22.5]] as const)
      for (let t = dayStart(now) - day * 24 * HOUR + Math.round(from * 12) * SLICE; t < dayStart(now) - day * 24 * HOUR + to * HOUR && t < now - SLICE; t += SLICE)
        slices.push({ at: t, minutes: Math.max(0.5, Math.min(5, random() * 3.6 + 1.4)), title: TITLES[Math.floor(random() * TITLES.length)]! });
  return slices;
}
/** A picture that is hard to read on: bright on one side, dark on the other. */
const SKY = `data:image/svg+xml,${encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="900"><linearGradient id="a"><stop stop-color="#f7e3c0"/><stop offset=".45" stop-color="#c8785a"/><stop offset="1" stop-color="#141b33"/></linearGradient><path fill="url(#a)" d="M0 0h1600v900H0z"/></svg>')}`;
const said = signal(""), low = signal(wants.has("low"));

function Day() {
  const now = Date.now(), slices = week(now);
  const planned: Planned[] = [{ at: Math.ceil(now / HOUR) * HOUR + 2 * HOUR, minutes: 60, title: "Observing call" }, { at: Math.ceil(now / HOUR) * HOUR + 3.5 * HOUR, minutes: 30, title: "Questions for the lens shop, and the long list of things to ask" }];
  const empty = wants.has("empty");
  const tab = (id: string, title: string) => ({ id, url: "https://example.com", title, name: null, icon: null });
  const moments: Moment[] = ["one", "two", "three"].map((_, i) => ({
    at: dayStart(now) + (i ? 10 * HOUR + 52 * 60_000 - (i - 1) * 130 * 60_000 : -3 * HOUR), splits: i === 1 ? [{ id: "s", tabs: ["a", "b", "c"], shape: "mainLeft" as const, at: [0.6, 0.5] }] : [],
    tabs: [tab("a", "Drizzle: joining dithered frames"), tab("b", "משאבים לצילום אסטרונומי"), tab("c", "Invoice 0412"), ...Array.from({ length: i * 7 }, (_, n) => tab(`t${n}`, TITLES[n % TITLES.length]!))],
  })).sort((a, b) => a.at - b.at);
  return (
    <main style="position:absolute;inset:0;background:var(--page)">
      <Wallpaper id={wants.get("w") ?? "metal"} source={SKY} />
      <DayDial {...(empty ? {} : { slices, planned })} {...(wants.has("moments") && { moments, onRestore: (m: Moment) => (said.value = `restored ${new Date(m.at).toISOString()}`), onForget: () => (said.value = "deleted") })} onSlice={(s) => (said.value = `opened ${s.title}`)} onPlanned={(p) => (said.value = `opened ${p.title}`)} onTurn={(t) => (said.value = `turned ${new Date(t).toISOString()}`)} {...(low.value && { top: 137, radius: 1900, band: 50, depth: 330, pointer: 50 })} />
      <div style="position:absolute;left:50%;top:88px;translate:-50% 0;pointer-events:none"><DialTime /></div>
      <button id="low" style="position:absolute;right:20px;bottom:20px" onClick={() => (low.value = !low.value)}>Other layout</button>
      <output id="said" hidden>{said}</output>
    </main>
  );
}

const random = seeded(3);
const some = (doing: Second["doing"], n: number): Second[] => Array.from({ length: n }, () => ({ doing, amount: doing === "reading" ? 1 : doing === "thinking" ? 0.15 : random() }));
const STAGES: (Stage | null)[] = [null, "asked", "answered", "readable", "complete"];
function Dials() {
  const [seconds, more] = useState<Second[]>([...some("reading", 9), ...some("thinking", 4), ...some("writing", 20)]);
  const [left, take] = useState(17.53 * 60_000);
  const [stage, load] = useState(3);
  const [used, use] = useState(1.92);
  return (
    <main class="scroll" style="height:100%;background:var(--page);padding:24px;display:flex;flex-wrap:wrap;gap:28px;align-content:flex-start">
      {[[], some("listening", 15), [...some("listening", 6), ...some("reading", 20)], seconds, some("writing", 140)].map((s, i) => <AssistantDial key={i} seconds={s} busy={i > 0} />)}
      <button onClick={() => more([...seconds, ...some("writing", 1)])}>One more second</button>
      <FocusDial total={25 * 60_000} left={left}><span style="font:300 38px/40px var(--f)">{Math.floor(left / 60_000)}:{String(Math.floor(left / 1000) % 60).padStart(2, "0")}</span><span class="second">until 11:10</span></FocusDial>
      <FocusDial total={5 * 60_000} left={3 * 60_000} />
      <button onClick={() => take(left - 1000)}>One second less</button>
      <div style="width:443px;height:28px;position:relative;background:var(--bg2);border-radius:5px"><div style="position:absolute;left:6px;right:6px;bottom:-1px"><LoadingScale stage={STAGES[stage]!} /></div></div>
      <button onClick={() => load((stage + 1) % 5)}>Next stage</button>
      <div style="width:220px"><MemoryScale used={used} target={3} /></div>
      <div style="width:220px"><MemoryScale used={3.6} target={3} /></div>
      <button onClick={() => use(used + 0.3)}>More memory</button>
      <div style="display:flex;flex-wrap:wrap;gap:24px;width:100%">{THEMES.map((t) => <Swatch key={t.id} of={t} />)}</div>
    </main>
  );
}
render(wants.has("dials") ? <Dials /> : <Day />, document.getElementById("app")!);
