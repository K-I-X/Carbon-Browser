// For us, not for the product: every control in every state and theme, at http://localhost:5300/gallery.html. The build
// starts from index.html, so this never gets into it. `?theme=glacier` and `?only=states` are for taking pictures.
import { signal } from "@preact/signals";
import { render, type ComponentChildren } from "preact";
import { useLayoutEffect, useRef, useState } from "preact/hooks";
import { call, connect } from "../bridge";
import { ICONS, type IconName } from "../icons/icons";
import { dress, theme, trying, wish } from "../look/look";
import { colours, isDark, type Theme } from "../look/theme";
import { THEMES } from "../look/themes";
import { Mark } from "../dial/Mark";
import { watchLayout } from "../layout";
import { mock } from "../mock/host";
import { settings, start } from "../state/store";
import { ask, Answers, Choice, contextMenu, Empty, Field, Icon, IconKey, Key, List, MenuKey, openDialog, openPopover, Progress, Search, Select, ShortcutField, SiteIcon, Slider, Switch, Tick, toast, type Items } from ".";
import "./gallery.css";

connect(mock);
watchLayout();
await start();
const from = new URLSearchParams(location.search);
const set = (key: string, value: string | number | boolean) => call("settings", { cmd: "set", key, value });
for (const [key, value] of from) if (key.includes(".")) await set(key, value === "true" ? true : value === "false" ? false : isNaN(Number(value)) || key === "appearance.rows" ? value : Number(value));
if (from.has("theme")) await set("appearance.theme", from.get("theme")!);
const only = from.get("only");

// A state is a pseudo-class, which a page can't switch on. So every rule with one gets a twin with a class.
function twins() {
  const made: string[] = [];
  const walk = (rules: CSSRuleList) => {
    for (const rule of rules) {
      if (rule instanceof CSSStyleRule && /:(hover|active|focus-visible|focus-within|focus)\b/.test(rule.selectorText) && !rule.selectorText.includes("data-focus"))
        made.push(rule.cssText.replace(/:(hover|active|focus-visible|focus-within|focus)\b/g, (_, s) => `.is-${s.startsWith("focus") ? "focus" : s}`));
      else if (rule instanceof CSSLayerBlockRule) walk(rule.cssRules);
    }
  };
  for (const sheet of document.styleSheets) walk(sheet.cssRules);
  const style = document.createElement("style");
  style.textContent = `@layer controls { ${made.join("\n")} .is-focus { outline: 1.5px solid var(--point); outline-offset: 2px } .v-line.is-focus.is-focus, .v-field.is-focus { outline: 0 } }`;
  document.head.append(style);
}

const STATES = ["Rest", "Hover", "Pressed", "Focused", "On", "Disabled"] as const;
const CLASS = { Hover: "is-hover", Pressed: "is-active", Focused: "is-focus" } as Record<string, string>;
const nothing = () => {};

/** Puts the state's class on the control itself. */
function As({ state, at, children }: { state: string; at?: string; children: ComponentChildren }) {
  const box = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const name = CLASS[state];
    if (name) for (const e of box.current!.querySelectorAll(at ?? ":scope > *")) e.classList.add(name, ...(state === "Pressed" ? ["is-hover"] : []));
  });
  return <div class="g-two" ref={box}>{children}</div>;
}

