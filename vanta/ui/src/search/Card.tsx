// Live facts, each with its source and the time it was true. What a card holds comes from outside, so every value is looked at
// before it is drawn, and a card with nothing usable says nothing.
import { useRef, useState } from "preact/hooks";
import type { Card } from "../api/gen/Card";
import { Field, IconKey } from "../controls";
import { Scale } from "../dial/Scale";
import { Side } from "./Around";
import { copy } from "./do";
import { linkProps } from "./Result";
import { imperial, say, sourceName, writing } from "./state";
import { graph } from "./graph";

type Raw = Record<string, unknown>;
const raw = (value: unknown): Raw => (typeof value === "object" && value !== null ? (value as Raw) : {});
const num = (value: unknown) => (typeof value === "number" && Number.isFinite(value) ? value : null);
const str = (value: unknown) => (typeof value === "string" ? value : "");
const list = (value: unknown, most = 48): Raw[] => (Array.isArray(value) ? value.slice(0, most).map(raw) : []);
const zone = (value: unknown) => {
  try {
    return new Intl.DateTimeFormat("en", { timeZone: str(value) || undefined }).resolvedOptions().timeZone;
  } catch {
    return undefined;
  }
};

const degrees = (celsius: number) => `${writing.value.number(imperial.value ? celsius * 1.8 + 32 : celsius)}°`;
const speed = (kmh: number) => (imperial.value ? writing.value.unit(kmh / 1.609344, "mile-per-hour") : writing.value.unit(kmh, "kilometer-per-hour"));

function Weather({ data }: { data: Raw }) {
  const words = say.value, w = writing.value, now = raw(data.now), temp = num(now.temp), at = zone(data.zone);
  const hours = list(data.hours, 24).flatMap((h) => { const a = num(h.at), t = num(h.temp); return a === null || t === null ? [] : { at: a, temp: t, rain: num(h.rain) ?? 0 }; });
  const days = list(data.days, 7).flatMap((d) => { const a = num(d.at), low = num(d.low), high = num(d.high); return a === null || low === null || high === null ? [] : { at: a, low, high, sky: str(d.sky) }; });
  if (temp === null) return null;
  const coldest = Math.min(...days.map((d) => d.low), ...hours.map((h) => h.temp)), warmest = Math.max(...days.map((d) => d.high), ...hours.map((h) => h.temp)), range = Math.max(1, warmest - coldest);
  const facts: [string, string | null][] = [[words.feels, num(now.feels) === null ? null : degrees(num(now.feels)!)], [words.wind, num(now.wind) === null ? null : speed(num(now.wind)!)], [words.humidity, num(now.humidity) === null ? null : `${w.number(num(now.humidity)!)}%`]];
  return (
    <div class="s-weather">
      <div class="s-now"><b>{degrees(temp)}</b><div><p>{words.sky[str(now.sky)] ?? ""}</p><p class="second">{facts.filter(([, v]) => v).map(([name, v]) => <span key={name}>{name} <bdi>{v}</bdi></span>)}</p></div></div>
      {hours.length > 5 && (
        <ol class="s-hours" aria-label={w.day(hours[0]!.at, at)}>
          {hours.map((h, i) => (
            // Each hour is one mark, as high as it is warm. The chance of rain hangs below it.
            <li key={h.at} data-long={i % 6 === 0 || undefined} aria-label={`${w.time(h.at, at)}: ${degrees(h.temp)}${h.rain >= 0.1 ? `, ${words.rainy} ${w.number(h.rain * 100)}%` : ""}`}>
              {i % 6 === 0 && <span>{degrees(h.temp)}</span>}
              <i style={{ height: `${10 + ((h.temp - coldest) / range) * 42}px` }} /><em style={{ height: `${Math.round(Math.min(1, h.rain) * 16)}px` }} />
              {i % 6 === 0 && <small>{w.time(h.at, at)}</small>}
            </li>
          ))}
        </ol>
      )}
      <ol class="s-days">
        {days.map((d, i) => (
          <li key={d.at}><b>{w.day(d.at, at)}</b><span>{words.sky[d.sky] ?? ""}</span><span dir="ltr">{degrees(d.low)}</span><i data-today={i === 0 || undefined}><u style={{ insetInlineStart: `${((d.low - coldest) / range) * 100}%`, insetInlineEnd: `${((warmest - d.high) / range) * 100}%` }} /></i><span dir="ltr">{degrees(d.high)}</span></li>
        ))}
      </ol>
    </div>
  );
}

