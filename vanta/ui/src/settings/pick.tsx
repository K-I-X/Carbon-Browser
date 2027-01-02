// Theme, wallpaper, layout, the new tab page and how alive VANTA is: five separate choices, each shown in small. Pointing at
// one, or going through them with the arrows, puts it on the whole window; leaving takes it off; a click or Enter keeps it.
import type { ComponentChildren } from "preact";
import { useEffect, useRef } from "preact/hooks";
import { Swatch } from "../dial/Ring";
import { call } from "../bridge";
import { tell } from "../controls";
import { THEMES } from "../look/themes";
import { kept, settings, trial } from "../state/store";
import { Live, WALLPAPERS } from "../wallpaper";
import { attempt, defOf, keep, now, same, type Values } from "./change";
import "./pick.css";

export interface Look {
  id: string;
  name: string;
  about: string;
  values: Values;
  /** What to put on while trying it, when that is more than what is saved. */
  show?: Values;
  /** Chosen by asking for it, which saves it too. */
  ask?: () => Promise<unknown>;
  picture: ComponentChildren;
}
interface PickProps {
  label: string;
  looks: readonly Look[];
  /** `disc` for round ones, `words` without a picture, `lines` with what each does beside its name. */
  kind?: "disc" | "words" | "lines";
  labelledby?: string;
  /** Only keeps, without trying: for a choice that would move this very list from under the mouse. */
  still?: boolean;
}

export const chosen = (looks: readonly Look[]) => looks.find((l) => Object.entries(l.values).every(([key, value]) => same(now(key), value)));

export function Pick({ label, looks, kind, labelledby, still }: PickProps) {
  const box = useRef<HTMLDivElement>(null), on = chosen(looks), under = useRef("");
  // Leaving the page in the middle of trying puts everything back too.
  useEffect(() => () => attempt(null), []);
  const look = (l: Look, wait?: number) => still || attempt(l === on ? null : (l.show ?? l.values), wait);
  const say = (l: Look) => `${label}: ${l.name}`;
  const put = (l: Look) => l.ask ? tell(l.ask()) : void keep(l.values, { undo: true, words: say(l) });
  const keyDown = (e: KeyboardEvent) => {
    const by = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key], all = [...box.current!.querySelectorAll<HTMLElement>("button")], at = all.indexOf(document.activeElement as HTMLElement);
    const to = by ? all[(at + by + all.length) % all.length] : e.key === "Home" ? all[0] : e.key === "End" ? all.at(-1)
      // Escape first puts back what was worn; only the next one closes what this stands in.
      : e.key === "Escape" && trial.value ? all.find((b) => b.ariaChecked === "true") : undefined;
    if (!to) return;
    e.preventDefault();
    e.stopPropagation();
    to.focus();
  };
  return (
    <div
      class="p-pick" role="radiogroup" aria-label={labelledby ? undefined : label} aria-labelledby={labelledby} data-kind={kind} ref={box} onKeyDown={keyDown}
      onPointerLeave={() => ((under.current = ""), attempt(null, 90))} onFocusOut={(e) => !e.currentTarget.contains(e.relatedTarget as Node) && attempt(null)}
    >
      {looks.map((l, i) => (
        <button
          key={l.id} type="button" role="radio" class="p-look" aria-checked={l === on} aria-label={`${l.name}. ${l.about}`} tabIndex={l === on || (!on && i === 0) ? 0 : -1}
          // Moved there, not only lying there when the list opens under the mouse.
          onPointerMove={(e) => e.pointerType !== "touch" && under.current !== l.id && ((under.current = l.id), look(l, 70))}
          onFocus={(e) => e.currentTarget.matches(":focus-visible") && look(l)}
          onClick={() => put(l)}
        >
          {l.picture}
          <span data-words={l.name}>{l.name}</span>
          {kind === "lines" && <small>{l.about}</small>}
        </button>
      ))}
    </div>
  );
}

