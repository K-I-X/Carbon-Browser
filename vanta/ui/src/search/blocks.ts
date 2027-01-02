// The page as a list of blocks with names that stay the same from one answer to the next.
import type { About } from "../api/gen/About";
import type { Answer } from "../api/gen/Answer";
import type { Card } from "../api/gen/Card";
import type { Found } from "../api/gen/Found";
import type { Group } from "../api/gen/Group";
import type { Question } from "../api/gen/Question";
import type { Results } from "../api/gen/Results";
import type { Suggestion } from "../api/gen/Suggestion";

export type Block = { key: string } & (
  | { is: "answer"; answer: Answer }
  | { is: "card"; card: Card }
  | { is: "about"; about: About }
  | { is: "found"; found: Found }
  | { is: "group"; group: Group }
  /** What follows is from one source and keeps its order; with null the others go on. */
  | { is: "from"; source: string | null }
  | { is: "questions"; questions: Question[] }
  | { is: "related"; related: string[] }
  | { is: "personal"; personal: Suggestion[] }
);

/** Questions stand after this many results: low enough not to push the results away, high enough to be met. */
const QUESTIONS_AFTER = 5;
/** Without room beside the results, what belongs there stands between them: after the best ones, not before. */
const BESIDE_AFTER = 3;

export function blocks(r: Results, wide: boolean): { main: Block[]; side: Block[] } {
  const main: Block[] = [], side: Block[] = [];
  const first = <T>(list: T[], name: (item: T) => string, make: (item: T, key: string) => Block) => {
    const met = new Set<string>();
    for (const item of list) {
      const key = name(item);
      if (!met.has(key)) main.push(make(item, key));
      met.add(key);
    }
  };
  // Cards are kept a place under their kind before anybody knows what is in them.
  first(r.answers, (a) => `answer ${a.kind} ${a.url}`, (answer, key) => ({ key, is: "answer", answer }));
  first(r.cards, (c) => `card ${c.kind}`, (card, key) => ({ key, is: "card", card }));
  const beside: Block[] = [];
  if (r.about) beside.push({ key: "about", is: "about", about: r.about });
  if (r.personal.length) beside.push({ key: "personal", is: "personal", personal: r.personal });
  if (wide) side.push(...beside);
  // With hardly any results there is nothing it could stand between.
  else if (r.items.length < BESIDE_AFTER) main.push(...beside);

  const met = new Set<string>();
  const add = (found: Found) => {
    if (!met.has(found.url)) main.push({ key: found.url, is: "found", found });
    met.add(found.url);
  };
  let apart = false;
  const put = (group: Group) => {
    if (group.kind !== r.search.kind) return void main.push({ key: `group ${group.kind}`, is: "group", group });
    // Of the kind that was asked for: results of a source that may not be mixed with others.
    const left = group.items.filter((f) => !met.has(f.url));
    if (!left.length) return;
    main.push({ key: "from", is: "from", source: left[0]!.sources[0] ?? null });
    left.forEach(add);
    apart = true;
  };
  const groups = (after: number) => r.groups.filter((g) => g.after === after && g.items.length).forEach(put);
  groups(0);
  r.items.forEach((found, i) => {
    if (apart && !met.has(found.url)) main.push({ key: "others", is: "from", source: null }), (apart = false);
    add(found);
    if (!wide && i + 1 === BESIDE_AFTER) main.push(...beside);
    if (i + 1 === QUESTIONS_AFTER && r.questions.length) main.push({ key: "questions", is: "questions", questions: r.questions });
    groups(i + 1);
  });
  r.groups.filter((g) => g.after > r.items.length && g.items.length).forEach(put);
  // At the very end, and so only when nothing can come before them any more.
  if (r.done && r.items.length < QUESTIONS_AFTER && r.questions.length) main.push({ key: "questions", is: "questions", questions: r.questions });
  if (r.done && r.related.length) main.push({ key: "related", is: "related", related: r.related });
  return { main, side };
}