function Sun({ data }: { data: Raw }) {
  const rise = num(data.rise), set = num(data.set), at = zone(data.zone), words = say.value, w = writing.value;
  if (rise === null || set === null || set <= rise) return null;
  const minutes = Math.round((set - rise) / 60_000), passed = (Date.now() - rise) / (set - rise);
  return (
    <div class="s-sun">
      <p><span>{words.sunrise} <b>{w.time(rise, at)}</b></span><span>{words.sunset} <b>{w.time(set, at)}</b></span></p>
      <Scale marks={Math.round(minutes / 15)} long={4} height={14} value={passed} pointer={passed > 0 && passed < 1} />
      <p class="second">{words.daylight(w.number(Math.floor(minutes / 60)), w.number(minutes % 60))}</p>
    </div>
  );
}

const WIDE = 600, TALL = 84;
function Past({ past, exact }: { past: [number, number][]; exact: (x: number) => string }) {
  const w = writing.value, line = graph(past, WIDE, TALL);
  if (!line) return null;
  const long = past.at(-1)![0] - past[0]![0] > 2 * 86_400_000, name = (at: number) => (long ? w.date(at, false) : w.time(at));
  return (
    <figure class="s-past">
      <svg viewBox={`0 0 ${WIDE} ${TALL}`} preserveAspectRatio="none" aria-hidden="true"><path d={line.path} /></svg>
      <figcaption><span>{name(past[0]![0])}</span><span>{say.value.low} <b>{exact(line.low)}</b></span><span>{say.value.high} <b>{exact(line.high)}</b></span><span>{name(past.at(-1)![0])}</span></figcaption>
    </figure>
  );
}
function Price({ data, kind }: { data: Raw; kind: string }) {
  const value = num(data.value)!, from = str(data.from), to = str(data.to), change = num(data.change), words = say.value, w = writing.value;
  const [amount, setAmount] = useState(String(num(data.amount) ?? 1)), [turned, turn] = useState(false);
  const past = (Array.isArray(data.past) ? data.past.slice(-400) : []).filter((p): p is [number, number] => Array.isArray(p) && num(p[0]) !== null && num(p[1]) !== null);
  const rate = turned ? 1 / value : value, [a, b] = turned ? [to, from] : [from, to], n = Number(amount.replace(/,/g, "."));
  const exact = (x: number) => w.number(x, x < 0.01 ? 8 : x < 10 ? 4 : 2);
  return (
    <div class="s-price">
      {kind === "currency" ? (
        <div class="s-change">
          <Field label={words.amount} value={amount} onInput={(v) => setAmount(v.replace(/[^\d.,]/g, ""))} width={120}><span class="second">{a}</span></Field>
          <IconKey icon="sync" label={words.swap} onClick={() => turn(!turned)} />
          <output dir="ltr"><b>{Number.isFinite(n) ? exact(n * rate) : "–"}</b> {b}</output>
        </div>
      ) : <p class="s-change" dir="ltr"><output><b>{exact(value)}</b> {to}</output></p>}
      {change !== null && <p class="second"><span data-way={change < 0 ? "down" : change > 0 ? "up" : undefined} dir="ltr">{new Intl.NumberFormat(w.locale, { maximumFractionDigits: 2, signDisplay: "exceptZero" }).format(change)}%</span> {words.span[str(data.span)] ?? w.days(parseInt(str(data.span)))}</p>}
      <Past past={past} exact={exact} />
    </div>
  );
}

