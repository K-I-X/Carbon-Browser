// Why a result stands where it does, each reason on the same scale, and what the person thinks of it.
import { signal } from "@preact/signals";
import type { Found } from "../api/gen/Found";
import type { Reason } from "../api/gen/Reason";
import { call } from "../bridge";
import { Answers, Choice, Field, Key, openDialog, tell, toast } from "../controls";
import { Scale } from "../dial/Scale";
import { alive, boot, flag, say, search, writing } from "./state";
import { plain } from "./words";

const Title = ({ found }: { found: Found }) => <p class="s-of"><b dir="auto">{plain(found.title)}</b><span dir="ltr">{found.shown.host}</span></p>;

export function openWhy(found: Found) {
  const reasons = signal<Reason[] | string | null>(null);
  alive().then(() => call<Reason[], "search">("search", { cmd: "why", url: found.url })).then((list) => void (reasons.value = list), (error: Error) => void (reasons.value = error.message));
  const Reasons = () => {
    const list = reasons.value, words = say.value;
    if (!list) return <p role="status">{words.starting}</p>;
    if (typeof list === "string") return <p role="alert">{list}</p>;
    if (!list.length) return <p>{words.whyNot}</p>;
    const by = (id: string) => (id === "you" ? words.you : (boot.value.lenses.find((l) => l.id === id)?.name ?? words.lens));
    return (
      <ul class="s-reasons">
        {list.map((r) => (
          <li key={r.text} data-against={r.share < 0 || undefined}>
            <span dir="auto">{r.text}{r.by && <small> {by(r.by)}</small>}</span>
            <span>{writing.value.number(r.share * 100)}%</span>
            <Scale marks={50} long={10} height={9} value={Math.min(1, Math.abs(r.share))} />
          </li>
        ))}
      </ul>
    );
  };
  openDialog(say.value.why, (close) => <><Title found={found} /><Reasons /><Answers><Key onClick={close}>{say.value.close}</Key></Answers></>, { width: 480 });
}

export function openJudge(found: Found) {
  const what = signal("good"), more = signal("");
  const Body = ({ close }: { close: () => void }) => {
    const words = say.value;
    const send = () => {
      const note = [what.value === "good" || what.value === "bad" ? "" : what.value, more.value.trim()].filter(Boolean).join(": ");
      tell(call("search", { cmd: "judge", search: search.value, url: found.url, good: what.value === "good", note }).then(() => void toast({ text: words.thanks, icon: "check", name: "judge" })));
      close();
    };
    return (
      <>
        <Title found={found} />
        <div class="s-stack"><Choice label={words.judge} value={what.value} onChange={(v) => void (what.value = v)} options={[{ value: "good", label: words.judgeGood }, { value: "bad", label: words.judgeBad }, { value: "old", label: words.judgeOld }, { value: "gone", label: words.judgeGone }]} /></div>
        <Field value={more.value} onInput={(v) => void (more.value = v)} label={words.judgeMore} placeholder={words.judgeMore} maxLength={500} />
        <p>{flag("search.feedback", false) ? words.judgeGoes : words.judgeStays}</p>
        <Answers><Key look="main" onClick={send}>{words.send}</Key><Key look="quiet" onClick={close}>{words.shut}</Key></Answers>
      </>
    );
  };
  openDialog(say.value.judge, (close) => <Body close={close} />, { width: 480 });
}
