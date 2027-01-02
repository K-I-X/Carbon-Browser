// Development only: everything in motion/ to touch. Open /src/motion/play.html under `npm run dev`. Not in the build,
// because nothing in the program links to it.
import { signal } from "@preact/signals";
import { render } from "preact";
import { useRef } from "preact/hooks";
import { connect } from "../bridge";
import "../look/look";
import { THEMES } from "../look/themes";
import { mock } from "../mock/host";
import { settings, start } from "../state/store";
import { ripple, target, tilt, useAttached, usePlate, useSort } from "./index";
import "./play.css";

interface Row { id: string; name: string; folder?: boolean; open?: boolean; kid?: boolean }
const NAMES = ["Ten days on an empty patch", "Deep field, original 1996 release", "Wide field camera handbook", "Charge transfer in old sensors", "Drizzle: joining dithered frames", "Redshift calculator", "Long night mix, side B", "Flights to La Palma, 12 March", "Hire a 300 mm f/2.8", "Issue 1184: async traits in dyn", "Invoice 0412", "Dough hydration table", "Roque de los Muchachos, tonight", "Servicing mission, full tape"];
const many = new URLSearchParams(location.search).has("many") ? 200 : 18;
const side = signal<Row[]>(Array.from({ length: many }, (_, i) => ({ id: `s${i}`, name: NAMES[i % NAMES.length]! + (i >= NAMES.length ? ` ${i}` : "") })));
side.value.splice(4, 0, { id: "f1", name: "Cameras", folder: true });
const top = signal<Row[]>(NAMES.slice(0, 7).map((name, i) => ({ id: `t${i}`, name })));
const tiles = signal<Row[]>(["Meridian", "Sky archive", "Code", "Night mix", "Notes", "Maps", "Tapes", "Reference"].map((name, i) => ({ id: `g${i}`, name })));
const chosen = signal("s0"), split = signal("");
const lists = { side, top, tiles };
const names = (e: HTMLElement) => e.querySelector(".t")?.textContent ?? "";

/** What the program does: takes its time, then says what the list is now. */
async function put(into: keyof typeof lists, id: string, before: string | null) {
  await new Promise((later) => setTimeout(later, 20));
  const from = Object.values(lists).find((l) => l.value.some((r) => r.id === id))!, row = from.value.find((r) => r.id === id)!;
  const list = lists[into], rest = list.value.filter((r) => r.id !== id), at = rest.findIndex((r) => r.id === before);
  if (from !== list) from.value = from.value.filter((r) => r.id !== id);
  list.value = [...rest.slice(0, at < 0 ? undefined : at), row, ...(at < 0 ? [] : rest.slice(at))];
}

