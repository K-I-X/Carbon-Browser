// The page from top to bottom: results in lists, and the other blocks between them.
import type { ComponentChildren } from "preact";
import type { Block } from "./blocks";
import { Result } from "./Result";

export function Blocks({ of, beside = false }: { of: Block[]; beside?: boolean }) {
  const out: ComponentChildren[] = [];
  let run: ComponentChildren[] = [];
  const close = () => {
    if (run.length) out.push(<ol key={`list ${out.length}`} class="s-list">{run}</ol>);
    run = [];
  };
  for (const block of of) {
    if (block.is === "found") run.push(<Result key={block.key} found={block.found} />);
    else {
      close();
      void beside;
    }
  }
  close();
  return <>{out}</>;
}
