import { call } from "../bridge";
import { IconKey, MenuKey, tell, toast } from "../controls";
import { Mark } from "../dial/Mark";
import { openSettings } from "./do";
import { Blocks } from "./Blocks";
import { Field } from "./Field";
import { Filters, Kinds } from "./Filters";
import { Places } from "./Places";
import { boot, main, results, say, search, side, to, trouble, wide, writing } from "./state";
import { Broken, End, Nothing, Notes, Status } from "./Status";
import { Tray } from "./Tray";
import { Wall } from "./Wall";

const save = (space: string, name: string) => tell(call<string, "search">("search", { cmd: "save", search: search.value, space }).then((id) =>
  void toast({ text: say.value.savedTo(name), icon: "bookmark", name: "saved", action: { label: say.value.undo, run: () => tell(call("search", { cmd: "unsave", id })) } })));

function Head() {
  const words = say.value, { spaces, space } = boot.value, asked = !!search.value.text.trim();
  return (
    <header class="s-head">
      <div class="s-row">
        <a class="s-mark" href="?" aria-label="VANTA Search"><Mark size={22} flat /></a>
        <Field />
        <div class="s-tools">
          {asked && spaces.length > 0 && <MenuKey icon="bookmark" label={words.save} wish={{ align: "end" }} items={() => spaces.map(([id, name]) => ({ label: name, note: id === space ? words.here && "" : undefined, icon: "space" as const, run: () => save(id, name) }))} />}
          <IconKey icon="settings" label={words.settings} onClick={() => openSettings()} />
        </div>
      </div>
    </header>
  );
}

function Pages() {
  const { page } = search.value, words = say.value, more = results.value?.more;
  if (page === 1 && !more) return null;
  return (
    <nav class="s-row s-pages" aria-label={words.page(writing.value.number(page))}>
      <div class="s-says">
        {page > 1 && <a class="v-key" href={to({ page: page - 1 })}>{words.previous}</a>}
        <span>{words.page(writing.value.number(page))}</span>
        {more && <a class="v-key" href={to({ page: page + 1 })} rel="next">{words.next}</a>}
      </div>
    </nav>
  );
}

const Welcome = () => <section class="s-row s-nothing"><div class="s-says"><h2>{say.value.welcome}</h2><p>{say.value.welcomeAbout}</p></div></section>;

export function Page() {
  const words = say.value, r = results.value, { text, kind } = search.value, asked = !!text.trim();
  const beside = wide.value && side.value.length > 0;
  const empty = !!r?.done && !main.value.some((b) => b.is !== "personal" && b.is !== "related") && !side.value.some((b) => b.is === "about");
  const full = kind === "images" || kind === "maps", list = () => main.value.flatMap((b) => (b.is === "found" ? b.found : []));
  return (
    <div class="s-page" data-kind={kind}>
      {asked && <a class="s-skip" href="#results">{words.toResults}</a>}
      <Head />
      {asked && <div class="s-row s-choices"><div class="s-says"><Kinds /><Filters /></div></div>}
      {!asked ? <Welcome /> : trouble.value ? <Broken /> : (
        <div class="s-body" data-wide={full || undefined} id="results" tabIndex={-1}>
          <main aria-label={words.kind[kind]}>
            <div class="s-row s-top"><div class="s-says"><Status /><Notes /></div></div>
            {empty && <Nothing />}
            {kind === "images" ? <Wall items={list()} /> : kind === "maps" ? !empty && <Places items={list()} /> : <Blocks of={main.value} />}
            {r?.done && !empty && <Pages />}
            <End />
          </main>
          {beside && <aside class="s-side" aria-label={words.about}><Blocks of={side.value} /></aside>}
        </div>
      )}
      <Tray />
    </div>
  );
}