function Definition({ data }: { data: Raw }) {
  const senses = list(data.senses, 6).filter((s) => str(s.text));
  if (!senses.length) return null;
  return (
    <div class="s-meaning">
      <p><b dir="auto">{str(data.word)}</b>{str(data.sound) && <span dir="ltr">/{str(data.sound)}/</span>}</p>
      <ol>{senses.map((s, i) => <li key={i}><p class="s-read" dir="auto">{str(s.part) && <i>{say.value.part[str(s.part)] ?? str(s.part)} </i>}{str(s.text)}</p>{str(s.example) && <p class="second" dir="auto">{str(s.example)}</p>}</li>)}</ol>
    </div>
  );
}
function Translation({ data }: { data: Raw }) {
  const w = writing.value, result = str(data.result);
  if (!result) return null;
  return (
    <div class="s-turned">
      <div><small>{w.name("language", str(data.from) || "und")}</small><p dir="auto">{str(data.text)}</p></div>
      <div><small>{w.name("language", str(data.to) || "und")}</small><p dir="auto"><b>{result}</b></p></div>
      <IconKey icon="copy" label={say.value.copy} onClick={() => void copy(result)} />
    </div>
  );
}
function Sport({ data }: { data: Raw }) {
  const w = writing.value, matches = list(data.matches, 8).filter((m) => str(m.home) && str(m.away));
  return matches.length ? <ul class="s-matches">{matches.map((m, i) => <li key={i}><span dir="auto">{str(m.home)}</span><b dir="ltr">{str(m.score) || (num(m.at) !== null ? w.time(num(m.at)!) : "–")}</b><span dir="auto">{str(m.away)}</span><small>{str(m.state) || (num(m.at) !== null ? w.day(num(m.at)!) : "")}</small></li>)}</ul> : null;
}
function Events({ data }: { data: Raw }) {
  const w = writing.value, events = list(data.events, 6).filter((e) => str(e.title));
  return events.length ? <ul class="s-lines">{events.map((e, i) => <li key={i}><a dir="auto" {...linkProps(str(e.url))}>{str(e.title)}</a><small>{num(e.at) !== null && <b>{w.moment(num(e.at)!)}</b>}<span dir="auto">{str(e.place)}</span></small></li>)}</ul> : null;
}
function Recipe({ data }: { data: Raw }) {
  const words = say.value, w = writing.value, parts = (Array.isArray(data.parts) ? data.parts.slice(0, 40) : []).map(str).filter(Boolean);
  if (!parts.length) return null;
  return <div class="s-recipe"><p>{[num(data.minutes) !== null && words.minutes(w.number(num(data.minutes)!)), str(data.serves) && words.serves(str(data.serves))].filter(Boolean).join(", ")}</p><ul>{parts.map((p) => <li key={p} dir="auto">{p}</li>)}</ul></div>;
}
function Facts({ data, weekday }: { data: Raw; weekday: boolean }) {
  const facts = (Array.isArray(data.facts) ? data.facts.slice(0, 20) : []).filter((f): f is [string, string] => Array.isArray(f) && !!str(f[0]) && !!str(f[1]));
  return facts.length ? <dl class="s-facts">{facts.map(([name, value], i) => <div key={i}><dt dir="auto">{name}</dt><dd dir="auto">{writing.value.dated(value, weekday)}</dd></div>)}</dl> : null;
}

const body = (kind: string, data: Raw) => {
  switch (kind) {
    case "weather": return Weather({ data });
    case "sun": return Sun({ data });
    case "currency": case "crypto": case "stock": return (num(data.value) ?? 0) > 0 && str(data.from) && str(data.to) ? <Price data={data} kind={kind} /> : null;
    case "definition": return Definition({ data });
    case "translation": return Translation({ data });
    case "sport": return Sport({ data });
    case "event": return Events({ data });
    case "recipe": return Recipe({ data });
    default: return Facts({ data, weekday: kind === "holidays" });
  }
};

export function CardBlock({ card }: { card: Card }) {
  const words = say.value, w = writing.value, waiting = card.data === null && !card.gap;
  // It was given room before anything was known, so it keeps to that room, whatever comes.
  const held = useRef(false);
  held.current ||= waiting;
  const inside = waiting || card.data === null ? null : body(card.kind, raw(card.data));
  if (!waiting && !inside && !card.gap && !held.current) return null;
  return (
    <>
      <Side name={words.cardOf[card.kind] ?? card.title}>
        {words.cardOf[card.kind] && <span class="s-meta" dir="auto">{card.title}</span>}
        {card.source ? !waiting && <a class="s-meta" {...linkProps(card.url)}>{sourceName(card.source)}</a> : inside && <span class="s-meta">{words.workedOut}</span>}
        {inside && card.at !== null && <span class="s-meta">{words.asOf(w.moment(card.at))}</span>}
      </Side>
      <div class="s-says s-card" data-card={card.kind} data-held={held.current || undefined} aria-busy={waiting}>
        {waiting ? <p class="second" role="status">{words.starting}</p> : inside}
        {!waiting && (card.gap || !inside) && <p class="second" dir="auto">{words.gap}{card.gap ? `: ${card.gap}` : ""}</p>}
      </div>
    </>
  );
}
