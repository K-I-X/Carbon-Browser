// The settings of searching, all in one dialog: each counts at once, and the results behind it are asked for anew when it closes.
import { signal } from "@preact/signals";
import type { ComponentChildren } from "preact";
import { useEffect, useId, useState } from "preact/hooks";
import type { Shortcut } from "../api/gen/Shortcut";
import type { Source } from "../api/gen/Source";
import type { Weighed } from "../api/gen/Weighed";
import { call } from "../bridge";
import { Answers, Choice, Field, IconKey, Key, openDialog, Search, Select, Switch, tell, toast } from "../controls";
import { linkProps } from "./Result";
import { Lenses, saveFile } from "./Lenses";
import { LANGUAGES, REGIONS } from "./regions";
import { fixed, flag, MAP, say, search, set, setting, sourceName, sources, writing } from "./state";

const PARTS = ["results", "sites", "lenses", "shortcuts", "sources"] as const;
export type Part = (typeof PARTS)[number];

/** What is still being kept. The page is asked for again only when the program has all of it. */
let keeping: Promise<unknown>[] = [];
/** Does something that changes the results, and says so when it fails. */
const change = (work: Promise<unknown>) => (keeping.push(work.catch(() => {})), tell(work));
const put = (key: string, value: string | boolean | string[]) => change(set(key, value));

export function openSettings(part: Part = "results") {
  const now = signal(part);
  keeping = [];
  const Body = ({ close }: { close: () => void }) => {
    const words = say.value, Panel = { results: Results, sites: Sites, lenses: Lenses, shortcuts: Shortcuts, sources: Sources }[now.value];
    const step = (e: KeyboardEvent) => {
      const by = { ArrowDown: 1, ArrowRight: document.documentElement.dir === "rtl" ? -1 : 1, ArrowUp: -1, ArrowLeft: document.documentElement.dir === "rtl" ? 1 : -1 }[e.key];
      if (!by) return;
      e.preventDefault();
      now.value = PARTS[(PARTS.indexOf(now.value) + by + PARTS.length) % PARTS.length]!;
      document.getElementById(`set-${now.value}`)!.focus();
    };
    return (
      <>
        <div class="s-set">
          <div role="tablist" aria-orientation="vertical" onKeyDown={step}>
            {PARTS.map((p) => <button key={p} id={`set-${p}`} type="button" role="tab" aria-selected={p === now.value} aria-controls="set-panel" tabIndex={p === now.value ? 0 : -1} onFocus={(e) => e.currentTarget.scrollIntoView({ block: "nearest", inline: "nearest" })} onClick={() => void (now.value = p)}>{words.set[p]}</button>)}
          </div>
          <div role="tabpanel" id="set-panel" key={now.value} aria-labelledby={`set-${now.value}`}><Panel change={change} /></div>
        </div>
        <Answers><Key onClick={close}>{words.close}</Key></Answers>
      </>
    );
  };
  openDialog(say.value.settings, (close) => <Body close={close} />, {
    width: 920, closed: () => keeping.length && search.value.text && void Promise.all(keeping).then(() => location.reload()),
  });
}

function Row({ title, about, off, children }: { title: string; about?: string; off?: boolean; children: (named: { "aria-labelledby": string; "aria-describedby"?: string; disabled?: boolean }) => ComponentChildren }) {
  const id = useId(), more = off ? say.value.managed : about;
  return (
    <div class="s-opt">
      <div><b id={id}>{title}</b>{more && <small id={`${id}a`}>{more}</small>}</div>
      {children({ "aria-labelledby": id, "aria-describedby": more && `${id}a`, disabled: off })}
    </div>
  );
}

