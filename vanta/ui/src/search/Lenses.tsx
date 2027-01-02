// Lenses: lists of rules that change the order of what was found. Found, followed, written and tried here; what a rule does to the
// results on this page is shown while it is typed.
import { effect, signal } from "@preact/signals";
import { useEffect, useRef, useState } from "preact/hooks";
import type { Checked } from "../api/gen/Checked";
import type { Lens } from "../api/gen/Lens";
import type { Move } from "../api/gen/Move";
import { call } from "../bridge";
import { Field, Key, MenuKey, Search, Switch, tell, toast } from "../controls";
import { copy } from "./do";
import { alive, boot, go, results, say, search } from "./state";
import { plain } from "./words";

/** Gives the person a text as a file of their own. */
export function saveFile(name: string, text: string) {
  const link = document.createElement("a");
  link.href = URL.createObjectURL(new Blob([text], { type: "text/plain" }));
  link.download = `${name.replace(/[\\/:*?"<>|]/g, " ").trim() || "lens"}.goggle`;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 10_000);
}

const LONGEST = 2_000_000;
/** What is being written. It outlives the dialog and the page's reload, so closing by accident loses nothing. */
const draft = signal<{ id: string | null; text: string } | null>(JSON.parse(sessionStorage.getItem("lens") ?? "null"));
effect(() => {
  try {
    sessionStorage.setItem("lens", JSON.stringify(draft.value));
  } catch { /* Too long to keep twice. It is still there as long as the page is. */ }
});

export function Lenses({ change }: { change: (work: Promise<unknown>) => void }) {
  const words = say.value, [list, setList] = useState<Lens[] | null>(null), [find, setFind] = useState(""), [from, setFrom] = useState<string | null>(null), file = useRef<HTMLInputElement>(null);
  const load = () => call<Lens[], "search">("search", { cmd: "lenses" }).then((all) => {
    setList(all);
    boot.value = { ...boot.value, lenses: all.filter((l) => l.own || l.followed) };
  });
  useEffect(() => tell(load()), []);
  if (draft.value) return <Editor done={() => ((draft.value = null), tell(load()))} change={change} />;

  const now = search.value.lens, inUse = (l: Lens) => l.id === now;
  const write = (l: Lens, own: boolean) => void (draft.value = own ? { id: l.id, text: l.text } : { id: null, text: `! based on: ${l.name}${l.url && `, ${l.url}`}\n${l.text}` });
  const follow = (l: Lens, on: boolean) => {
    setList(list!.map((o) => (o === l ? { ...l, followed: on } : o)));
    tell(call("search", { cmd: "followLens", id: l.id, follow: on }).finally(load));
  };
  const remove = (l: Lens) => tell(call("search", { cmd: "removeLens", id: l.id }).then(load).then(() => {
    toast({ text: words.set.removed(l.name), icon: "trash", name: "lens", action: { label: words.undo, run: () => tell(call("search", { cmd: "saveLens", id: l.id, text: l.text }).then(load)) } });
  }));
  const fetch = (url: string, before?: Lens) => tell(call<Lens, "search">("search", { cmd: "fetchLens", url }).then((l) => {
    setFrom(null);
    toast({ text: before && before.text === l.text ? words.set.unchanged(l.name) : words.set.fetched(l.name), note: words.set.rules(l.rules), icon: "check", name: "lens" });
    return load();
  }));
  const read = (given: File | undefined) => {
    if (!given) return;
    if (given.size > LONGEST) return void toast({ text: words.set.tooBig, bad: true, icon: "warning" });
    tell(given.text().then((text) => void (draft.value = { id: null, text })));
  };
  const shown = list?.filter((l) => `${l.name} ${l.about} ${l.author}`.toLowerCase().includes(find.trim().toLowerCase()));
  return (
    <>
      <p class="s-note">{words.set.lensesAbout}</p>
      <div class="s-foot">
        <Key icon="plus" onClick={() => void (draft.value = { id: null, text: words.set.starter })}>{words.set.make}</Key>
        <Key onClick={() => file.current!.click()}>{words.set.file}</Key>
        <Key aria-expanded={from !== null} onClick={() => setFrom(from === null ? "" : null)}>{words.set.address}</Key>
        <input ref={file} type="file" accept=".goggle,.goggles,.txt,text/plain" hidden onChange={(e) => (read(e.currentTarget.files?.[0]), (e.currentTarget.value = ""))} />
      </div>
      {from !== null && <form class="s-add" onSubmit={(e) => (e.preventDefault(), fetch(from.trim()))}><Field autofocus type="url" label={words.set.addressHint} placeholder={words.set.addressHint} value={from} onInput={setFrom} /><Key type="submit" disabled={!/^https:\/\/\S+\.\S+/.test(from.trim())}>{words.set.fetch}</Key></form>}
      {(list?.length ?? 0) > 5 && <Search label={words.set.find} placeholder={words.set.find} value={find} onInput={setFind} />}
      {shown?.map((l) => (
        <div key={l.id} class="s-opt s-lens" data-now={inUse(l) || undefined}>
          <div><b dir="auto">{l.name}</b>{l.about && <small dir="auto">{l.about}</small>}<small class="s-by">{[l.own ? "" : words.set.by(l.author, l.licence), words.set.rules(l.rules)].filter(Boolean).join(", ")}</small></div>
          {search.value.text && <Key aria-pressed={inUse(l)} onClick={() => go(inUse(l) ? { lens: null } : { lens: l.id, plain: false })}>{inUse(l) ? words.set.stopUse : words.set.use}</Key>}
          {l.own ? <span class="s-always">{words.set.own}</span> : <label class="s-follow"><span>{words.set.follow}</span><Switch label={`${words.set.follow}: ${l.name}`} on={l.followed} onChange={(on) => follow(l, on)} /></label>}
          <MenuKey icon="more" label={`${words.set.more}: ${l.name}`} items={() => [
            l.own ? { label: words.set.change, icon: "edit", run: () => write(l, true) } : { label: words.set.copyChange, icon: "edit", run: () => write(l, false) },
            { label: words.set.save, icon: "download", run: () => saveFile(l.name, l.text) },
            ...(l.url ? [{ label: words.copyLink, icon: "link" as const, run: () => void copy(l.url) }, { label: words.set.check, icon: "reload" as const, run: () => fetch(l.url, l) }] : []),
            ...(l.own ? ["-" as const, { label: words.set.remove, icon: "trash" as const, run: () => remove(l) }] : []),
          ]} />
        </div>
      ))}
    </>
  );
}

