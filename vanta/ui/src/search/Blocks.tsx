// The page from top to bottom: results in lists, and the other blocks between them.
import type { ComponentChildren } from "preact";
import { AboutBlock, AnswerBlock, Personal, Questions, Related, Side } from "./Around";
import type { Block } from "./blocks";
import { CardBlock } from "./Card";
import { GroupBlock } from "./Group";
import { Result } from "./Result";
import { say, sourceName } from "./state";

const other = (block: Exclude<Block, { is: "found" }>) => {
  switch (block.is) {
    case "answer": return <AnswerBlock answer={block.answer} />;
    case "card": return <CardBlock card={block.card} />;
    case "about": return <AboutBlock about={block.about} />;
    case "from": return <><Side name={block.source ? say.value.ofOne(sourceName(block.source)) : say.value.others} /><div class="s-says s-apart">{block.source && <p class="second">{say.value.ownOrder}</p>}</div></>;
    case "group": return <GroupBlock group={block.group} />;
    case "questions": return <Questions list={block.questions} />;
    case "related": return <Related list={block.related} />;
    case "personal": return <Personal list={block.personal} />;
  }
};

export function Blocks({ of }: { of: Block[] }) {
  const out: ComponentChildren[] = [];
  let run: ComponentChildren[] = [], first = "";
  const close = () => {
    // Named after its first result: that one never goes from the top, so the list isn't drawn anew.
    if (run.length) out.push(<ol key={`list ${first}`} class="s-list">{run}</ol>);
    run = [];
  };
  for (const block of of) {
    if (block.is === "found") {
      if (!run.length) first = block.key;
      run.push(<Result key={block.key} found={block.found} />);
    } else {
      close();
      out.push(<section key={block.key} class="s-row s-block" data-block={block.key} data-is={block.is}>{other(block)}</section>);
    }
  }
  close();
  return <>{out}</>;
}
