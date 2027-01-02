// One setting: its words at the left, its control at the right, made from what the program says about it.
import type { ComponentChildren, FunctionComponent } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";
import type { Def } from "../api/gen/Def";
import type { Engine } from "../api/gen/Engine";
import { Choice, contextMenu, Field, IconKey, Key, Select, Slider, Switch, tell, toast, type Items } from "../controls";
import { allEngines } from "../address/find";
import { call } from "../bridge";
import { settings } from "../state/store";
import { attempt, isDefault, keep, reset, set } from "./change";
import { Color } from "./Color";
import { Engines } from "./Engines";
import { Keys } from "./Keys";
import { Secrets } from "./Secrets";
import { arrangements, layouts, lives, Pick, themes, wallpapers } from "./pick";
import { Levels, Rules } from "../blocking/Settings";
import { Tuning } from "../pages/newtab/Change";

interface ControlProps {
  def: Def;
  /** Ids of its words, for the control's name and description. */
  named: { "aria-labelledby": string; "aria-describedby"?: string };
}
const value = (def: Def) => settings.value[def.key] ?? def.default;
const save = (def: Def) => (to: unknown) => void set(def.key, to);

/** Where a few more places are needed than a control at the right has: below the words, over the whole width. */
const BELOW = new Set<Def["kind"]["type"]>(["list", "engines", "keys", "secrets"]);
/** Settings with a picture of each choice, which belongs to VANTA and can't come from the data. */
const OWN: Record<string, FunctionComponent<ControlProps>> = {
  "appearance.theme": ({ named }) => <Pick label="Theme" labelledby={named["aria-labelledby"]} kind="disc" looks={themes("appearance.theme", 68)} />,
  "appearance.dayTheme": ({ named }) => <Pick label="Theme for the day" labelledby={named["aria-labelledby"]} kind="disc" looks={themes("appearance.dayTheme")} />,
  "appearance.nightTheme": ({ named }) => <Pick label="Theme for the night" labelledby={named["aria-labelledby"]} kind="disc" looks={themes("appearance.nightTheme")} />,
  "appearance.wallpaper": ({ named }) => <><Pick label="Wallpaper" labelledby={named["aria-labelledby"]} looks={wallpapers()} /><Tuning /></>,
  "appearance.newTab": ({ named }) => <Pick label="New tab page" labelledby={named["aria-labelledby"]} looks={arrangements()} />,
  "tabs.layout": ({ named }) => <Pick label="Layout" labelledby={named["aria-labelledby"]} looks={layouts()} still />,
  "appearance.life": ({ named }) => <Pick label="How alive VANTA is" labelledby={named["aria-labelledby"]} kind="words" looks={lives} />,
  "blocking.level": Levels,
  "blocking.rules": ({ def, named }) => <Rules named={named} placeholder={def.kind.type === "list" ? def.kind.placeholder : ""} />,
};
/** Part of another one's control, or arranged by hand where it is used. */
export const HIDDEN = new Set(["appearance.wallpaperFile", "appearance.wallpaperOptions", "appearance.widgets", "tabs.side", "tabs.width", "general.toolbar", "general.sideKeys"]);
/** Means nothing while another setting is as it is. */
const NEEDS: Record<string, () => boolean> = {
  "appearance.theme": () => !settings.value["appearance.followWindows"],
  "appearance.dayTheme": () => !!settings.value["appearance.followWindows"],
  "appearance.nightTheme": () => !!settings.value["appearance.followWindows"],
  "appearance.accent": () => !!settings.value["appearance.ownAccent"],
  "startup.pages": () => settings.value["startup.open"] === "pages",
  "tabs.sleepAfter": () => settings.value["tabs.sleep"] !== false,
};
export const applies = (def: Def) => !HIDDEN.has(def.key) && (NEEDS[def.key]?.() ?? true);

