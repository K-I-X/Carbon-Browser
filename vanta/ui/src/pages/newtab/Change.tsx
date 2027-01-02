// "Change this page": theme, wallpaper, layout and arrangement as four separate choices, tried on the real window by pointing.
import { signal } from "@preact/signals";
import { useEffect, useLayoutEffect, useRef, useState } from "preact/hooks";
import { Choice, IconKey, Slider, Tick } from "../../controls";
import { body, PANEL } from "../../motion";
import { kept, settings } from "../../state/store";
import { attempt, keep, set } from "../../settings/change";
import { arrangements, layouts, lives, Pick, themes, wallpapers } from "../../settings/pick";
import { wallpaperOf } from "../../wallpaper";
import { place, standing } from "./Board";
import { optionsOf, withOption } from "./options";
import { widgets } from "./widgets";

/** The panel is open. Ctrl+K and the settings open it too. */
export const changing = signal(false);
type Part = "theme" | "wallpaper" | "layout" | "page";

/** The parts of the wallpaper that is chosen: shown while they move, saved when they rest. */
export function Tuning() {
  const id = String(kept.value["appearance.wallpaper"] ?? "metal"), key = "appearance.wallpaperOptions", { options } = wallpaperOf(id), now = optionsOf(settings.value[key], id);
  if (!options.length) return null;
  const lines = (part: string, value: number) => withOption(kept.value[key], id, part, value === options.find((o) => o.key === part)!.value ? null : value);
  return (
    <div class="n-tuning">
      {options.map((o) => (
        <label key={o.key}><span>{o.name}</span>
          <Slider label={o.name} width={132} min={o.min} max={o.max} step={(o.max - o.min) / 20} value={now[o.key] ?? o.value} say={(v) => `${Math.round(((v - o.min) / (o.max - o.min)) * 100)}%`} onInput={(v) => attempt({ [key]: lines(o.key, v) })} onDone={(v) => void keep({ [key]: lines(o.key, v) }, {})} />
        </label>
      ))}
    </div>
  );
}

export function Change() {
  const box = useRef<HTMLDivElement>(null), [part, show] = useState<Part>("theme"), from = useRef<Element | null>(null);
  const open = changing.value;
  useLayoutEffect(() => {
    if (!open) return;
    from.current = document.activeElement;
    body(box.current!).jump({ y: 40, opacity: 0 }).to({ y: 0, opacity: 1 }, PANEL);
    box.current!.querySelector<HTMLElement>("[aria-checked=true]")?.focus({ preventScroll: true });
    return () => attempt(null);
  }, [open]);
  // It belongs to this page: gone with it.
  useEffect(() => () => void (changing.value = false), []);
  if (!open) return null;
  const close = () => {
    changing.value = false;
    requestAnimationFrame(() => document.querySelector<HTMLElement>(".n-change")?.focus({ preventScroll: true }));
  };
  const on = standing().map((p) => p.id);
  return (
    <section class="n-panel" ref={box} role="dialog" aria-label="Change this page" data-lamp="rim" onKeyDown={(e) => e.key === "Escape" && (e.stopPropagation(), close())}>
      <header>
        <Choice label="What to change" value={part} onChange={show} options={[{ value: "theme", label: "Theme" }, { value: "wallpaper", label: "Wallpaper" }, { value: "layout", label: "Layout" }, { value: "page", label: "This page" }]} />
        <p class="second">Point at one to try it, click to keep it.</p>
        <IconKey icon="close" label="Close" size="small" onClick={close} />
      </header>
      <div class="n-choices scroll">
        {part === "theme" && <Pick label="Theme" kind="disc" looks={themes()} />}
        {part === "wallpaper" && <><Pick label="Wallpaper" looks={wallpapers()} /><Tuning /></>}
        {part === "layout" && <Pick label="Layout" looks={layouts()} />}
        {part === "page" && (
          <div class="n-parts">
            <Pick label="New tab page" looks={arrangements()} />
            <fieldset><legend>Widgets</legend>{widgets.value.map((w) => <Tick key={w.id} on={on.includes(w.id)} disabled={settings.value["appearance.newTab"] !== "productive"} onChange={(wanted) => void place(w.id, wanted)}>{w.name}</Tick>)}</fieldset>
            <fieldset><legend>On every page</legend><Tick on={settings.value["appearance.clock"] !== false} onChange={(wanted) => void set("appearance.clock", wanted)}>The clock</Tick></fieldset>
            <div class="n-life"><h3>How alive VANTA is</h3><Pick label="How alive VANTA is" kind="words" looks={lives} /></div>
          </div>
        )}
      </div>
    </section>
  );
}