function Results() {
  const words = say.value, w = writing.value, text = (key: string) => (typeof setting(key) === "string" ? (setting(key) as string) : "");
  const names = (codes: string[], type: "language" | "region", any: string) => [{ value: "", label: any }, ...codes.map((code) => ({ value: code, label: w.name(type, code) })).sort((a, b) => a.label.localeCompare(b.label, w.locale))];
  const safe = (["strict", "moderate", "off"] as const).find((s) => s === setting("search.safe")) ?? "moderate";
  const onOff = (key: string, title: string, otherwise: boolean, about?: string) => <Row title={title} about={about} off={fixed(key)}>{(named) => <Switch {...named} on={flag(key, otherwise)} onChange={(on) => put(key, on)} />}</Row>;
  return (
    <>
      <Row title={words.safe} about={words.safeAbout[safe]} off={fixed("search.safe")}>{(named) => <Choice {...named} value={safe} onChange={(v) => put("search.safe", v)} options={(["strict", "moderate", "off"] as const).map((value) => ({ value, label: words.safeValue[value] }))} />}</Row>
      <Row title={words.set.pageLanguage} about={words.set.pageLanguageAbout} off={fixed("search.pageLanguage")}>{(named) => <Choice {...named} value={text("search.pageLanguage") || "auto"} onChange={(v) => put("search.pageLanguage", v)} options={[{ value: "auto", label: words.set.auto }, { value: "en", label: "English" }, { value: "ar", label: "العربية" }]} />}</Row>
      <Row title={words.language} off={fixed("search.language")}>{(named) => <Select {...named} label={words.language} width={210} value={text("search.language")} onChange={(v) => put("search.language", v)} options={names(LANGUAGES, "language", words.anyLanguage)} />}</Row>
      <Row title={words.region} about={words.set.regionAbout} off={fixed("search.region")}>{(named) => <Select {...named} label={words.region} width={210} value={text("search.region")} onChange={(v) => put("search.region", v)} options={names(REGIONS, "region", words.everywhere)} />}</Row>
      <Row title={words.near} about={words.set.nearAbout} off={fixed("search.near")}>{(named) => <Field {...named} width={210} placeholder={words.place} value={text("search.near")} onDone={(v) => put("search.near", v.trim())} />}</Row>
      <Row title={words.set.units} off={fixed("search.units")}>{(named) => <Choice {...named} value={text("search.units") || "auto"} onChange={(v) => put("search.units", v)} options={[{ value: "auto", label: words.set.auto }, { value: "metric", label: words.set.metric }, { value: "imperial", label: words.set.imperial }]} />}</Row>
      {onOff("search.newTab", words.set.newTab, false)}
      {onOff("search.discussions", words.set.discussions, true)}
      {onOff("search.suggest", words.set.suggest, false, words.set.suggestAbout)}
      {onOff("search.feedback", words.set.feedback, false, words.set.feedbackAbout)}
    </>
  );
}

