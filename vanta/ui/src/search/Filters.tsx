// The kinds and what each can be filtered by. Every choice is an address, so back undoes it. A filter is only there when a source
// that is on can really do it.
import { signal } from "@preact/signals";
import { Field, Key, menuProps, openPopover, type Items } from "../controls";
import { Icon } from "../icons/Icon";
import { day, FILTERS, KINDS, turned } from "./address";
import { ago, boot, fixed, go, say, search, sources, to, wished, writing } from "./state";
import { LANGUAGES, REGIONS } from "./places";

export function Kinds() {
  const now = search.value.kind;
  return (
    <nav class="s-kinds" aria-label={say.value.skip}>
      {KINDS.map((kind) => <a key={kind} href={to(turned(search.value, kind), ago)} aria-current={kind === now ? "page" : undefined}><span data-words={say.value.kind[kind]}>{say.value.kind[kind]}</span></a>)}
    </nav>
  );
}

const can = (name: string) => sources.value.some((s) => s.on && s.kinds.includes(search.value.kind) && s.filters.includes(name));
/** What a value is called; some words mean something else for another filter. */
const named = (name: string, value: string) => say.value.value[`${name} ${value}`] ?? say.value.value[value] ?? value;

function Filter({ name, shown, on, items, locked }: { name: string; shown: string; on: boolean; items: () => Items; locked?: boolean }) {
  return (
    <button type="button" class="s-filter" data-on={on || undefined} disabled={locked} data-tip={locked ? say.value.managed : undefined} aria-label={`${name}: ${shown}`} {...menuProps(items, name, { list: true })}>
      <span dir="auto">{shown}</span><Icon name={locked ? "lock" : "down"} size={12} />
    </button>
  );
}

function DateFilter() {
  const words = say.value, { from, to: until } = search.value, w = writing.value;
  const shown = ago ? words.span[ago]! : from && until ? words.between(w.date(from), w.date(until)) : from ? words.since(w.date(from)) : until ? words.until(w.date(until)) : words.anyTime;
  const own = () => openPopover(document.querySelector(".s-dates")!, words.ownDates, () => <OwnDates />);
  return (
    <span class="s-dates">
      <Filter name={words.date} shown={shown} on={!!(from || until)} items={() => [
        { label: words.anyTime, on: !from && !until, run: () => go({ from: null, to: null }) },
        ...Object.entries(words.span).map(([span, label]) => ({ label, on: ago === span, run: () => go({ to: null }, span) })),
        { label: words.ownDates, on: !ago && !!(from || until), run: own },
      ]} />
    </span>
  );
}
const first = signal(""), last = signal("");
function OwnDates() {
  const words = say.value, wrong = !!first.value && !!last.value && first.value > last.value, today = day(Date.now());
  first.value ||= search.value.from && !ago ? day(search.value.from) : "";
  last.value ||= search.value.to ? day(search.value.to) : "";
  const one = (label: string, at: typeof first) => <label><span>{label}</span><input type="date" class="s-date" value={at.value} max={today} onInput={(e) => void (at.value = e.currentTarget.value)} /></label>;
  return (
    <form class="s-own" onSubmit={(e) => (e.preventDefault(), !wrong && go({ from: first.value ? Date.parse(first.value) : null, to: last.value ? Date.parse(last.value) : null }, null))}>
      {one(words.from, first)}{one(words.to, last)}
      {wrong && <p role="alert">{words.wrongDates}</p>}
      <Key look="main" type="submit" disabled={wrong || (!first.value && !last.value)}>{words.useDates}</Key>
    </form>
  );
}

