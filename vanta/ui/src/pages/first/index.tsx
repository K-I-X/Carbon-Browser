// The first start: the film, then a few choices on the real window behind it. Each is saved when it is made and can be passed
// over. A feature adds a step of its own with `addStep` once it is there.
import { signal } from "@preact/signals";
import type { ComponentChildren, ComponentType, FunctionComponent } from "preact";
import { useEffect, useLayoutEffect, useRef, useState } from "preact/hooks";
import { Key, keyWords, Select } from "../../controls";
import { allEngines } from "../../address/find";
import { command } from "../../command/commands";
import { Mark } from "../../dial/Mark";
import { over } from "../../layout";
import { body, PANEL } from "../../motion";
import { attempt, set } from "../../settings/change";
import { layouts, Pick, themes, wallpapers } from "../../settings/pick";
import { boot, settings } from "../../state/store";
import "./first.css";

export interface Step {
  id: string;
  title: string;
  about: string;
  /** Between 0 (welcome) and 100 (done). */
  order: number;
  body?: FunctionComponent;
  /** Left out for somebody who comes from Carbon and has chosen it there already. */
  known?: boolean;
}
const steps = signal<Step[]>([]);
export const addStep = (step: Step) => void (steps.value = [...steps.value.filter((s) => s.id !== step.id), step].sort((a, b) => a.order - b.order));
/** shortcut: nobody comes from Carbon yet. When `Boot` says so (docs/FROM-CARBON.md), the steps marked `known` fall away. */
const fromCarbon = false;

const Line = ({ id, children }: { id: string; children: ComponentChildren }) => {
  const keys = command(id)?.keys[0];
  return keys ? <li><kbd>{keyWords(keys)}</kbd><span>{children}</span></li> : null;
};
addStep({ id: "welcome", order: 0, title: "Welcome to VANTA", about: "Four short choices, and each can be changed later. Everything you choose happens in the window behind this." });
addStep({ id: "tabs", order: 10, title: "Where do you want your tabs?", about: "Point at one to see it. Your tabs stay as they are when you change it later.", known: true, body: () => <Pick label="Where your tabs are" looks={layouts()} /> });
addStep({ id: "theme", order: 20, title: "Which metal?", about: "It colours the whole window.", body: () => <Pick label="Theme" kind="disc" looks={themes()} /> });
addStep({ id: "wallpaper", order: 30, title: "What lies behind a new tab?", about: "It follows your pointer.", body: () => <Pick label="Wallpaper" looks={wallpapers()} /> });
addStep({
  id: "search", order: 40, title: "What do you want to search with?", about: "Used when you type words instead of an address. Any other is one keyword away.", known: true,
  body: () => <Select label="Search with" width={260} options={allEngines.value.map((e) => ({ value: e.id, label: e.name, note: e.keyword }))} value={String(settings.value["search.engine"] ?? "")} onChange={(id) => void set("search.engine", id)} />,
});
addStep({
  id: "done", order: 100, title: "That's all", about: "Three things worth knowing.",
  body: () => <ul class="f-keys"><Line id="command.open">finds your tabs, every command and every setting</Line><Line id="address.focus">goes to the address, wherever you are</Line><Line id="tabs.reopen">brings back what you closed</Line></ul>,
});

const finished = signal(false);
export function First() {
  const [Film, load] = useState<ComponentType<{ children?: ComponentChildren; onDone?(): void }> | null>(null), [played, end] = useState(false);
  const wanted = !!boot.value?.firstRun && !finished.value;
  useEffect(() => void (wanted && import("../../intro/Intro").then((m) => load(() => m.Intro as never), () => end(true))), [wanted]);
  if (!wanted) return null;
  const sheet = <Steps />;
  // The film holds what comes next, so the sheet is there already when the dark lifts.
  return Film && !played ? <Film onDone={() => {}}>{sheet}</Film> : played ? sheet : <div class="f-dark" ref={over} />;
}
function Steps() {
  const all = steps.value.filter((s) => !(fromCarbon && s.known)), [at, go] = useState(0), box = useRef<HTMLElement | null>(null), step = all[at]!, { body: Body } = step;
  const last = at === all.length - 1, finish = () => void (attempt(null), (finished.value = true));
  useLayoutEffect(() => {
    if (!at) return;
    body(box.current!.querySelector<HTMLElement>(".f-step")!).jump({ x: 18, opacity: 0 }).to({ x: 0, opacity: 1 }, PANEL);
    box.current!.querySelector<HTMLElement>("h2")!.focus();
  }, [at]);
  return (
    <section class="f-sheet" ref={(e) => { box.current = e; return over(e); }} role="dialog" aria-labelledby="f-title" data-lamp="rim" onKeyDown={(e) => e.key === "Escape" && finish()}>
      <header><span class="f-mark"><Mark size={20} /></span><ol aria-label={`Step ${at + 1} of ${all.length}`}>{all.map((s, i) => <li key={s.id} data-on={i <= at || undefined} />)}</ol>{!last && <Key look="quiet" onClick={finish}>Skip all</Key>}</header>
      <div class="f-step" key={step.id}><h2 id="f-title" tabIndex={-1}>{step.title}</h2><p>{step.about}</p>{Body && <div class="f-body"><Body /></div>}</div>
      <footer>{at > 0 && <Key look="quiet" onClick={() => go(at - 1)}>Back</Key>}<Key look="main" autofocus onClick={() => (last ? finish() : go(at + 1))}>{last ? "Start browsing" : at ? "Next" : "Begin"}</Key></footer>
    </section>
  );
}