function Lines({ def, named, placeholder }: ControlProps & { placeholder: string }) {
  const list = (value(def) as string[]) ?? [], [next, type] = useState(""), box = useRef<HTMLDivElement>(null);
  const add = () => {
    const text = next.trim();
    if (!text) return;
    type("");
    if (!list.includes(text)) void set(def.key, [...list, text]);
  };
  return (
    <div class="s-lines" ref={box} role="group" {...named}>
      {list.map((line) => <div key={line} class="s-item"><span class="cut" dir="auto">{line}</span><IconKey icon="close" size="small" label={`Remove ${line}`} onClick={() => (void set(def.key, list.filter((l) => l !== line)), box.current!.querySelector("input")!.focus())} /></div>)}
      <div class="s-add"><Field label={`Add to ${def.title}`} value={next} placeholder={placeholder} onInput={type} onKeyDown={(e) => e.key === "Enter" && !e.isComposing && add()} /><Key onClick={add} disabled={!next.trim()}>Add</Key></div>
    </div>
  );
}
function Scale({ def, named }: ControlProps) {
  const kind = def.kind as Extract<Def["kind"], { type: "number" }>, now = Number(value(def)), say = (v: number) => `${v}${kind.unit && (/^[%°×x]/.test(kind.unit) ? kind.unit : ` ${v === 1 ? kind.unit.replace(/s$/, "") : kind.unit}`)}`;
  return <div class="s-scale"><output>{say(now)}</output><Slider aria-labelledby={named["aria-labelledby"]} min={kind.min} max={kind.max} step={kind.step} value={now} say={say} onInput={(v) => attempt({ [def.key]: v })} onDone={(v) => void keep({ [def.key]: v }, {})} /></div>;
}
function Text({ def, named, placeholder }: ControlProps & { placeholder: string }) {
  return <Field {...named} value={String(value(def) ?? "")} placeholder={placeholder} width={280} onDone={(text) => void set(def.key, text.trim())} />;
}
function Control(props: ControlProps) {
  const { def, named } = props, { kind } = def, now = value(def), Own = OWN[def.key];
  if (Own) return <Own {...props} />;
  switch (kind.type) {
    case "toggle": return <Switch {...named} on={now === true} onChange={save(def)} />;
    case "choice": {
      const short = kind.options.length <= 3 && kind.options.reduce((n, o) => n + o.label.length, 0) < 34;
      return short ? <Choice {...named} options={kind.options} value={String(now)} onChange={save(def)} /> : <Select {...named} options={kind.options} value={String(now)} onChange={save(def)} width={230} />;
    }
    case "number": return <Scale {...props} />;
    case "text": return <Text {...props} placeholder={kind.placeholder} />;
    case "folder": return <div class="s-folder"><Text {...props} placeholder="Your Downloads folder" /><Key onClick={() => tell(call("settings", { cmd: "pickFolder", key: def.key }))}>Choose</Key></div>;
    case "color": return <Color value={String(now)} named={named} onInput={(v) => attempt({ [def.key]: v })} onDone={(v) => void keep({ [def.key]: v }, {})} />;
    case "list": return <Lines {...props} placeholder={kind.placeholder} />;
    case "engine": return <Select {...named} options={allEngines.value.map((e: Engine) => ({ value: e.id, label: e.name, note: e.keyword }))} value={String(now)} onChange={save(def)} width={230} />;
    case "engines": return <Engines own={(now as Engine[]) ?? []} save={(list) => set(def.key, list)} />;
    case "keys": return <Keys />;
    case "secrets": return <Secrets services={kind.services} has={(now as string[]) ?? []} />;
  }
}

export const linkTo = (def: Def) => `vanta://settings/${def.key.replace(".", "/")}`;
export function Row({ def, marked, lit }: { def: Def; marked?: ComponentChildren; lit?: boolean }) {
  const own = useRef<HTMLDivElement>(null), id = `s-${def.key.replace(".", "-")}`, below = BELOW.has(def.kind.type) || (def.key in OWN && def.key !== "appearance.life"), changed = !isDefault(def) && def.kind.type !== "keys" && def.kind.type !== "secrets";
  // Came here for this one: it is in view, has the keyboard, and shows for a moment that it is the one.
  useEffect(() => {
    if (!lit) return;
    own.current!.scrollIntoView({ block: "center" });
    own.current!.querySelector<HTMLElement>("[aria-checked=true], button, input, [tabindex='0']")?.focus({ preventScroll: true });
  }, [lit]);
  const back = () => void reset([def.key], `${def.title} is as it was`);
  const menu = (): Items => [
    { label: "Copy a link to this setting", icon: "link", run: () => void navigator.clipboard.writeText(linkTo(def)).then(() => toast({ text: "Link copied", icon: "check", name: "copied" }), () => toast({ text: "Windows didn't let VANTA copy this.", bad: true, icon: "warning" })) },
    { label: "Reset", icon: "reset", off: isDefault(def), run: back },
  ];
  return (
    <div class="s-row" ref={own} id={id} data-below={below || undefined} data-lit={lit || undefined} onContextMenu={(e) => !(e.target as Element).closest("input") && contextMenu(e, menu(), def.title)}>
      <div class="s-words">
        <h3 id={`${id}-t`}>{marked ?? def.title}</h3>
        <p id={`${id}-d`}>{def.description}{def.restart && " It takes effect after VANTA starts again."}</p>
      </div>
      {/* Its room is always there, so nothing moves when it appears. */}
      <IconKey icon="reset" size="small" class="s-reset" label={`Reset ${def.title}`} data-off={!changed || undefined} tabIndex={changed ? 0 : -1} aria-hidden={!changed} onClick={back} />
      <div class="s-control"><Control def={def} named={{ "aria-labelledby": `${id}-t`, "aria-describedby": `${id}-d` }} /></div>
    </div>
  );
}
