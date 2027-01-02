// What stands around the results: a direct answer, who or what it is about, questions, related searches, and this computer's own.
import type { ComponentChildren } from "preact";
import type { About } from "../api/gen/About";
import type { Answer } from "../api/gen/Answer";
import type { Question } from "../api/gen/Question";
import type { Suggestion } from "../api/gen/Suggestion";
import { call } from "../bridge";
import { IconKey, tell } from "../controls";
import { Icon } from "../icons/Icon";
import { turned } from "./address";
import { copy } from "./do";
import { linkProps, Marked, Site } from "./Result";
import { opened, say, search, sourceName, to, words, writing } from "./state";
import { plain } from "./words";

/** The name of a block and where it is from, on the axis side. */
export const Side = ({ name, children }: { name: string; children?: ComponentChildren }) => <div class="s-from"><h2 class="s-label">{name}</h2>{children}</div>;

const Source = ({ answer }: { answer: Answer }) => (
  <p class="s-source"><Site of={answer.shown} path={false} /> <a class="link" dir="auto" {...linkProps(answer.url)}>{answer.title || answer.shown.host}</a>{answer.date !== null && <span>{writing.value.when(answer.date)}</span>}</p>
);

export function AnswerBlock({ answer }: { answer: Answer }) {
  const text = plain(answer.text), words = say.value;
  return (
    <>
      <Side name={words.answer}><span class="s-meta">{answer.url ? sourceName(answer.source) : words.workedOut}</span></Side>
      <div class="s-says">
        {answer.url ? (
          <>
            <p class="s-answer" dir="auto"><Marked of={answer.text} /></p>
            <Source answer={answer} />
            <p class="s-meta">{words.takenFrom}</p>
          </>
        ) : (
          <div class="s-sum">
            <span dir="ltr">{answer.asked} =</span>
            <output dir="auto">{text}</output>
            <IconKey icon="copy" label={words.copy} onClick={() => void copy(text)} />
          </div>
        )}
      </div>
    </>
  );
}

export function AboutBlock({ about }: { about: About }) {
  const words = say.value;
  return (
    <>
      <Side name={words.about}><a class="s-meta" {...linkProps(about.url)}>{sourceName(about.source)}</a></Side>
      <div class="s-says s-about">
        {about.picture && <figure><img src={about.picture.small} alt="" width={about.picture.width} height={about.picture.height} referrerpolicy="no-referrer" /><figcaption dir="auto">{[about.picture.author, about.picture.licence].filter(Boolean).join(", ")}</figcaption></figure>}
        <h2 dir="auto">{about.title}</h2>
        {about.short && <p class="second" dir="auto">{about.short}</p>}
        <p class="s-read" dir="auto">{about.text}</p>
        <dl class="s-facts">{about.facts.map(([name, value], i) => <div key={i}><dt dir="auto">{name}</dt><dd dir="auto">{writing.value.dated(value)}</dd></div>)}</dl>
        <p class="s-links">
          {about.website && <a class="link" {...linkProps(about.website)}>{words.website}</a>}
          {about.place && <a class="link" href={to({ ...turned(search.value, "maps"), text: about.title })}>{words.onMap}</a>}
          <a class="link" {...linkProps(about.url)}>{words.source}</a>
        </p>
      </div>
    </>
  );
}

export const Questions = ({ list }: { list: Question[] }) => (
  <>
    <Side name={say.value.questions} />
    <ul class="s-says s-questions">
      {list.map(({ question, answer }, i) => {
        const on = opened.value.includes(question);
        return (
          <li key={question} data-on={on || undefined}>
            <h3><button type="button" aria-expanded={on} aria-controls={`question ${i}`} onClick={() => void (opened.value = on ? opened.value.filter((q) => q !== question) : [...opened.value, question])}><Icon name="down" /><span dir="auto">{question}</span></button></h3>
            {on && <div id={`question ${i}`}><p class="s-read" dir="auto"><Marked of={answer.text} /></p><Source answer={answer} /></div>}
          </li>
        );
      })}
    </ul>
  </>
);

export const Related = ({ list }: { list: string[] }) => (
  <>
    <Side name={say.value.related} />
    <ul class="s-says s-related">{list.map((text) => <li key={text}><a href={to(words(text))}><Icon name="search" /><span dir="auto">{text}</span></a></li>)}</ul>
  </>
);

const WHERE = { tab: "tab", bookmark: "bookmark" } as Record<string, "tab" | "bookmark">;
export function Personal({ list }: { list: Suggestion[] }) {
  const words = say.value;
  return (
    <>
      <Side name={words.here} />
      <ul class="s-says s-personal">
        {list.map((item) => {
          const inside = <><Icon name={WHERE[item.kind] ?? "history"} /><span dir="auto" class="cut">{item.title}</span><small>{item.kind === "tab" ? words.openTab : item.kind === "bookmark" ? words.bookmark : words.inHistory}, <span dir="ltr">{item.shown.split("/")[0]}</span></small></>;
          return <li key={item.url + item.tab}>{item.tab ? <button type="button" onClick={() => tell(call("search", { cmd: "show", tab: item.tab! }))}>{inside}</button> : <a {...linkProps(item.url)}>{inside}</a>}</li>;
        })}
      </ul>
    </>
  );
}