/** A filter with words of one's own: a price, a shop, a newspaper. */
function Written({ name }: { name: string }) {
  const words = say.value, now = search.value.filters[name], label = words.filter[name]!;
  const text = signal(now ?? "");
  const set = (value: string) => {
    const { [name]: _, ...rest } = search.value.filters;
    go({ filters: value ? { ...rest, [name]: value } : rest });
  };
  const Body = () => (
    <form class="s-own" onSubmit={(e) => (e.preventDefault(), set(text.value.trim()))}>
      {name === "price" ? <div class="s-prices">{[0, 1].map((i) => <Field key={i} width={96} label={i ? words.toPrice : words.fromPrice} placeholder={i ? words.toPrice : words.fromPrice} value={text.value.split("-")[i] ?? ""} onInput={(v) => void (text.value = text.value.padEnd(1, "-").split("-").concat("").slice(0, 2).with(i, v.replace(/[^\d.]/g, "")).join("-"))} />)}</div>
        : <Field label={label} placeholder={label} value={text.value} onInput={(v) => void (text.value = v)} autofocus />}
      <Key look="main" type="submit">{words.use}</Key>
    </form>
  );
  return <button type="button" class="s-filter" data-on={!!now || undefined} aria-haspopup="dialog" onClick={(e) => openPopover(e.currentTarget, label, () => <Body />)}><span dir="auto">{now ? `${label}: ${now}` : label}</span><Icon name="down" size={12} /></button>;
}

export const filtered = () => {
  const s = search.value, usual = wished.value;
  return !!(s.from || s.to || s.lens || s.language !== usual.language || s.region !== usual.region || Object.keys(s.filters).length);
};
export const unfiltered = () => ({ from: null, to: null, lens: null, filters: {}, language: wished.value.language, region: wished.value.region });

export function Filters() {
  const words = say.value, s = search.value, w = writing.value;
  const pick = (name: string, values: readonly string[]) => {
    const now = s.filters[name], { [name]: _, ...rest } = s.filters, none = name === "order" ? words.best : words.any;
    return <Filter key={name} name={words.filter[name]!} shown={now ? named(name, now) : name === "order" ? words.best : words.filter[name]!} on={!!now} items={() => [
      { label: none, on: !now, run: () => go({ filters: rest }) }, ...values.map((value) => ({ label: named(name, value), on: now === value, run: () => go({ filters: { ...rest, [name]: value } }) })),
    ]} />;
  };
  const list = (codes: readonly string[], type: "language" | "region") => codes.map((code) => ({ code, label: w.name(type, code) })).sort((a, b) => a.label.localeCompare(b.label, w.locale));
  const lens = boot.value.lenses.find((l) => l.id === s.lens);
  return (
    <div class="s-filters" role="group" aria-label={words.filters}>
      {Object.entries(FILTERS[s.kind]).filter(([name]) => can(name)).map(([name, values]) => (values.length ? pick(name, values) : <Written key={name} name={name} />))}
      {can("date") && <DateFilter />}
      {can("language") && <Filter name={words.language} shown={s.language ? w.name("language", s.language) : words.anyLanguage} on={s.language !== wished.value.language} items={() => [
        { label: words.anyLanguage, on: !s.language, run: () => go({ language: null }) }, "-", ...list(LANGUAGES, "language").map(({ code, label }) => ({ label, on: s.language === code, run: () => go({ language: code }) })),
      ]} />}
      {can("region") && <Filter name={words.region} shown={s.region ? w.name("region", s.region) : words.everywhere} on={s.region !== wished.value.region} items={() => [
        { label: words.everywhere, on: !s.region, run: () => go({ region: null }) }, "-", ...list(REGIONS, "region").map(({ code, label }) => ({ label, on: s.region === code, run: () => go({ region: code }) })),
      ]} />}
      {boot.value.lenses.length > 0 && <Filter name={words.lens} shown={lens ? lens.name : words.lens} on={!!lens} items={() => [
        { label: words.any, on: !lens, run: () => go({ lens: null }) }, "-", ...boot.value.lenses.map((l) => ({ label: l.name, on: l.id === s.lens, run: () => go({ lens: l.id, plain: false }) })),
      ]} />}
      <Filter name={words.safe} shown={`${words.safe}: ${words.safeValue[s.safe].toLowerCase()}`} on={s.safe !== wished.value.safe} locked={fixed("search.safe")} items={() => (["strict", "moderate", "off"] as const).map((safe) => ({ label: words.safeValue[safe], note: words.safeAbout[safe], on: s.safe === safe, run: () => go({ safe }) }))} />
      {filtered() && <a class="s-reset" href={to(unfiltered())}>{words.reset}</a>}
    </div>
  );
}