function Editor({ done, change }: { done: () => void; change: (work: Promise<unknown>) => void }) {
  const words = say.value, { id, text } = draft.value!, box = useRef<HTMLTextAreaElement>(null);
  const [checked, setChecked] = useState<Checked | null>(null), [moves, setMoves] = useState<Move[] | null>(null);
  const type = (text: string) => void (draft.value = { id, text });
  useEffect(() => {
    let old = false;
    const timer = setTimeout(async () => {
      const now = await call<Checked, "search">("search", { cmd: "checkLens", text });
      if (old) return;
      setChecked(now);
      if (now.faults.length || !results.value?.items.length) return;
      await alive();
      const moved = await call<Move[], "search">("search", { cmd: "tryLens", text });
      if (!old) setMoves(moved);
    }, 200);
    return () => ((old = true), clearTimeout(timer));
  }, [text]);
  const toLine = (line: number) => {
    const at = text.split("\n").slice(0, line - 1).join("\n").length + (line > 1 ? 1 : 0), field = box.current!;
    field.focus();
    field.setSelectionRange(at, at + (text.split("\n")[line - 1]?.length ?? 0));
  };
  const keep = () => change(call<Lens, "search">("search", { cmd: "saveLens", id, text }).then((l) => {
    done();
    toast({ text: words.set.kept(l.name), icon: "check", name: "lens", action: search.value.text ? { label: words.set.use, run: () => go({ lens: l.id, plain: false }) } : undefined });
  }));
  return (
    <div class="s-write">
      <div>
        <label><span>{words.set.text}</span><textarea ref={box} class="s-text" dir="ltr" spellcheck={false} maxLength={LONGEST} value={text} aria-describedby="lens-faults" onInput={(e) => type(e.currentTarget.value)} autofocus /></label>
        <div id="lens-faults" role="status">
          {checked?.faults.length ? <ul class="s-faults">{checked.faults.slice(0, 6).map(([line, what]) => <li key={`${line} ${what}`}><button type="button" class="link" onClick={() => toLine(line)}>{words.set.line(`${line}`)}</button> <span dir="auto">{what}</span></li>)}</ul> : checked && <p class="s-note">{words.set.rules(checked.rules)}</p>}
        </div>
        <ul class="s-forms">{words.set.forms.map(([rule, what]) => <li key={rule}><button type="button" dir="ltr" onClick={() => (type(`${text.replace(/\n*$/, "")}\n${rule}\n`), box.current!.focus())}>{rule}</button><span>{what}</span></li>)}</ul>
        <div class="s-foot"><Key look="main" disabled={!checked || checked.faults.length > 0} onClick={keep}>{words.set.keep}</Key><Key look="quiet" onClick={done}>{words.set.cancel}</Key></div>
      </div>
      <section aria-label={words.set.moves}><h3>{words.set.moves}</h3>{results.value?.items.length ? moves && <Moves of={moves} /> : <p class="s-note">{words.set.nothingFound}</p>}</section>
    </div>
  );
}

const ROW = 38, WIDE = 64;
/** The places now and with the lens on two scales, and a line from each old place to its new one. */
function Moves({ of: moves }: { of: Move[] }) {
  const words = say.value, rows = moves.slice(0, 20), kept = rows.filter((m) => m.to !== null).length;
  const places = Math.max(rows.length, ...rows.map((m) => m.from)), middle = (n: number) => n * ROW - ROW / 2;
  const named = new Map(results.value?.items.map((f) => [f.url, f]));
  // Only what a rule names stands out. The others just make room.
  const how = (m: Move) => (m.to === null ? "out" : !m.rule || m.to === m.from ? undefined : m.to < m.from ? "up" : "down");
  return (
    <>
      {rows.every((m) => m.to === m.from) && <p class="s-note">{words.set.same}</p>}
      <div class="s-moves">
        <ol aria-hidden="true">{Array.from({ length: places }, (_, i) => <li key={i}>{i + 1}</li>)}</ol>
        <svg width={WIDE} height={places * ROW} aria-hidden="true">{rows.map((m, i) => <path key={m.url} data-how={how(m)} d={`M0 ${middle(m.from)}C${WIDE / 2} ${middle(m.from)} ${WIDE / 2} ${middle(i + 1)} ${WIDE} ${middle(i + 1)}`} />)}</svg>
        <ol>
          {rows.map((m, i) => {
            const found = named.get(m.url);
            return (
              <li key={m.url} data-how={how(m)}>
                <span>{i < kept ? i + 1 : ""}</span><div><b dir="auto" class="cut">{found ? plain(found.title) : m.url}</b>{how(m) === "out" ? <small>{words.set.left}</small> : m.to !== m.from && <small class="hidden">{words.set.was(`${m.from}`)}</small>}{m.rule && <code dir="ltr" class="cut">{m.rule}</code>}</div>
              </li>
            );
          })}
        </ol>
      </div>
    </>
  );
}