function Folder({ row }: { row: Row }) {
  const ref = useAttached<HTMLDivElement>((e) => target(e, {
    wait: 500, takes: (id) => id !== row.id,
    open: () => (side.value = side.value.flatMap((r) => (r.id === row.id && !r.open ? [{ ...r, open: true }, { id: "k1", name: "Inside the folder", kid: true }, { id: "k2", name: "Another one in it", kid: true }] : [r]))),
    drop: (id) => put("side", id, side.value[side.value.findIndex((r) => r.id === row.id) + 1]?.id ?? null),
  }));
  return <div class="p-row fold" data-id={row.id} ref={ref} tabIndex={0}><i class="p-dot" /><span class="t cut">{row.name}</span><span class="fine dim">{row.open ? "open" : "folder"}</span></div>;
}
function Side() {
  const [list] = useSort<HTMLDivElement>({ items: ".p-row", axis: "y", group: "tabs", id: (e) => e.dataset.id!, name: names, drop: (id, before) => put("side", id, before) });
  const [plate] = usePlate<HTMLDivElement>({ items: ".p-row" });
  const [on] = usePlate<HTMLDivElement>({ items: ".p-row", kind: "silver", follow: false });
  const all = useAttached<HTMLDivElement>((e) => { const ends = [list(e), plate(e), on(e)]; return () => ends.forEach((end) => end?.()); });
  return (
    <div class="p-side scroll" ref={all} id="side">
      {side.value.map((row) => row.folder ? <Folder key={row.id} row={row} /> : (
        <div key={row.id} class="p-row" data-id={row.id} data-kid={row.kid} data-chosen={chosen.value === row.id} tabIndex={0} onClick={() => (chosen.value = row.id)}>
          <i class="p-dot" /><span class="t cut">{row.name}</span>
          <button class="p-x" data-still aria-label={`Close ${row.name}`} onClick={(e) => (e.stopPropagation(), (side.value = side.value.filter((r) => r !== row)))}>×</button>
        </div>))}
    </div>
  );
}
function Top() {
  const [list] = useSort<HTMLDivElement>({ items: ".p-tab", axis: "x", group: "tabs", id: (e) => e.dataset.id!, name: names, drop: (id, before) => put("top", id, before),
    card: (row) => { const card = document.createElement("div"); card.className = "p-card"; card.innerHTML = "<b></b><i></i>"; card.firstElementChild!.textContent = names(row); return card; } });
  const [plate] = usePlate<HTMLDivElement>({ items: ".p-tab" });
  const all = useAttached<HTMLDivElement>((e) => { const ends = [list(e), plate(e)]; return () => ends.forEach((end) => end?.()); });
  return <div class="p-top" ref={all} id="top">{top.value.map((row) => <div key={row.id} class="p-tab" data-id={row.id} tabIndex={0}><i class="p-dot" /><span class="t cut">{row.name}</span></div>)}</div>;
}
function Tiles() {
  const [list] = useSort<HTMLDivElement>({ items: ".p-tile", axis: "both", id: (e) => e.dataset.id!, name: names, drop: (id, before) => put("tiles", id, before) });
  return <div class="p-tiles" ref={list} id="tiles">{tiles.value.map((row) => <button key={row.id} class="p-tile" data-id={row.id} data-lamp><i class="p-dot" /><span class="t">{row.name}</span></button>)}</div>;
}
function Menu() {
  const [plate] = usePlate<HTMLDivElement>({ items: "button", kind: "silver" });
  return <div class="p-menu" ref={plate} id="menu">{["New tab", "New window", "New Ghost window", "History", "Downloads", "Print", "Settings"].map((name, i) => <button key={name} disabled={i === 5}>{name}<kbd>Ctrl {name[0]}</kbd></button>)}</div>;
}
function Pane() {
  const box = useRef<HTMLDivElement>(null);
  const ref = useAttached<HTMLDivElement>((e) => target(e, {
    name: "Right half of the page",
    over: (x, _y, { width }) => (split.value = x < width / 2 ? "left" : "right"), leave: () => (split.value = ""),
    land: () => box.current?.getBoundingClientRect(), drop: () => true,
  }));
  return <div class="p-pane" ref={ref} id="pane" data-drop="all"><div ref={box} class="p-half" data-side={split.value} /><p class="second">Drop a tab here</p></div>;
}
function Cards() {
  const ref = useAttached<HTMLDivElement>((e) => { const end = tilt(e); const press = (p: PointerEvent) => ripple(e, p); e.addEventListener("pointerdown", press); return () => (end(), e.removeEventListener("pointerdown", press)); });
  return <div class="p-cards"><div class="p-big" ref={ref} data-lamp id="big"><b>Leans and ripples</b><p class="second">A large card answers the hand.</p></div>{["Send", "Change", "Keep", "Open", "Share"].map((n) => <button key={n} class="p-key" data-lamp>{n}</button>)}</div>;
}
const set = (key: string, value: string) => mock.post({ id: 0, area: "settings", args: { cmd: "set", key, value } });
function App() {
  return (
    <div class="p-page">
      <header>
        <select aria-label="Theme" onChange={(e) => set("appearance.theme", e.currentTarget.value)}>{THEMES.map((t) => <option key={t.id} value={t.id}>{t.name}</option>)}</select>
        <select aria-label="Movement" value={String(settings.value["appearance.life"] ?? "full")} onChange={(e) => set("appearance.life", e.currentTarget.value)}><option>full</option><option>calm</option><option>off</option></select>
        <button class="p-key" data-lamp onClick={() => (side.value = [...side.value].sort(() => Math.random() - 0.5))} id="mix">Mix the list</button>
      </header>
      <Top /><Side /><main><Pane /><Tiles /><Cards /></main><Menu />
    </div>
  );
}
connect(mock);
await start();
render(<App />, document.getElementById("app")!);
