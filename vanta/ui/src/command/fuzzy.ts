// Finds entries from a few letters: the start of the text, whole words, initials (`npw` finds "New private window"), and one
// or two typing mistakes in longer words. The same rules as `vanta-core/src/fuzzy.rs`, here because Ctrl+K searches what
// only the interface knows and may not wait for an answer.

const ODD: Record<string, string> = { ı: "i", ł: "l", ø: "o", đ: "d", ð: "d", ħ: "h", ß: "ss", æ: "ae", œ: "oe", þ: "th" };
/** Small letters without accents. Marks of other scripts carry meaning, so only the Latin, Greek and Cyrillic ones go. */
export const fold = (text: string) =>
  /^[\x20-\x7e]*$/.test(text) ? text.toLowerCase() : text.toLowerCase().normalize("NFD").replace(/[\u0300-\u036f]/g, "").normalize("NFC").replace(/[ıłøđðħßæœþ]/g, (c) => ODD[c]!);

const WORD = /[\p{L}\p{N}]/u;
interface Field {
  text: string;
  /** Where each folded letter is in the original. Nothing when they are in the same places. */
  at?: number[];
  /** 1 where a word begins, or a hump in `camelCase`. */
  start: Uint8Array;
  /** Which letters are in it at all, to pass over hopeless entries quickly. */
  has: number;
}
const bit = (code: number) => 1 << (code >= 97 && code <= 122 ? code - 97 : 26 + (code % 6));
function field(original: string): Field {
  const text = fold(original), start = new Uint8Array(text.length + 1);
  let at: number[] | undefined, whole = original, has = 0;
  if (text.length !== original.length) {
    // Letters that became two, or marks that went: each folded letter remembers where it came from.
    at = [];
    whole = "";
    for (let i = 0; i < original.length;) {
      const c = String.fromCodePoint(original.codePointAt(i)!);
      for (const _ of fold(c).split("")) at.push(i), (whole += c[0]);
      i += c.length;
    }
    if (at.length !== text.length) at = undefined;
  }
  let before = " ";
  for (let i = 0; i < text.length; i++) {
    const c = whole[i] ?? " ", code = text.charCodeAt(i);
    has |= bit(code);
    const letter = code < 128 ? (code >= 97 && code <= 122) || (code >= 48 && code <= 57) : WORD.test(c);
    if (letter && (!WORD.test(before) || (c >= "A" && c <= "Z" && !(before >= "A" && before <= "Z")) || /\d/.test(c) !== /\d/.test(before))) start[i] = 1;
    before = c;
  }
  return { text, at, start, has };
}

/** A text got ready to be searched: its main words first, then others that count for less. Keep it as long as the text stays. */
export type Ready = readonly Field[];
export const ready = (...texts: string[]): Ready => texts.map(field);

export interface Query {
  words: { text: string; has: number }[];
}
export const query = (text: string): Query => ({ words: fold(text).split(/\s+/).filter(Boolean).slice(0, 12).map((word) => ({ text: word, has: field(word).has })) });

/** Every letter of `word` from `at` on. */
type Found = [score: number, at: number, length: number, letters?: number[]];

/** The word as one piece. The start of the text beats the start of a word, which beats the middle of one. */
function piece(word: string, { text, start }: Field): Found | undefined {
  let best: Found | undefined;
  for (let at = text.indexOf(word); at >= 0; at = text.indexOf(word, at + 1)) {
    const end = at + word.length, whole = end === text.length || start[end] === 1 || !WORD.test(text[end]!), begins = start[at] === 1 || !WORD.test(word[0]!);
    const score = (at === 0 ? (whole ? 2000 : 1800) : begins ? (whole ? 1700 : 1500) : 1000) - Math.min(at, 50) - Math.min(text.length, 100) / 2;
    if (!best || score > best[0]) best = [score, at, word.length];
    if (begins && best[0] >= 1600) break;
  }
  return best;
}