const LINES: [string, (state: string) => ComponentChildren, string?][] = [
  ["Icon key", (s) => <IconKey icon="star" label="Bookmark" keys="Ctrl+D" pressed={s === "On" || undefined} disabled={s === "Disabled"} />],
  ["Main key", (s) => s !== "On" && <Key look="main" disabled={s === "Disabled"}>Send request</Key>],
  ["Key", (s) => s !== "On" && <Key icon="edit" disabled={s === "Disabled"}>Change</Key>],
  ["Quiet key", (s) => s !== "On" && <Key look="quiet" disabled={s === "Disabled"}>Don't send</Key>],
  ["Danger", (s) => s !== "On" && <><Key danger disabled={s === "Disabled"}>Delete</Key><Key look="main" danger disabled={s === "Disabled"}>Delete</Key></>],
  ["Switch", (s) => <>{s !== "On" && <Switch label="a" on={false} onChange={nothing} disabled={s === "Disabled"} />}<Switch label="b" on onChange={nothing} disabled={s === "Disabled"} /></>],
  ["Tick box", (s) => <>{s !== "On" && <Tick label="a" on={false} onChange={nothing} disabled={s === "Disabled"} />}<Tick label="b" on onChange={nothing} disabled={s === "Disabled"} /><Tick label="c" on="mixed" onChange={nothing} disabled={s === "Disabled"} /></>],
  ["Choice", (s) => <Choice label="Rows" options={["24", "28"]} value="28" onChange={nothing} disabled={s === "Disabled"} />, "button:first-child"],
  ["Slider", (s) => <Slider label="Amount" width={160} value={s === "On" ? 80 : 40} min={0} max={100} step={2.5} onInput={nothing} disabled={s === "Disabled"} />],
  ["Select", (s) => <Select label="Time" width={150} options={["30 minutes"]} value="30 minutes" onChange={nothing} disabled={s === "Disabled"} />],
  ["Field", (s) => <Field label="Search" icon="search" width={170} value={s === "On" ? "motion" : ""} placeholder="Search settings" disabled={s === "Disabled"} />, ".v-field"],
  ["Shortcut", (s) => <ShortcutField label="New tab" value={s === "On" ? null : "Ctrl+Shift+T"} onChange={nothing} disabled={s === "Disabled"} />],
  ["Link", (s) => s !== "On" && s !== "Disabled" && <a class="link" href="#">What is shared</a>],
];

const States = () => (
  <table class="g-states">
    <thead><tr><th />{STATES.map((s) => <th key={s}>{s}</th>)}</tr></thead>
    <tbody>
      {LINES.map(([name, draw, at]) => (
        <tr key={name}><th scope="row">{name}</th>{STATES.map((s) => <td key={s}><As state={s} at={at}>{draw(s)}</As></td>)}</tr>
      ))}
    </tbody>
  </table>
);

const ZOOM = signal(110);
const zoomRow = (
  <>
    <Icon name="search" /><span style={{ flex: 1, marginLeft: "7px" }}>Zoom</span>
    <IconKey icon="minimize" label="Smaller" onClick={() => (ZOOM.value -= 10)} />
    <Percent />
    <IconKey icon="plus" label="Larger" onClick={() => (ZOOM.value += 10)} />
    <IconKey icon="fullscreen" label="Full screen" />
  </>
);
function Percent() {
  return <span style={{ width: "44px", textAlign: "center" }}>{ZOOM.value}%</span>;
}
const bookmarks = signal(true);
const said = (what: string) => () => toast(what);
const MENU = (): Items => [
  { label: "New tab", icon: "plus", keys: "Ctrl+T", run: said("New tab") },
  { label: "New window", icon: "window", keys: "Ctrl+N", run: said("New window") },
  { label: "New Ghost window", icon: "ghost", keys: "Ctrl+Shift+N", run: said("New Ghost window") },
  "-",
  { label: "History", icon: "history", keys: "Ctrl+H", run: said("History") },
  { label: "Show bookmarks", on: bookmarks.value, icon: "bookmark", run: () => (bookmarks.value = !bookmarks.value) },
  { label: "Downloads", icon: "download", keys: "Ctrl+J", off: true },
  { label: "Extensions", icon: "extension", items: [{ label: "Reader", run: said("Reader") }, { label: "More", items: [{ label: "Deep", run: said("Deep") }, { label: "Deeper still, and with a rather long name that has to be cut somewhere sensible", run: nothing }] }] },
  "-",
  { label: "Zoom", row: zoomRow },
  { label: "Find on page", icon: "find", keys: "Ctrl+F", run: said("Find on page") },
  { label: "Print", icon: "print", keys: "Ctrl+P", run: said("Print") },
  "-",
  { label: "Move to folder", icon: "folder", items: ["--f1", "--f2", "--f3", "--f4", "--f5", "--f6", "--f7"].map((c, i) => ({ label: ["Deep field", "Cameras", "La Palma", "Work", "مشاريع", "研究", "🍞 Bread"][i]!, icon: "folder" as const, color: `var(${c})`, run: nothing })) },
  { label: "Settings", icon: "settings", keys: "Ctrl+Comma", run: said("Settings") },
  { label: "Clear everything", icon: "trash", danger: true, run: () => void ask({ title: "Clear all history?", text: "Everything VANTA remembers about where you have been is deleted. This can't be undone.", yes: "Clear history", danger: true, remember: "Cookies too" }).then((a) => toast(JSON.stringify(a))) },
];

const NAMES = ["Ten days on an empty patch of sky", "", "صفحة طويلة عن النجوم والمجرات البعيدة", "🔭 Deep field 🌌", "Donaudampfschifffahrtselektrizitätenhauptbetriebswerkbauunterbeamtengesellschaft", "Hire a 300 mm f/2.8", "天文学の歴史"];
const ROWS = Array.from({ length: 5000 }, (_, i) => ({ id: String(i), title: i % 50 ? `${i}. ${NAMES[i % NAMES.length]}` : `Day ${i / 50 + 1}`, heading: i % 50 === 0 }));

function Live() {
  const [see, setSee] = useState(35), [corner, setCorner] = useState(7), [speed, setSpeed] = useState(1), [zoom, setZoom] = useState(100);
  const [rows, setRows] = useState("32"), [amount, setAmount] = useState("full"), [time, setTime] = useState("30"), [words, setWords] = useState(""), [home, setHome] = useState("");
  const [keys, setKeys] = useState<string | null>("Ctrl+Shift+T"), [on, setOn] = useState(true), [load, setLoad] = useState(0.36);
  return (
    <div class="g-live">
      <section>
        <h2>Menus and messages</h2>
        <div class="g-row">
          <MenuKey icon="menu" label="Menu" items={MENU} wish={{ align: "end" }} />
          <Key onClick={(e) => openPopover(e.currentTarget, "About this site", () => <><h3 style={{ font: "var(--section)" }}>meridian.press</h3><p class="second">The connection is private.</p><div class="g-row"><Switch label="Blocking" on={bookmarks.value} onChange={(v) => (bookmarks.value = v)} /><Select label="Camera" options={["Ask", "Allow", "Never"]} value="Ask" onChange={nothing} /></div></>)}>Popover</Key>
          <Key onClick={() => openDialog("Rename this tab", (close) => <><Field label="Name" value="Deep field" autofocus /><Select label="Folder" options={["No folder", "Cameras", "La Palma"]} value="No folder" onChange={nothing} /><Answers><Key look="main" onClick={close}>Rename</Key><Key look="quiet" onClick={close}>Cancel</Key></Answers></>)}>Dialog</Key>
          <Key onClick={() => toast({ text: "Closed 3 duplicate tabs", note: "freed 410 MB", icon: "copy", action: { label: "Undo", run: said("They are back") } })}>Toast</Key>
          <Key onClick={() => toast({ text: "That tab is closed.", bad: true, icon: "warning" })}>Error</Key>
          <IconKey icon="back" label="Back" keys="Alt+Left" /><IconKey icon="forward" label="Forward" keys="Alt+Right" /><IconKey icon="reload" label="Reload" keys="Ctrl+R" />
        </div>
        <div class="g-target" tabIndex={0} role="button" aria-label="Right-click here" onContextMenu={(e) => contextMenu(e, MENU(), "Page")}>Right-click here</div>
        <h2>A setting</h2>
        {([
          ["See-through", "How much of the material you see", <Slider aria-labelledby="g-See-through" width={240} value={see} min={0} max={100} step={1} onInput={setSee} say={(v) => `${v}%`} />, `${see}%`],
          ["Page corners", "0 is square, and gives the page every pixel", <Slider aria-labelledby="g-Page corners" width={240} value={corner} min={0} max={16} step={1} onInput={setCorner} onDone={(v) => set("appearance.corners", v)} />, `${corner} px`],
          ["Movement", "1 is normal speed", <Slider aria-labelledby="g-Movement" width={240} value={speed} min={0.5} max={2} step={0.25} onInput={setSpeed} onDone={(v) => set("appearance.speed", v)} />, String(speed)],
          ["Page zoom", "The size of every website", <Slider aria-labelledby="g-Page zoom" width={240} value={zoom} min={25} max={500} step={5} onInput={setZoom} />, `${zoom}%`],
        ] as const).map(([name, about, control, value]) => <div class="g-setting" key={name}><div><span id={`g-${name}`}>{name}</span><p class="second">{about}</p></div>{control}<output>{value}</output></div>)}
        <div class="g-setting"><div><span id="g-rows">Size of tabs and lists</span><p class="second">Compact also makes the icons of tabs smaller</p></div><Choice aria-labelledby="g-rows" options={[{ value: "28", label: "Compact" }, { value: "32", label: "Normal" }, { value: "36", label: "Roomy" }]} value={rows} onChange={(v) => (setRows(v), set("appearance.rows", v))} /></div>
        <div class="g-setting"><div><span id="g-life">How alive VANTA is</span><p class="second">Light, weight and movement</p></div><Choice aria-labelledby="g-life" options={[{ value: "full", label: "Full" }, { value: "calm", label: "Calm" }, { value: "off", label: "Off" }]} value={amount} onChange={(v) => (setAmount(v), set("appearance.life", v))} /></div>
        <div class="g-setting"><div><span id="g-sleep">Sleep tabs out of use</span><p class="second">After this long</p></div><Select aria-labelledby="g-sleep" width={200} options={[...Array(40)].map((_, i) => ({ value: String((i + 1) * 5), label: `${(i + 1) * 5} minutes` }))} value={time} onChange={setTime} /></div>
        <div class="g-setting"><div><span id="g-site">Follow the site's colour</span><p class="second">Tints the top bar with the page in front</p></div><Switch aria-labelledby="g-site" on={on} onChange={setOn} /></div>
        <div class="g-setting"><div><span>New tab</span><p class="second">Press it, then the keys</p></div><ShortcutField label="New tab" value={keys} onChange={setKeys} /></div>
      </section>
      <section>
        <h2>Fields and progress</h2>
        <Search label="Search settings" placeholder="Search settings" value={words} onInput={setWords} />
        <Field label="Home page" placeholder="example.com" value={home} onDone={setHome} wrong={home && !home.includes(".") ? "An address has a dot in it, like example.com." : undefined} />
        <Tick on={on} onChange={setOn}>Also on other devices</Tick>
        <Progress label="Loading" value={load} marks={[0.33, 0.66, 1]} />
        <Progress label="Unknown" value={null} />
        <div class="g-row"><Key onClick={() => setLoad((load + 0.17) % 1.1)}>Go on</Key><Key look="quiet" onClick={() => setLoad(0)}>Back to nothing</Key></div>
        <h2>5,000 lines</h2>
        <div class="g-list"><List label="History" items={ROWS} id={(r) => r.id} words={(r) => r.title} heading={(r) => r.heading} onOpen={(r) => toast(r.title)} onMenu={(r, e) => contextMenu(e, [{ label: "Open", run: said(r.title) }, { label: "Delete", danger: true, run: nothing }], r.title)} line={(r) => r.heading ? r.title : <><SiteIcon src={Number(r.id) % 3 ? null : "/missing.png"} /><span class="cut" dir="auto">{r.title}</span><small class="second" style={{ marginLeft: "auto" }}>21:14</small></>} /></div>
      </section>
      <section>
        <Empty icon="download" title="Nothing downloaded yet" action={<Key icon="folder">Open the folder</Key>}>Files you save from the web show up here, newest first.</Empty>
      </section>
    </div>
  );
}

function Swatch({ of }: { of: Theme }) {
  const box = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => dress(box.current!, colours(of, { ...wish.value, glass: 0 }), isDark(of)), [of, wish.value]);
  return (
    <div class="g-theme" ref={box} onPointerEnter={() => (trying.value = of)} onPointerLeave={() => (trying.value = null)}>
      <div class="g-row"><Mark size={17} flat /><b>{of.name}</b><span style={{ flex: 1 }} /><IconKey icon="star" label="On" pressed /><IconKey icon="download" label="Downloads" /></div>
      <p class="second">{of.about}</p>
      <div class="g-row"><Key look="main" onClick={() => set("appearance.theme", of.id)}>Wear it</Key><Key>Change</Key><Key look="quiet">Cancel</Key></div>
      <div class="g-row"><Switch label="a" on={false} onChange={nothing} /><Switch label="b" on onChange={nothing} /><Tick label="c" on onChange={nothing} /><Tick label="d" on={false} onChange={nothing} /><Choice label="e" options={["24", "28"]} value="28" onChange={nothing} /></div>
      <Slider label="f" width="100%" value={40} min={0} max={100} step={2.5} onInput={nothing} />
      <Field label="g" icon="search" value="" placeholder="Search settings" />
      <div class="g-menu">
        <button class="v-line"><Icon name="print" /><span class="cut">Print</span><kbd>Ctrl P</kbd></button>
        <button class="v-line is-focus"><Icon name="gauge" /><span class="cut">Pulse</span><kbd>Ctrl Shift P</kbd></button>
        <button class="v-line" disabled><Icon name="warning" /><span class="cut">Restore</span></button>
      </div>
      <div class="g-row" style={{ gap: "6px" }}>{["--f1", "--f2", "--f3", "--f4", "--f5", "--f6", "--f7"].map((c) => <span key={c} style={{ color: `var(${c})` }}><Icon name="folder" /></span>)}<span style={{ color: "var(--warn)" }}><Icon name="warning" /></span><span style={{ color: "var(--bad)" }}>Bad</span><span style={{ color: "var(--good)" }}>Good</span></div>
    </div>
  );
}

