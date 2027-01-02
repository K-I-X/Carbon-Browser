// Every command with its shortcuts. Two commands can't share one: the program says who has it, and it can be taken from there.
import { useState } from "preact/hooks";
import type { Command } from "../api/gen/Command";
import { call } from "../bridge";
import { shortcuts } from "../command/commands";
import { query, ready, score } from "../command/fuzzy.ts";
import { ask, IconKey, Key, keyWords, Search, ShortcutField, tell } from "../controls";

/** Meanwhile every key comes here, also those that are shortcuts already. */
const record = (on: boolean) => tell(call("keys", { cmd: "record", on }));
function One({ command: c }: { command: Command }) {
  const [clash, say] = useState<{ text: string; keys: string[] } | null>(null), [adding, add] = useState(false);
  const save = (keys: string[], take = false) => call("keys", { cmd: "set", command: c.id, keys, take }).then(() => (say(null), add(false)), (error: Error) => say({ text: error.message, keys }));
  const change = (i: number, to: string | null) => void save(to ? c.keys.with(i, to).filter((k, n, all) => all.indexOf(k) === n) : c.keys.filter((_, n) => n !== i));
  return (
    <div class="s-key" data-wrong={clash ? "" : undefined}>
      <span class="cut">{c.title}</span>
      <div>
        {c.keys.map((k, i) => <ShortcutField key={k} onRecord={record} label={c.title} value={k} onChange={(to) => change(i, to)} />)}
        {(adding || !c.keys.length) && <ShortcutField key="new" onRecord={record} label={`${c.title}, another`} value={null} onChange={(to) => to && void save([...c.keys, to])} />}
      </div>
      <IconKey icon="plus" size="small" label={`Another shortcut for ${c.title}`} disabled={adding || !c.keys.length} onClick={() => add(true)} />
      <IconKey icon="reset" size="small" class="s-reset" label={`Reset ${c.title}`} data-off={!c.changed || undefined} tabIndex={c.changed ? 0 : -1} aria-hidden={!c.changed} onClick={() => tell(call("keys", { cmd: "reset", command: c.id }))} />
      {clash && <p role="alert">{clash.text} <Key onClick={() => void save(clash.keys, true)}>Use it here instead</Key><Key look="quiet" onClick={() => say(null)}>Leave it</Key></p>}
    </div>
  );
}
export function Keys() {
  const [text, type] = useState(""), asked = query(text), sign = text.trim().toLowerCase();
  // `ctrl t` finds what is done by it, `tab` what it is called.
  const fits = (c: Command) => !asked.words.length || score(asked, ready(c.title, c.group)) > 0 || c.keys.some((k) => keyWords(k).toLowerCase().includes(sign) || k.toLowerCase().includes(sign));
  const groups = Map.groupBy(shortcuts.value.filter(fits), (c) => c.group), changed = shortcuts.value.some((c) => c.changed);
  const all = async () => (await ask({ title: "Reset every shortcut?", text: "All commands get the shortcuts they came with.", yes: "Reset them", danger: true })).yes && tell(call("keys", { cmd: "reset", command: null }));
  return (
    <div class="s-keys">
      <div class="s-add"><Search label="Find a command or a shortcut" placeholder="Find a command or a shortcut" value={text} onInput={type} /><Key icon="reset" disabled={!changed} onClick={() => void all()}>Reset all</Key></div>
      {[...groups].map(([group, list]) => <section key={group}><h4>{group}</h4>{list.map((c) => <One key={c.id} command={c} />)}</section>)}
      {!groups.size && <p class="dim">No command fits.</p>}
    </div>
  );
}
