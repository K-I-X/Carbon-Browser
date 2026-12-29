import test from "node:test"
import assert from "node:assert/strict"
import { cardsText, flashcardsOf, quizOf } from "../src/study.ts"

test("flashcards, as models write them", () => {
  assert.deepEqual(flashcardsOf('[{"front":"Pi","back":"\\(\\pi\\) is 3.14"},{"front":"","back":"x"},{"front":"Two","back":2},]'), [{ front: "Pi", back: "\\(\\pi\\) is 3.14" }, { front: "Two", back: "2" }])
  for (const bad of ["", "{", '{"front":"a","back":"b"}', '["a"]', "null"]) assert.deepEqual(flashcardsOf(bad), [], bad)
  assert.equal(cardsText([{ front: "a\tb", back: "c" }, { front: "d", back: "e" }]), "a b\tc\nd\te")
})
test("a quiz keeps only questions that can be marked", () => {
  const q = (more: object) => ({ question: "Q", options: ["a", "b"], answer: 1, ...more })
  assert.deepEqual(quizOf(JSON.stringify([q({ why: "because" }), q({ answer: "a" }), q({ answer: 2 }), q({ answer: "z" }), q({ options: ["a"] }), q({ question: "" }), q({ answer: -1 })])).map(x => [x.answer, x.why]), [[1, "because"], [0, ""]])
})