const HIDDEN = -3;
/** Hiding is a weight like the others here, though the program keeps it apart. */
const weigh = async ({ domain, weight }: Weighed, before = 0) => {
  if (before === HIDDEN || weight === HIDDEN) await call("search", { cmd: "hide", domain, hide: weight === HIDDEN });
  if (weight !== HIDDEN) await call("search", { cmd: "weigh", domain, weight });
};
/** The site of whatever was typed or pasted, or nothing. */
export const siteOf = (text: string) => {
  const url = URL.parse(/^https?:\/\//i.test(text.trim()) ? text.trim() : `https://${text.trim()}`);
  return url && /[^.]\.[^.]/.test(url.hostname) && !/^[\d.]+$/.test(url.hostname) ? url.hostname.replace(/^www\./, "") : null;
};

function Sites() {
  const words = say.value, [list, setList] = useState<Weighed[] | null>(null), [next, setNext] = useState(""), [wrong, setWrong] = useState(false);
  useEffect(() => {
    const all = Promise.all([call<string[], "search">("search", { cmd: "hidden" }), call<Weighed[], "search">("search", { cmd: "weighed" })]);
    tell(all.then(([hidden, weighed]) => setList([...hidden.map((domain) => ({ domain, weight: HIDDEN })), ...weighed.filter((w) => !hidden.includes(w.domain))].sort((a, b) => a.domain.localeCompare(b.domain)))));
  }, []);
  if (!list) return null;
  const to = (site: Weighed) => {
    change(weigh(site, list.find((s) => s.domain === site.domain)?.weight));
    setList(list.some((s) => s.domain === site.domain) ? list.map((s) => (s.domain === site.domain ? site : s)) : [site, ...list]);
  };
  const all = (weights: Weighed[], was: number[]) => (change(Promise.all(weights.map((s, i) => weigh(s, was[i])))), setList(weights.filter((s) => s.weight)));
  const forget = () => {
    all(list.map((s) => ({ ...s, weight: 0 })), list.map((s) => s.weight));
    toast({ text: words.set.forgotten, icon: "check", name: "sites", action: { label: words.undo, run: () => all(list, list.map(() => 0)) } });
  };
  const add = () => {
    const domain = siteOf(next);
    setWrong(!domain);
    if (domain) setNext(""), to({ domain, weight: list.find((s) => s.domain === domain)?.weight || 1 });
  };
  const weights = [2, 1, 0, -1, -2, HIDDEN].map((n) => ({ value: `${n}`, label: words.set.weight[n]! }));
  return (
    <>
      <form class="s-add" onSubmit={(e) => (e.preventDefault(), add())}><Field label={words.set.addSite} placeholder={words.set.addSite} value={next} wrong={wrong ? words.set.noSite : undefined} onInput={(v) => (setNext(v), setWrong(false))} /><Key type="submit" disabled={!next.trim()}>{words.set.add}</Key></form>
      {list.length ? list.map((s) => (
        <div key={s.domain} class="s-opt" data-flat>
          <b dir="ltr" class="cut">{s.domain}</b>
          <Select label={s.domain} width={170} value={`${s.weight}`} onChange={(v) => to({ ...s, weight: +v })} options={weights} />
        </div>
      )) : <p class="s-empty">{words.set.sitesNone}</p>}
      {list.length > 0 && <div class="s-foot"><Key onClick={forget}>{words.set.reset}</Key><Key look="quiet" onClick={() => saveFile(words.set.sites, `! name: ${words.set.sites}\n${list.filter((s) => s.weight).map((s) => (s.weight === HIDDEN ? `never ${s.domain}` : `${s.weight > 0 ? "higher" : "lower"} ${s.domain} ${Math.abs(s.weight) * 2}`)).join("\n")}\n`)}>{words.set.asLens}</Key></div>}
    </>
  );
}

const NEW: Shortcut = { name: "", title: "", site: "", url: "", own: true };
function Shortcuts() {
  const words = say.value, [text, setText] = useState(""), [list, setList] = useState<Shortcut[] | null>(null), [form, setForm] = useState<(Shortcut & { was: string | null }) | null>(null), [asked, ask] = useState(0);
  useEffect(() => {
    let old = false;
    tell(call<Shortcut[], "search">("search", { cmd: "shortcuts", text }).then((found) => old || setList(found)));
    return () => void (old = true);
  }, [text, asked]);
  const again = () => ask((n) => n + 1);
  const remove = (s: Shortcut) => tell(call("search", { cmd: "removeShortcut", name: s.name }).then(() => {
    again();
    toast({ text: words.set.removed(`!${s.name}`), icon: "trash", name: "shortcut", action: { label: words.undo, run: () => tell(call("search", { cmd: "saveShortcut", shortcut: s, was: null }).then(again)) } });
  }));
  const name = form?.name.replace(/^!/, ""), wrongName = !!name && !/^[\p{L}\p{N}_.-]{1,30}$/u.test(name), wrongUrl = !!form?.url && !/^https:\/\/[^%\s]+\.[^\s]*%s/.test(form.url);
  const keep = () => {
    if (!form || !name || wrongName || !form.url || wrongUrl) return;
    const site = URL.parse(form.url)!.hostname, { was, ...rest } = form;
    tell(call("search", { cmd: "saveShortcut", shortcut: { ...rest, name, site, title: form.title.trim() || site }, was }).then(() => (setForm(null), again())));
  };
  return (
    <>
      <Row title={words.set.bang} about={words.set.bangAbout} off={fixed("search.shortcuts")}>{(named) => <Switch {...named} on={flag("search.shortcuts", true)} onChange={(on) => void set("search.shortcuts", on)} />}</Row>
      {form ? (
        <form class="s-form" onSubmit={(e) => (e.preventDefault(), keep())}>
          <Field autofocus label={words.set.name} placeholder={`!${words.set.name}`} value={form.name} onInput={(name) => setForm({ ...form, name })} wrong={wrongName ? words.set.wrongName : undefined} />
          <Field label={words.set.title} placeholder={words.set.title} value={form.title} onInput={(title) => setForm({ ...form, title })} />
          <Field label={words.set.url} placeholder="https://example.org/search?q=%s" type="url" value={form.url} onInput={(url) => setForm({ ...form, url })} wrong={wrongUrl ? words.set.wrongUrl : undefined} />
          {!wrongUrl && <p class="s-note">{words.set.wrongUrl}</p>}
          <div class="s-foot"><Key look="main" type="submit" disabled={!name || wrongName || !form.url || wrongUrl}>{words.set.keepBang}</Key><Key look="quiet" onClick={() => setForm(null)}>{words.set.cancel}</Key></div>
        </form>
      ) : <div class="s-add"><Search label={words.set.findBang} placeholder={words.set.findBang} value={text} onInput={setText} /><Key icon="plus" onClick={() => setForm({ ...NEW, was: null })}>{words.set.ownBang}</Key></div>}
      {list?.length === 0 && <p class="s-empty">{words.set.noBang}</p>}
      <ul class="s-bangs">
        {list?.map((s) => (
          <li key={`${s.own} ${s.name}`}>
            <kbd dir="ltr">!{s.name}</kbd><b dir="auto" class="cut">{s.title}</b><span dir="ltr" class="cut">{s.site}</span>
            {s.own && <span><IconKey icon="edit" size="small" label={`${words.set.change}: !${s.name}`} onClick={() => setForm({ ...s, was: s.name })} /><IconKey icon="trash" size="small" label={`${words.set.remove}: !${s.name}`} onClick={() => remove(s)} /></span>}
          </li>
        ))}
      </ul>
    </>
  );
}

function Sources() {
  const words = say.value, off = Array.isArray(setting("search.sourcesOff")) ? (setting("search.sourcesOff") as string[]) : [];
  const flip = (id: string, on: boolean) => {
    put("search.sourcesOff", on ? off.filter((o) => o !== id) : [...off, id]);
    sources.value = sources.value.map((s) => (s.id === id ? { ...s, on } : s));
  };
  const line = (name: string, text: string | null) => text && <div><dt>{name}</dt><dd dir="auto">{text}</dd></div>;
  const One = ({ of: s }: { of: Source }) => {
    const index = s.own && s.id !== MAP, id = `from-${s.id}`;
    return (
      <div class="s-opt s-one" data-off={!s.on || undefined}>
        <div>
          <b id={id} dir="auto">{sourceName(s.id)}</b><small>{words.and(s.kinds.map((k) => words.kind[k]))}</small>
          <dl>{line(words.set.sees, s.sees)}{line(words.set.holds, s.holds)}{line(words.set.needs, s.needs)}{s.credit && <div><dt>{words.licence}</dt><dd><a class="link" {...linkProps(s.link)} dir="auto">{s.credit}</a></dd></div>}</dl>
        </div>
        {index ? <span class="s-always">{words.set.always}</span> : <Switch aria-labelledby={id} disabled={!!s.needs || fixed("search.sourcesOff")} on={s.on && !s.needs} onChange={(on) => flip(s.id, on)} />}
      </div>
    );
  };
  return <><p class="s-note">{words.covers}</p>{sources.value.map((s) => <One key={s.id} of={s} />)}</>;
}
