// The person's own search engines: any site with a search page. The ones that came with VANTA stand above, with their keywords.
import { useState } from "preact/hooks";
import type { Engine } from "../api/gen/Engine";
import { allEngines } from "../address/find";
import { Answers, Field, IconKey, Key, openDialog } from "../controls";

/** What is wrong with it, for each field. The program checks again and has the last word. */
export function wrongWith({ name, keyword, url }: Pick<Engine, "name" | "keyword" | "url">, others: readonly Engine[]) {
  const taken = others.find((e) => keyword && e.keyword.toLowerCase() === keyword.toLowerCase());
  return {
    name: name.trim() ? "" : "It needs a name.",
    keyword: /\s/.test(keyword.trim()) ? "One word, without spaces." : taken ? `${taken.name} has this keyword already.` : "",
    url: !/^https?:\/\/[^\s/]+\S*$/i.test(url.trim()) ? "An address that begins with https://." : url.includes("%s") ? "" : "Put %s where your words go.",
  };
}
function Form({ first, others, done, close }: { first: Engine; others: readonly Engine[]; done(engine: Engine): Promise<boolean>; close(): void }) {
  const [now, change] = useState(first), [tried, attempt] = useState(false), wrong = wrongWith(now, others), fine = !Object.values(wrong).some(Boolean);
  const field = (key: "name" | "keyword" | "url", label: string, placeholder: string) => (
    <label class="s-form"><span>{label}</span><Field label={label} value={now[key]} placeholder={placeholder} wrong={tried ? wrong[key] : ""} onInput={(text) => change({ ...now, [key]: text })} onKeyDown={(e) => e.key === "Enter" && !e.isComposing && void save()} autofocus={key === "name"} /></label>
  );
  const save = async () => {
    attempt(true);
    if (fine && (await done({ ...now, name: now.name.trim(), keyword: now.keyword.trim(), url: now.url.trim() }))) close();
  };
  return <>{field("name", "Name", "Library")}{field("keyword", "Keyword", "!l")}{field("url", "Address, with %s for your words", "https://example.com/search?q=%s")}<Answers><Key look="main" onClick={() => void save()}>Save</Key><Key look="quiet" onClick={close}>Cancel</Key></Answers></>;
}
export function Engines({ own, save }: { own: Engine[]; save(list: Engine[]): Promise<boolean> }) {
  const edit = (engine: Engine) => openDialog(engine.id ? `Change ${engine.name}` : "Add a search engine", (close) => (
    <Form first={engine} others={allEngines.value.filter((e) => e.id !== engine.id)} close={close} done={(to) => save(engine.id ? own.map((e) => (e.id === engine.id ? to : e)) : [...own, { ...to, id: crypto.randomUUID() }])} />
  ));
  return (
    <div class="s-lines" role="group" aria-label="Search engines">
      {allEngines.value.map((e) => (
        <div key={e.id} class="s-item">
          <span class="cut" dir="auto">{e.name}</span><kbd>{e.keyword}</kbd>
          {e.builtIn ? <small>came with VANTA</small> : <><IconKey icon="edit" size="small" label={`Change ${e.name}`} onClick={() => edit(e)} /><IconKey icon="close" size="small" label={`Remove ${e.name}`} onClick={() => void save(own.filter((o) => o.id !== e.id))} /></>}
        </div>
      ))}
      <div><Key icon="plus" onClick={() => edit({ id: "", name: "", keyword: "", url: "", suggest: "", builtIn: false })}>Add a search engine</Key></div>
    </div>
  );
}
