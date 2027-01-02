// `vanta://settings/<section>/<setting>`: every setting the program has, on the page and under the heading it names.
import { useEffect, useRef, useState } from "preact/hooks";
import type { Def } from "../api/gen/Def";
import type { Tab } from "../api/gen/Tab";
import { ask, Empty, Key, Search } from "../controls";
import { Mark } from "../dial/Mark";
import { Swatch } from "../dial/Ring";
import { theme, worn } from "../look/look";
import { contrast } from "../look/theme";
import { Frame, goTo } from "../pages/own";
import { boot, kept } from "../state/store";
import { canUndo, defs, isDefault, reset, undo } from "./change";
import { findSettings } from "./find";
import { applies, Row } from "./Row";
import { addSection, sectionOf, sections } from "./sections";
import "./settings.css";

/** What the settings of one page are reset to, and what it says before. */
async function resetPage(list: readonly Def[], title: string) {
  const changed = list.filter((d) => !isDefault(d)), few = changed.slice(0, 4).map((d) => d.title).join(", ");
  const text = `${changed.length === 1 ? "One setting is" : `${changed.length} settings are`} different from how VANTA came: ${few}${changed.length > 4 ? " and more" : ""}.`;
  if ((await ask({ title, text, yes: "Reset", danger: true })).yes) void reset(changed.map((d) => d.key), changed.length === 1 ? "One setting reset" : `${changed.length} settings reset`);
}
const Marked = ({ text, marks }: { text: string; marks: [number, number][] }) => {
  let at = 0;
  return <>{marks.map(([a, b]) => [text.slice(at, a), <b key={a}>{text.slice(a, (at = b))}</b>])}{text.slice(at)}</>;
};
const Groups = ({ list, lit }: { list: readonly Def[]; lit?: string }) => (
  <>{[...Map.groupBy(list, (d) => d.group)].map(([group, rows]) => (
    <section key={group} class="s-group"><h2>{group}</h2>{rows.map((def) => <Row key={def.key} def={def} lit={def.key === lit} />)}</section>
  ))}</>
);

function Worn() {
  const now = worn.value, t = theme.value, ratio = (a: string, b: string) => `${contrast(a as `#${string}`, b as `#${string}`).toFixed(1)} : 1`;
  return (
    <div class="s-worn">
      <Swatch of={t} size={132} />
      <h2>{t.name}</h2><p>{t.about}</p>
      <dl><dt>Words on the page</dt><dd>{ratio(now.ink, now.page)}</dd><dt>Quieter words</dt><dd>{ratio(now.ink2, now.page)}</dd><dt>Words on what is chosen</dt><dd>{ratio(now.onPlate, now.plateLow)}</dd></dl>
      <p>4.5 to 1 is enough to read comfortably.</p>
    </div>
  );
}

export function SettingsPage({ tab, rest }: { tab: Tab; rest: string[] }) {
  const all = sections.value, now = all.find((s) => s.id === rest[0]) ?? all[0], [text, type] = useState(""), box = useRef<HTMLDivElement>(null);
  const lit = rest[1] ? `${rest[0]}.${rest[1]}` : undefined;
  // A link to a setting wins over what was being looked for.
  useEffect(() => type(""), [tab.url]);
  // To the top, unless a row that was asked for has just brought itself into view.
  useEffect(() => void ((lit && !text) || box.current?.querySelector(".o-main")?.scrollTo({ top: 0 })), [now?.id, !text]);
  useEffect(() => {
    const keys = (e: KeyboardEvent) => {
      if (!box.current?.checkVisibility() || (e.target as Element).closest?.("input, [role=dialog]")) return;
      if (e.ctrlKey && !e.shiftKey && !e.altKey && e.key.toLowerCase() === "z" && canUndo.peek()) void undo();
      else if (e.key === "/" && !e.ctrlKey && !e.altKey) box.current.querySelector<HTMLElement>(".o-nav input")?.focus();
      else return;
      e.preventDefault();
    };
    addEventListener("keydown", keys);
    return () => removeEventListener("keydown", keys);
  }, []);
  if (!now) return null;
  void kept.value;
  const found = text.trim() ? findSettings(defs.value.filter(applies), text) : null;
  const own = defs.value.filter((d) => d.section === now.id), list = own.filter((d) => applies(d) || d.key === lit), { body: Body } = now;
  const back = <Key look="quiet" icon="undo" disabled={!canUndo.value} data-tip="Takes back the last change" data-keys="Ctrl Z" onClick={() => void undo()}>Undo</Key>;
  return (
    <div class="s-page" ref={box}>
      <Frame
        title="Settings" sections={all} now={found ? null : now.id} go={(id) => (type(""), goTo(tab, `vanta://settings/${id}`))}
        search={<Search label="Search the settings" placeholder="Search" value={text} onInput={type} />}
        aside={!found && now.id === "appearance" && <Worn />}
        head={found
          ? <header class="s-head"><div><h2 class="s-title">{found.length ? `${found.length} ${found.length === 1 ? "setting" : "settings"} for “${text.trim()}”` : `Nothing for “${text.trim()}”`}</h2></div>{back}</header>
          : <header class="s-head"><div><h2 class="s-title">{now.title}</h2>{now.about && <p>{now.about}</p>}</div>{back}{own.length > 0 && <Key look="quiet" icon="reset" disabled={own.every(isDefault)} onClick={() => void resetPage(own, `Reset ${now.title}?`)}>Reset this page</Key>}</header>}
      >
        {found
          ? found.length ? [...Map.groupBy(found, (f) => f.def.section)].map(([section, rows]) => (
              <section key={section} class="s-group"><h2><button type="button" class="link" onClick={() => goTo(tab, `vanta://settings/${section}`)}>{sectionOf(section).title}</button></h2>{rows.map(({ def, marks }) => <Row key={def.key} def={def} marked={<Marked text={def.title} marks={marks} />} />)}</section>
            )) : <Empty icon="search" title="No setting like that" action={<Key onClick={() => type("")}>Show all settings</Key>}>Try another word for it. Features that aren't in VANTA yet have no settings either.</Empty>
          : <><Groups key={now.id} list={list} lit={lit} />{Body && <Body />}</>}
      </Frame>
    </div>
  );
}

function About() {
  const all = defs.value.filter((d) => !isDefault(d));
  return (
    <section class="s-group">
      <div class="s-about"><Mark size={56} /><div><h3>VANTA {boot.value?.version}</h3><p>Beyond Browsing.</p><p class="second">Web pages are drawn by the Chromium engine, version {boot.value?.engine}.</p></div></div>
      <div class="s-row"><div class="s-words"><h3>Everything as it came</h3><p>Resets every setting, shortcut and search engine. Tabs, folders and Spaces stay.</p></div><div class="s-control"><Key danger disabled={!all.length} onClick={() => void resetPage(defs.value, "Reset all settings?")}>Reset all settings</Key></div></div>
    </section>
  );
}
addSection({ id: "about", title: "About VANTA", icon: "info", gap: true, body: About });
