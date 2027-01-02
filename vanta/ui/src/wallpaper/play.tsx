// Development only: every wallpaper and the glass, as they lie in the new tab page. Open /src/wallpaper/play.html under
// `npm run dev`. In the address: ?w=silver&t=glacier&life=calm&bare
import { signal } from "@preact/signals";
import { render } from "preact";
import { useLayoutEffect, useRef, useState } from "preact/hooks";
import { connect } from "../bridge";
import "../look/look";
import { theme } from "../look/look";
import { THEMES } from "../look/themes";
import { mock } from "../mock/host";
import { start } from "../state/store";
import { useAttached, usePlate } from "../motion";
import { dialPlace, dialTurn, glass, Live, onWallpaper, Wallpaper, WALLPAPERS, wallpaperOf } from "./index";
import "./play.css";

const ask = new URLSearchParams(location.search), set = (key: string, value: unknown) => mock.post({ id: 0, area: "settings", args: { cmd: "set", key, value } });
const id = signal(ask.get("w") ?? "metal"), options = signal<Record<string, number>>({}), source = signal(ask.get("src") ?? "");

/** Only the scale, to see the metal where it will be. Dragging it turns the grain. */
function Scale() {
  const box = useRef<SVGSVGElement>(null), [width, size] = useState(0);
  useLayoutEffect(() => {
    const seen = new ResizeObserver(() => size(box.current!.clientWidth));
    seen.observe(box.current!);
    return () => seen.disconnect();
  }, []);
  const R = 1180, top = 276, cx = width / 2;
  useLayoutEffect(() => void (width && (dialPlace.value = { x: cx, top, radius: R, band: 54, depth: 640 })), [width]);
  const turn = dialTurn.value, marks = [];
  for (let i = -130; i <= 130; i++) {
    const a = ((i * 5) / 12) * (Math.PI / 180), long = i % 12 === 0 ? 22 : i % 3 === 0 ? 15 : 11, s = Math.sin(a), c = -Math.cos(a);
    marks.push(<path key={i} d={`M${cx + s * (R - 6)} ${top + R + c * (R - 6)}L${cx + s * (R - long)} ${top + R + c * (R - long)}`} opacity={i % 12 ? 0.5 : 1} />);
  }
  return <svg class="q-dial" ref={box} onWheel={(e) => (dialTurn.value = turn + e.deltaY / 4000)}><circle cx={cx} cy={top + R} r={R} /><circle cx={cx} cy={top + R} r={R - 54} opacity=".6" /><g transform={`rotate(${(turn * 180) / Math.PI} ${cx} ${top + R})`}>{marks}</g></svg>;
}
function Picker() {
  const [plate] = usePlate<HTMLDivElement>({ items: ".q-pick" });
  return (
    <div class="q-picks" ref={plate}>
      {WALLPAPERS.map((w) => <button key={w.id} class="q-pick" data-lamp aria-pressed={id.value === w.id} onClick={() => ((options.value = {}), (id.value = w.id))}><span class="q-small"><Live id={w.id} source={source.value} /></span>{w.name}</button>)}
    </div>
  );
}
function App() {
  const box = useAttached<HTMLLabelElement>((e) => { const ends = [glass(e), onWallpaper(e)]; return () => ends.forEach((end) => end()); });
  const now = useAttached<HTMLDivElement>(onWallpaper), sites = onWallpaper as never, wallpaper = wallpaperOf(id.value);
  const file = (e: Event & { currentTarget: HTMLInputElement }) => { const f = e.currentTarget.files?.[0]; if (f) (source.value = URL.createObjectURL(f)), (id.value = f.type.startsWith("video") ? "video" : "picture"); };
  return (
    <div class="q-page">
      <Wallpaper id={id.value} options={options.value} source={source.value} />
      {(id.value === "metal" || ask.has("dial")) && <Scale />}
      {!ask.has("bare") && <>
        <div class="q-now" data-ground ref={now}><time>10:52</time><p class="dim">Saturday 2 January</p></div>
        <label class="q-find" ref={box}><input placeholder="Search or type an address" /></label>
        <nav class="q-sites">{["Meridian", "Sky archive", "Code", "Night mix", "Notes", "Maps", "Tapes", "Reference"].map((n) => <a key={n} data-ground ref={sites}><i />{n}</a>)}</nav>
      </>}
      {ask.has("panel") && <aside class="q-panel" data-glass="solid" data-lamp>
        <select aria-label="Theme" value={theme.value.id} onChange={(e) => set("appearance.theme", e.currentTarget.value)}>{THEMES.map((t) => <option key={t.id} value={t.id}>{t.name}</option>)}</select>
        <select aria-label="Movement" onChange={(e) => set("appearance.life", e.currentTarget.value)}><option>full</option><option>calm</option><option>off</option></select>
        {wallpaper.options.map((o) => <label key={id.value + o.key}>{o.name}<input type="range" min={o.min} max={o.max} step={(o.max - o.min) / 100} value={options.value[o.key] ?? o.value} onInput={(e) => (options.value = { ...options.value, [o.key]: +e.currentTarget.value })} /></label>)}
        <input type="file" accept="image/*,video/*" onChange={file} />
        <Picker />
      </aside>}
    </div>
  );
}
connect(mock);
await start();
if (ask.has("t")) set("appearance.theme", ask.get("t"));
if (ask.has("life")) set("appearance.life", ask.get("life"));
render(<App />, document.getElementById("app")!);
Object.assign(window, { play: { id, options, source, dialTurn, set } });
