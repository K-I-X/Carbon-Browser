// The blocker's own controls on the settings page: the levels, the person's own rules, and the lists.
import { useEffect, useRef, useState } from "preact/hooks";
import type { BlockList } from "../api/gen/BlockList";
import type { Renewed } from "../api/gen/Renewed";
import type { WrongRule } from "../api/gen/WrongRule";
import { call } from "../bridge";
import { Key } from "../controls";
import { same, set } from "../settings/change";
import { Pick, type Look } from "../settings/pick";
import { kept } from "../state/store";
import { now, number } from "./state";

const LEVELS: readonly Look[] = ([
  ["off", "Off", "Nothing is blocked. Harmful sites open too."],
  ["standard", "Standard", "Stops ads, trackers and harmful sites. Now and then a page misses something it needs: switch blocking off there, at the shield in the address bar."],
  ["strict", "Strict", "Also stops reports that pages send to other sites, and pages that reach for devices in your home network. Setting up a router, a printer or a lamp from a website may not work."],
] as const).map(([id, name, about]) => ({ id, name, about, values: { "blocking.level": id }, picture: null }));
export function Levels({ named }: { named: { "aria-labelledby": string } }) {
  const s = now.value;
  return (
    <>
      <Pick label="Blocking" labelledby={named["aria-labelledby"]} kind="lines" looks={LEVELS} still />
      {s && !s.ready && <p class="b-not" role="status">{s.failed ? `Nothing is blocked now. ${s.failed}` : "The rules are being loaded. Nothing is blocked until then."}</p>}
    </>
  );
}

const KEY = "blocking.rules";
export function Rules({ named, placeholder }: { named: { "aria-labelledby": string; "aria-describedby"?: string }; placeholder: string }) {
  const saved = ((kept.value[KEY] as string[] | undefined) ?? []).join("\n"), [text, type] = useState(saved), [wrong, found] = useState<(WrongRule & { of: string })[]>([]);
  const lines = text.split("\n"), latest = useRef(text);
  latest.current = text;
  // Undo, a reset or another window.
  useEffect(() => type(saved), [saved]);
  useEffect(() => {
    const soon = setTimeout(() => {
      const rules = text.split("\n");
      call<WrongRule[], "blocking">("blocking", { cmd: "check", rules }).then((list) => latest.current === text && found(list.map((w) => ({ ...w, of: rules[w.line - 1]! }))), (error: unknown) => console.error(error));
    }, 200);
    return () => clearTimeout(soon);
  }, [text]);
  const save = () => {
    const rules = latest.current.trimEnd() ? latest.current.trimEnd().split("\n") : [];
    if (!same(rules, kept.peek()[KEY] ?? [])) void set(KEY, rules);
  };
  useEffect(() => save, []);
  // A line that has changed since has nothing said about it until the program has read it again.
  const shown = wrong.filter((w) => lines[w.line - 1] === w.of), rules = lines.filter((l) => l.trim() && !l.startsWith("!")).length;
  return (
    <div class="b-rules">
      <div class="b-sheet scroll" data-lamp="rim">
        <div class="b-written">
          <div class="b-numbers" aria-hidden="true">{lines.map((_, i) => i + 1).join("\n")}</div>
          <textarea {...named} aria-describedby={`${named["aria-describedby"] ?? ""} b-wrong`} aria-invalid={shown.length > 0} wrap="off" spellcheck={false} autocomplete="off" dir="ltr" value={text} placeholder={placeholder} onInput={(e) => type(e.currentTarget.value)} onBlur={save} />
          {shown.map((w) => <p key={w.line} aria-hidden="true" style={{ "--at": w.line - 1 }}><b>{w.line}</b><span>{w.of}</span><em>{w.why}</em></p>)}
        </div>
      </div>
      <p class="second" id="b-wrong" role="status">
        {shown.length ? shown.slice(0, 3).map((w) => `Line ${w.line} is left out: ${w.why}.`).join(" ") + (shown.length > 3 ? ` ${shown.length - 3} more are left out.` : "") : rules ? `${number(rules)} ${rules === 1 ? "rule" : "rules"}` : ""}
      </p>
    </div>
  );
}

const WHAT = { ads: "Against ads. ", trackers: "Against trackers. ", other: "" } as const;
const since = new Intl.RelativeTimeFormat("en", { numeric: "auto" });
function ago(at: number) {
  const minutes = Math.round((Date.now() - at) / 60_000);
  return minutes < 1 ? "just now" : minutes < 60 ? since.format(-minutes, "minute") : minutes < 2880 ? since.format(-Math.round(minutes / 60), "hour") : since.format(-Math.round(minutes / 1440), "day");
}
const ageOf = ({ fetched, rules }: BlockList) => (fetched ? `Checked ${ago(fetched)}` : rules ? "Came with VANTA" : now.value?.ready ? "Not fetched yet" : "Not loaded");
const names = (list: string[]) => new Intl.ListFormat("en").format(list);
function newsOf({ new: fresh, failed }: Renewed) {
  const good = fresh.length ? `New: ${names(fresh)}. This counts from the next page on.` : failed.length ? "" : "Nothing new: all lists are up to date.";
  return [good, ...failed.map((f) => `${f.name} stays as it was: ${f.why}`)].filter(Boolean).join(" ");
}

export function Lists() {
  const [lists, take] = useState<BlockList[]>([]), [busy, work] = useState(false), [said, say] = useState("");
  const load = () => call<BlockList[], "blocking">("blocking", { cmd: "lists" }).then(take, (error: Error) => say(error.message));
  useEffect(() => void load(), [now.value?.ready, kept.value["blocking.annoyances"]]);
  const waits = lists.some((l) => !l.rules && !l.failed);
  // One that was just switched on is fetched first.
  useEffect(() => {
    if (!waits) return;
    const again = setInterval(load, 2000);
    return () => clearInterval(again);
  }, [waits]);
  const renew = () => {
    work(true);
    say("");
    call<Renewed, "blocking">("blocking", { cmd: "renew" }).then((r) => say(newsOf(r)), (error: Error) => say(error.message)).then(load).finally(() => work(false));
  };
  return (
    <section class="s-group b-lists">
      <h2>Lists</h2>
      <div class="s-row">
        <div class="s-words"><h3>Look for newer lists</h3><p>VANTA also does this by itself, every few hours or days, as each list asks. The servers that give them (GitHub and jsDelivr) see your computer's address.</p></div>
        <div class="s-control"><Key disabled={busy} onClick={renew}>{busy ? "Asking…" : "Look now"}</Key></div>
        <p class="b-news" role="status">{said}</p>
      </div>
      <ul>
        {lists.map((l) => (
          <li key={l.name}>
            <div><h3 dir="auto">{l.name}</h3><p>{WHAT[l.what]}Licence {l.licence}</p><p>{l.credit}</p>{l.failed && <p class="b-old">Couldn't be renewed: {l.failed}</p>}</div>
            <div><span>{l.rules ? `${number(l.rules)} rules` : "No rules"}</span><p>{ageOf(l)}</p></div>
          </li>
        ))}
      </ul>
    </section>
  );
}
