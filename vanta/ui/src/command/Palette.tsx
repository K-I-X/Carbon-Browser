// Ctrl+K: one place to find and do. What a thing is stands in the left column, what fits best is lit, and the line at the
// foot says what each key would do with it.
import { signal, useComputed, useSignal } from "@preact/signals";
import { useEffect, useLayoutEffect, useMemo, useRef } from "preact/hooks";
import { call } from "../bridge";
import { Finder, from, go, type Offer } from "../address";
import { Icon, IconKey, keyWords, openLayer, SiteIcon, tell, type Layer } from "../controls";
import { pressed } from "../controls/words";
import { usePlate } from "../motion";
import { type Ask, asker } from "./commands";
import { worth } from "./count.ts";
import { learn, used } from "./learn";
import { allSources, type Entry, type Group, type Hit, search } from "./sources";
import "./palette.css";

const plain = (entry: Entry): Hit => ({ entry, score: 0, marks: [] });
/** What the program found, in the palette's words. Open tabs are left out: they are found here already, with more to do. */
function entryOf(item: Offer, fill: (text: string) => void): Entry {
  const { label, icon } = from(item), answer = item.kind === "answer";
  if (item.fill) return { id: `keyword:${item.title}`, title: item.title, note: label, icon, verb: "go on with the words", stays: true, run: () => fill(item.fill!) };
  return {
    id: `${item.kind}:${item.url}`, title: item.title, note: answer ? "" : item.kind === "search" ? label : item.shown !== item.title ? item.shown : "", icon, site: item.icon, large: answer,
    verb: answer ? "copy it" : item.kind === "search" ? label.replace(/^Search /, "search ") : "open it", run: () => go(item),
    ...(!answer && { more: [{ keys: "Ctrl+Enter", label: "in a new tab", run: () => go(item, "tab") }, { keys: "Alt+B", label: "in the background", stays: true, run: () => go(item, "background") }] }),
  };
}
function groupsOf(items: readonly Offer[], fill: (text: string) => void): { before: Group[]; after: Group[] } {
  const some = (id: string, name: string, kinds: Offer["kind"][], most: number): Group[] => {
    const hits = items.filter((i) => kinds.includes(i.kind)).slice(0, most).map((i) => plain(entryOf(i, fill)));
    return hits.length ? [{ id, name, hits, rest: 0 }] : [];
  };
  return { before: [...some("answer", "Answer", ["answer"], 1), ...some("go", "Address", ["go"], 1)], after: [...some("pages", "Pages", ["bookmark", "history"], 4), ...some("search", "Search", ["search"], 4)] };
}

function Marked({ text, marks }: { text: string; marks: [number, number][] }) {
  let at = 0;
  return <>{marks.map(([a, b]) => [text.slice(at, a), <b key={a}>{text.slice(a, (at = b))}</b>])}{text.slice(at)}</>;
}