/** The letters in order, each gap jumping to the start of a word. */
function initials(word: string, { text, start }: Field): Found | undefined {
  if (word.length < 2) return;
  from: for (let first = 0; first < text.length; first++) {
    if (!start[first] || text[first] !== word[0]) continue;
    const at = [first];
    let jumps = 0;
    for (const c of word.slice(1)) {
      let next = at.at(-1)! + 1;
      if (text[next] !== c) {
        while (next < text.length && !(start[next] && text[next] === c)) next++;
        if (next >= text.length) continue from;
        jumps++;
      }
      at.push(next);
    }
    return [900 - Math.min(jumps * 20, 300) - Math.min(first, 50), first, 0, at];
  }
  return;
}

/** At most `most` letters wrong, missing, too many or swapped. The word in the text may go on after what was typed. */
function mistyped(word: string, most: number, { text, start }: Field): Found | undefined {
  let best: Found | undefined;
  for (let from = 0; from < text.length; from++) {
    if (!start[from] || (text[from] !== word[0] && text[from + 1] !== word[1] && text[from] !== word[1])) continue;
    const rest = text.slice(from, from + word.length + most);
    if (rest.length + most < word.length) continue;
    const [wrong, length] = distance(word, rest);
    const score = 800 - 200 * wrong - Math.min(from, 50);
    if (wrong <= most && length && (!best || score > best[0])) best = [score, from, length];
  }
  return best;
}
/** The fewest mistakes between `word` and any beginning of `text`, and how long that beginning is. */
function distance(word: string, text: string): [number, number] {
  let two: number[] = [], one = Array.from({ length: text.length + 1 }, (_, i) => i);
  for (let r = 1; r <= word.length; r++) {
    const row = [r];
    for (let c = 1; c <= text.length; c++) {
      row[c] = Math.min(one[c - 1]! + (word[r - 1] === text[c - 1] ? 0 : 1), one[c]! + 1, row[c - 1]! + 1);
      if (r > 1 && c > 1 && word[r - 1] === text[c - 2] && word[r - 2] === text[c - 1]) row[c] = Math.min(row[c]!, two[c - 2]! + 1);
    }
    [two, one] = [one, row];
  }
  let end = 0;
  one.forEach((wrong, c) => wrong <= one[end]! && (end = c));
  return [one[end]!, end];
}

const ones = (n: number) => {
  let count = 0;
  for (; n; n &= n - 1) count++;
  return count;
};
function find(word: Query["words"][number], field: Field): Found | undefined {
  const missing = ones(word.has & ~field.has), mistakes = Math.min(Math.floor(word.text.length / 4), 2);
  if (missing > mistakes) return;
  return (missing ? undefined : (piece(word.text, field) ?? initials(word.text, field))) ?? (mistakes ? mistyped(word.text, mistakes, field) : undefined);
}

/** How well it fits; 0 when one of the words isn't in it. An empty query fits everything equally. */
export function score({ words }: Query, entry: Ready): number {
  let total = 0;
  for (const word of words) {
    let best = 0;
    entry.forEach((field, i) => {
      const found = find(word, field);
      if (found) best = Math.max(best, found[0] * (i ? 0.7 : 1));
    });
    if (!best) return 0;
    total += best;
  }
  return words.length ? total / words.length : 1;
}

/** The parts of the main text that fit, as start and end, in order. */
export function marks({ words }: Query, [main]: Ready): [number, number][] {
  if (!main) return [];
  const hit = new Set<number>();
  for (const word of words) {
    const found = find(word, main);
    found && (found[3] ?? Array.from({ length: found[2] }, (_, i) => found[1] + i)).forEach((i) => hit.add(i));
  }
  const spans: [number, number][] = [];
  for (const i of [...hit].sort((a, b) => a - b)) {
    const from = main.at?.[i] ?? i, last = spans.at(-1), to = (main.at?.[i + 1] ?? i + 1) || from + 1;
    if (last && last[1] >= from) last[1] = Math.max(last[1], to, from + 1);
    else spans.push([from, Math.max(to, from + 1)]);
  }
  return spans;
}
