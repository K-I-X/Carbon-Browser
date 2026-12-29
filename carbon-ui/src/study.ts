// The flashcards and quiz blocks a companion can put in a reply (AiInstructions StudyCards in MainWindow.Ai.cs). Study.tsx shows them.
export type Flashcard = { front: string; back: string }
export type Question = { question: string; options: string[]; answer: number; why: string }

/** JSON as models write it: LaTeX backslashes (\( \pi) that JSON doesn't allow, and a comma after the last item. */
function lenient(json: string): unknown {
  for (const text of [json, json.replace(/\\(?!["\\/bfnrtu])/g, "\\\\").replace(/,\s*([\]}])/g, "$1")]) try { return JSON.parse(text) } catch { /* try the next */ }
  return undefined
}
const words = (v: unknown, max: number) => typeof v === "string" || typeof v === "number" ? String(v).replace(/\s+/g, " ").trim().slice(0, max) : ""
const list = (json: string) => { const v = lenient(json); return Array.isArray(v) ? v.filter(x => x && typeof x === "object").slice(0, 100) as Record<string, unknown>[] : [] }

export const flashcardsOf = (json: string): Flashcard[] => list(json).map(c => ({ front: words(c.front, 500), back: words(c.back, 1000) })).filter(c => c.front && c.back)
/** Only questions that can be marked: two options or more, and an answer that's one of them (its place, or its text). */
export const quizOf = (json: string): Question[] => list(json).map(q => {
  const options = Array.isArray(q.options) ? q.options.map(o => words(o, 300)).filter(Boolean).slice(0, 8) : []
  const answer = typeof q.answer === "number" ? q.answer : options.indexOf(words(q.answer, 300))
  return { question: words(q.question, 600), options, answer, why: words(q.why, 800) }
}).filter(q => q.question && q.options.length > 1 && Number.isInteger(q.answer) && q.answer >= 0 && q.answer < q.options.length)

/** Tab-separated lines, which Quizlet and Anki both import. */
export const cardsText = (cards: Flashcard[]) => cards.map(c => c.front.replace(/\t/g, " ") + "\t" + c.back.replace(/\t/g, " ")).join("\n")
