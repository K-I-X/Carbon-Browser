import { useState } from "react"
import { Check, Copy, RotateCcw, Shuffle, X } from "lucide-react"
import { Button } from "@/components/ui/button"
import { Spinner } from "@/components/ui/spinner"
import { cardsText, flashcardsOf, quizOf, type Flashcard, type Question } from "./study"
import { cn } from "@/lib/utils"

// Flashcards and quizzes in a chat reply: a companion writes a flashcards or quiz block, and the chat shows it as cards to
// use right there. Nothing is sent while you study; "Explain what I missed" asks in the chat.
type Ask = (text: string) => void

/// The card for a block, or null when it isn't one (its text shows instead). writing: the reply is still coming in.
export function studyCard(kind: string, json: string, writing: boolean, onAsk?: Ask, onCopy?: (text: string) => void) {
 if (kind === "flashcards") { const cards = flashcardsOf(json); if (cards.length && !writing) return <Flashcards cards={cards} onAsk={onAsk} onCopy={onCopy} /> }
 if (kind === "quiz") { const quiz = quizOf(json); if (quiz.length && !writing) return <Quiz quiz={quiz} onAsk={onAsk} /> }
 return writing ? <p className="study-wait"><Spinner />{kind === "quiz" ? "Writing your quiz…" : "Making your flashcards…"}</p> : null
}

function Flashcards({ cards, onAsk, onCopy }: { cards: Flashcard[]; onAsk?: Ask; onCopy?: (text: string) => void }) {
 const [deck, setDeck] = useState(cards)
 const [at, setAt] = useState(0)
 const [back, setBack] = useState(false)
 const [missed, setMissed] = useState<Flashcard[]>([])
 const start = (list: Flashcard[]) => { setDeck(list); setAt(0); setBack(false); setMissed([]) }
 const next = (knew: boolean) => { if (!knew) setMissed([...missed, card]); setAt(at + 1); setBack(false) }
 const card = deck[at]
 return <section className="study" aria-label="Flashcards">
  <header><strong>Flashcards</strong><span>{card ? `${at + 1} of ${deck.length}` : "Done"}</span>
   <Button variant="ghost" size="icon-sm" aria-label="Shuffle" title="Shuffle" onClick={() => start([...deck].map(c => [Math.random(), c] as const).sort((a, b) => a[0] - b[0]).map(c => c[1]))}><Shuffle /></Button>
   {onCopy && <Button variant="ghost" size="icon-sm" aria-label="Copy all, for Quizlet or Anki" title="Copy all, for Quizlet or Anki" onClick={() => onCopy(cardsText(cards))}><Copy /></Button>}</header>
  {card ? <>
   <button type="button" key={at} className={cn("flashcard", back && "is-back")} aria-live="polite" aria-label={back ? `Answer: ${card.back}` : `${card.front}. Press to see the answer`} onClick={() => setBack(!back)}>
    <span aria-hidden={back}>{card.front}</span><span aria-hidden={!back}>{card.back}</span></button>
   <footer>{back ? <><Button variant="outline" size="sm" onClick={() => next(false)}><RotateCcw />Still learning</Button><Button size="sm" onClick={() => next(true)}><Check />I know it</Button></>
    : <Button variant="outline" size="sm" onClick={() => setBack(true)}>Show the answer</Button>}</footer>
  </> : <Done got={deck.length - missed.length} of={deck.length} what="cards you know">
   {missed.length > 0 && <Button size="sm" onClick={() => start(missed)}>Practice the {missed.length} you missed</Button>}
   {missed.length > 0 && onAsk && <Button variant="outline" size="sm" onClick={() => onAsk("Explain these more simply, with an example for each: " + missed.map(c => c.front).join("; "))}>Explain what I missed</Button>}
   <Button variant="outline" size="sm" onClick={() => start(cards)}><RotateCcw />Start over</Button>
  </Done>}
 </section>
}

function Quiz({ quiz, onAsk }: { quiz: Question[]; onAsk?: Ask }) {
 const [picks, setPicks] = useState<number[]>([])
 const [at, setAt] = useState(0)
 const q = quiz[at], pick = picks[at], missed = quiz.filter((x, i) => picks[i] !== x.answer)
 return <section className="study" aria-label="Quiz">
  <header><strong>Quiz</strong><span>{q ? `Question ${at + 1} of ${quiz.length}` : "Done"}</span></header>
  {q ? <>
   <p className="study-q">{q.question}</p>
   <div className="ask-options">{q.options.map((o, i) => <button key={i} type="button" className={cn("ask-option", pick !== undefined && i === q.answer && "is-right", pick === i && i !== q.answer && "is-wrong")} aria-pressed={pick === i} disabled={pick !== undefined}
    onClick={() => setPicks([...picks, i])}><span>{o}</span>{pick !== undefined && i === q.answer ? <Check aria-label="Right answer" /> : pick === i ? <X aria-label="Wrong" /> : null}</button>)}</div>
   {pick !== undefined && <><p className="study-why" role="status"><b>{pick === q.answer ? "Right." : "Not quite."}</b> {q.why}</p>
    <footer><Button size="sm" onClick={() => setAt(at + 1)}>{at + 1 < quiz.length ? "Next" : "See your score"}</Button></footer></>}
  </> : <Done got={quiz.length - missed.length} of={quiz.length} what="right">
   {missed.length > 0 && onAsk && <Button size="sm" onClick={() => onAsk("I got these quiz questions wrong. Explain each one simply:\n" + missed.map(m => "- " + m.question).join("\n"))}>Explain what I missed</Button>}
   <Button variant="outline" size="sm" onClick={() => { setPicks([]); setAt(0) }}><RotateCcw />Try again</Button>
  </Done>}
 </section>
}

function Done({ got, of, what, children }: { got: number; of: number; what: string; children: React.ReactNode }) {
 return <div className="study-done" role="status"><p><b>{got}</b> of {of} {what}</p><div className="study-bar" aria-hidden><i style={{ width: got / of * 100 + "%" }} /></div><footer>{children}</footer></div>
}