const light = () => matchMedia("(prefers-color-scheme: light)").matches;
/** `key`: which theme is chosen here. While VANTA follows Windows that is the one for now. */
export const themes = (key = kept.value["appearance.followWindows"] ? (light() ? "appearance.dayTheme" : "appearance.nightTheme") : "appearance.theme", size = 56): Look[] =>
  THEMES.map((t) => ({ id: t.id, name: t.name, about: t.about, values: { [key]: t.id }, show: { "appearance.followWindows": false, "appearance.theme": t.id }, picture: <Swatch of={t} size={size} /> }));

/** Only what the setting allows. A person's own picture or video asks for the file, each time it is picked. */
export const wallpapers = (): Look[] => {
  const kind = defOf("appearance.wallpaper")?.kind, allowed = kind?.type === "choice" ? kind.options.map((o) => o.value) : [], file = String(settings.value["appearance.wallpaperFile"] ?? "");
  return WALLPAPERS.filter((w) => allowed.includes(w.id)).map((w) => {
    const look: Look = { id: w.id, name: w.name, about: w.about, values: { "appearance.wallpaper": w.id }, picture: <i class="p-small"><Live id={w.id} /></i> };
    if (w.kind !== "picture" && w.kind !== "video") return look;
    const video = w.kind === "video", there = !!file && /\.(mp4|webm)$/.test(file) === video;
    return { ...look, ask: () => call("settings", { cmd: "pickWallpaper", video }), show: there ? look.values : {}, picture: <i class="p-small">{there && <Live id={w.id} source={file} />}</i> };
  });
};

/** A window in small: the tabs, the page, and what is on it. */
const Mini = ({ side, top, children }: { side?: number; top?: boolean; children?: ComponentChildren }) => (
  <i class="p-small p-mini"><svg viewBox="0 0 84 50" aria-hidden="true">
    {top && <path class="bar" d="M0 0h84v9H0z" />}
    {side && <path class="bar" d={`M0 0h${side}v50H0z`} />}
    {top && <path class="tab" d="M5 3h16v3H5z" />}
    {side && <path class="tab" d={`M3 9h${side - 6}v4H3zM3 16h${side - 6}v2H3zM3 21h${side - 6}v2H3z`} />}
    <rect class="page" x={(side ?? 0) + 3} y={top ? 11 : 3} width={78 - (side ?? 0)} height={top ? 36 : 44} rx="2" />
    {children}
  </svg></i>
);
export const layouts = (): Look[] => {
  const at = (side: string): Values => ({ "tabs.layout": "vertical", "tabs.side": side });
  return [
    { id: "top", name: "Along the top", about: "The way you know it", values: { "tabs.layout": "horizontal" }, picture: <Mini top /> },
    { id: "side", name: "Sidebar", about: "The names are always there", values: at("wide"), picture: <Mini side={26} /> },
    { id: "narrow", name: "Narrow", about: "Only the icons. It opens when you point at it", values: at("narrow"), picture: <Mini side={11} /> },
    { id: "clean", name: "Clean", about: "Only the page. Point at its edge for the tabs", values: at("hidden"), picture: <Mini /> },
  ];
};
const Dial = ({ y = 22 }: { y?: number }) => <path class="line" d={`M5 ${y + 12}Q42 ${y - 12} 79 ${y + 12}`} />;
export const arrangements = (): Look[] => [
  { id: "minimal", name: "Minimal", about: "The clock, the search field and the wallpaper", values: { "appearance.newTab": "minimal" }, picture: <Mini><path class="tab" d="M34 9h16v4H34z" /><Dial y={24} /><path class="tab" d="M24 31h36v6H24z" /></Mini> },
  { id: "productive", name: "Productive", about: "Smaller clock, with your favourites and widgets below", values: { "appearance.newTab": "productive" }, picture: <Mini><Dial y={14} /><path class="tab" d="M24 19h36v5H24zM14 29h17v14H14zM33 29h17v14H33zM52 29h17v14H52z" /></Mini> },
];
export const lives: readonly Look[] = ([["full", "Full", "Light follows the pointer, things have weight"], ["calm", "Calm", "It answers, without extras"], ["off", "Off", "Everything changes at once"]] as const)
  .map(([id, name, about]) => ({ id, name, about, values: { "appearance.life": id }, picture: null }));