const Part = ({ name, children }: { name: string; children: ComponentChildren }) => (only && only !== name ? null : <>{children}</>);
render(
  <div class="g scroll">
    <header>
      <h1>Every control, every state</h1><span style={{ flex: 1 }} />
      <Select label="Theme" width={150} options={THEMES.map((t) => ({ value: t.id, label: t.name }))} value={theme.value.id} onChange={(v) => set("appearance.theme", v)} />
      <Picks />
    </header>
    <Part name="states"><States /></Part>
    <Part name="live"><Live /></Part>
    <Part name="themes"><div class="g-themes">{THEMES.map((t) => <Swatch key={t.id} of={t} />)}</div></Part>
    <Part name="icons"><div class="g-icons">{(Object.keys(ICONS) as IconName[]).map((name) => <span key={name}><Icon name={name} />{name}</span>)}</div></Part>
  </div>,
  document.getElementById("app")!,
);
twins();

function Picks() {
  const is = (key: string, value: unknown) => settings.value[key] === value;
  return (
    <>
      <Tick on={is("accessibility.motion", "less")} onChange={(v) => set("accessibility.motion", v ? "less" : "system")}>Calm</Tick>
      <Tick on={is("accessibility.contrast", "more")} onChange={(v) => set("accessibility.contrast", v ? "more" : "system")}>Contrast</Tick>
    </>
  );
}