interface Mode {
  only: string | null;
  ask: Ask | null;
}
function Palette({ layer, start }: { layer: Layer; start: Mode }) {
  const box = useRef<HTMLDivElement>(null), input = useRef<HTMLInputElement>(null), find = useMemo(() => new Finder(), []);
  const mode = useSignal(start), text = useSignal(start.ask?.text ?? ""), at = useSignal(0);
  /** What the lines are for. A moment behind what is typed, so that everything for the same letters appears together. */
  const view = useSignal(text.peek()), busy = useRef(0);
  const groups = useComputed((): Group[] => {
    const { only, ask } = mode.value, words = view.value;
    if (ask) return [{ id: "ask", name: "", hits: ask.items(words).map(plain), rest: 0 }];
    const now = Date.now(), local = search(words, only, (id) => worth(used(), id, now), now);
    if (only || !words.trim()) return local;
    const { before, after } = groupsOf(find.items.value, (words) => (type(words), input.current!.focus()));
    return [...before, ...local, ...after];
  });
  const hits = useComputed(() => groups.value.flatMap((g) => g.hits));
  const lit = hits.value[Math.min(at.value, hits.value.length - 1)]?.entry, place = lit ? Math.min(at.value, hits.value.length - 1) : -1;

  const type = (words: string) => {
    text.value = words;
    const mine = ++busy.current, ready = () => {
      if (mine !== busy.current) return;
      busy.current++;
      view.value = words;
      at.value = 0;
    };
    if (mode.value.ask || mode.value.only || !words.trim()) return ready();
    void find.type(words, false).then(ready);
    setTimeout(ready, 45);
  };
  const enterMode = (next: Mode, words = next.ask?.text ?? "") => {
    mode.value = next;
    find.close();
    text.value = view.value = words;
    at.value = 0;
    busy.current++;
  };
  useEffect(() => () => find.end(), []);
  useLayoutEffect(() => {
    input.current!.focus();
    input.current!.select();
  }, [mode.value]);
  // A press beside it is enough to be done.
  useEffect(() => {
    const press = (e: PointerEvent) => e.target instanceof Element && !e.target.closest(".v-layer, .v-toasts") && layer.close();
    addEventListener("pointerdown", press, true);
    return () => removeEventListener("pointerdown", press, true);
  }, []);
  useEffect(() => {
    lit?.show?.(true);
    return () => lit?.show?.(false);
  }, [lit?.id, mode.value]);

  const act = (entry: Entry, what: Pick<Entry, "run" | "stays" | "ask"> = entry) => {
    if (entry.learn) learn(entry.learn);
    if (what.ask) return enterMode({ only: null, ask: what.ask() });
    const work = () => {
      const done = what.run?.();
      if (done instanceof Promise) tell(done);
    };
    if (what.stays) return work();
    layer.close();
    work();
  };
  const enter = () => {
    // Quicker than the answer: then for what stands there now.
    if (view.value !== text.value) (view.value = text.value), (at.value = 0), busy.current++;
    const now = hits.value[Math.min(at.value, hits.value.length - 1)]?.entry;
    if (now) act(now);
    else if (!mode.value.ask && !mode.value.only && text.value.trim()) layer.close(), void go(text.value);
  };
  const keyDown = (e: KeyboardEvent) => {
    if (e.isComposing || e.keyCode === 229) return;
    const { only, ask } = mode.value, count = hits.value.length, more = lit?.more?.find((m) => m.keys === pressed(e));
    if (more) act(lit!, more);
    else if (e.key === "ArrowDown" || (e.key === "ArrowUp" && count)) at.value = (place + (e.key === "ArrowDown" ? 1 : -1) + count) % (count || 1);
    else if (e.key === "PageDown") at.value = Math.min(count - 1, place + 8);
    else if (e.key === "PageUp") at.value = Math.max(0, place - 8);
    else if (e.key === "Enter") enter();
    else if (e.key === "Escape") ask || only ? enterMode({ only: null, ask: null }) : layer.close();
    else if (e.key === "Backspace" && !text.value && (only || ask)) enterMode({ only: null, ask: null });
    else if (e.key === "Tab" && !e.ctrlKey) {
      const group = groups.value.find((g) => g.hits.some((h) => h.entry === lit));
      if (!ask && !only && !e.shiftKey && group && allSources().some((s) => s.id === group.id)) enterMode({ only: group.id, ask: null }, text.value);
      else if (e.shiftKey && only) enterMode({ only: null, ask: null }, text.value), type(text.value);
    } else return;
    e.preventDefault();
    e.stopPropagation();
  };
  const read = (words: string) => {
    const signed = !mode.value.ask && !mode.value.only ? allSources().find((s) => s.sign && words.startsWith(s.sign)) : undefined;
    if (signed) return enterMode({ only: signed.id, ask: null }, words.slice(signed.sign!.length).trimStart());
    type(words);
  };

  const [plate, tool] = usePlate<HTMLDivElement>({ items: ".c-line", kind: "silver", follow: false });
  useLayoutEffect(() => {
    const line = box.current!.querySelectorAll<HTMLElement>(".c-line")[place] ?? null;
    tool.current?.show(line);
    line?.scrollIntoView({ block: "nearest" });
  }, [place, groups.value]);

  const { only, ask } = mode.value, scope = ask?.title ?? allSources().find((s) => s.id === only)?.name, id = (i: number) => `c-${i}`;
  const lone = lit && !only && !ask && groups.value.find((g) => g.hits.some((h) => h.entry === lit) && allSources().some((s) => s.id === g.id));
  let line = -1;
  return (
    <div class="c-palette" ref={box} role="dialog" aria-modal="true" aria-label="Find and do" data-trying={!!lit?.show || undefined}>
      <div class="c-ask">
        {scope ? <button type="button" class="c-scope cut" aria-label={`Only ${scope}. Press to search everything`} onClick={() => enterMode({ only: null, ask: null }, ask ? "" : text.value)}>{scope}</button> : <Icon name="search" />}
        <input
          ref={input} class="a-input" value={text.value} aria-label={ask ? ask.title : "Find a tab, a command, a setting or an address"} placeholder={ask ? ask.hint : only ? "Search only here" : "Find a tab, a command, a setting or an address"} role="combobox" aria-expanded="true" aria-controls="c-list"
          aria-activedescendant={place >= 0 ? id(place) : undefined} aria-autocomplete="list" autocomplete="off" spellcheck={false} dir="auto" data-escape maxLength={2000}
          onInput={(e) => read(e.currentTarget.value)} onKeyDown={keyDown}
        />
        {text.value && !ask && <IconKey icon="close" label="Clear" size="small" onClick={() => (type(""), input.current!.focus())} />}
      </div>
      <div class="c-list scroll" id="c-list" role="listbox" aria-label={scope ?? "Everything that fits"} onMouseDown={(e) => e.preventDefault()}>
        <div ref={plate} role="presentation">
          {groups.value.map((g) => (
            <div key={g.id} class="c-group" role="group" aria-label={g.name || scope} data-bare={!g.name || undefined}>
              {g.name && <span class="c-kind" aria-hidden="true">{g.name}</span>}
              <div role="presentation">
                {g.hits.map(({ entry, marks }) => {
                  const i = ++line;
                  return (
                    <div
                      key={entry.id} id={id(i)} class="c-line" role="option" aria-selected={i === place} aria-label={[entry.title, entry.note].filter(Boolean).join(", ")} data-large={entry.large || undefined}
                      onPointerMove={(e) => (e.movementX || e.movementY) && (at.value = i)} onClick={(e) => act(entry, e.ctrlKey && entry.more?.[0] ? entry.more[0] : entry)}
                    >
                      {entry.site ? <SiteIcon src={entry.site} /> : entry.icon && <span style={entry.color && { color: entry.color }} data-tint={entry.color && ""}><Icon name={entry.icon} /></span>}
                      <span class="c-title cut" dir="auto"><Marked text={entry.title} marks={marks} /></span>
                      {entry.note && <span class="c-note cut" dir="auto">{entry.note}</span>}
                      {entry.on && <Icon name="check" />}
                      {entry.keys && <kbd>{keyWords(entry.keys)}</kbd>}
                    </div>
                  );
                })}
                {g.rest > 0 && <p class="c-rest">and {g.rest.toLocaleString()} more</p>}
              </div>
            </div>
          ))}
        </div>
        {!hits.value.length && <p class="c-none">{ask ? "That can't be read. " + (ask.hint ? `Try ${ask.hint}.` : "") : only ? `Nothing in ${scope} fits.` : view.value.trim() ? "Nothing fits." : ""}</p>}
      </div>
      <div class="c-foot" aria-hidden="true">
        {lit ? <><span><kbd>Enter</kbd> {lit.verb ?? "do it"}</span>{lit.more?.map((m) => <span key={m.keys}><kbd>{keyWords(m.keys)}</kbd> {m.label}</span>)}{lone && <span><kbd>Tab</kbd> only {lone.name.toLowerCase()}</span>}</> : <span><kbd>Esc</kbd> {ask || only ? "back" : "close"}</span>}
        {!only && !ask && !text.value && <span class="c-signs"><kbd>&gt;</kbd> commands <kbd>@</kbd> tabs</span>}
      </div>
      <p class="hidden" role="status">{hits.value.length === 1 ? "1 result" : `${hits.value.length} results`}</p>
    </div>
  );
}

const open = signal<Layer | null>(null);
export function openPalette(start: Partial<Mode> = {}) {
  if (open.value) {
    const was = open.value;
    was.close();
    if (!start.ask) return;
  }
  // Nobody in the interface had the keyboard, so the page had it, and gets it back.
  const page = !document.activeElement || document.activeElement === document.body;
  const body = ({ layer }: { layer: Layer }) => <Palette layer={layer} start={{ only: null, ask: null, ...start }} />;
  open.value = openLayer({
    kind: "dialog", body, first: (box) => box.querySelector("input"),
    closed: () => {
      open.value = null;
      if (page) setTimeout(() => (!document.activeElement || document.activeElement === document.body) && !document.querySelector(".v-dialog:not([data-gone])") && tell(call("window", { cmd: "focusPage" })), 60);
    },
  })!;
}
asker.show = (ask) => openPalette({ ask });
