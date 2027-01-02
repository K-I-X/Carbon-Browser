// What is on the screen stays where it is. Results come in several answers; each new one is fitted below what the person has seen.

/** One thing on the page with a name that stays the same from one answer to the next. */
export interface Block {
  key: string;
}

/**
 * `shown` is the page as it is, `wanted` as the newest answer would have it, `seen` how many blocks from the top the person may
 * have looked at. Nothing seen moves or goes; everything else takes the wanted order after it.
 */
export function settle<B extends Block>(shown: readonly B[], wanted: readonly B[], seen: number): B[] {
  const fresh = new Map(wanted.map((b) => [b.key, b]));
  const kept = shown.slice(0, seen).map((b) => {
    const now = fresh.get(b.key) ?? b;
    fresh.delete(b.key);
    return now;
  });
  return [...kept, ...wanted.filter((b) => fresh.has(b.key))];
}

/** How many of the results stand lower than the newest answer wants them: those the person may ask to be put in order. */
export function late<B extends Block>(shown: readonly B[], wanted: readonly B[]): number {
  const at = new Map(shown.map((b, i) => [b.key, i]));
  let furthest = -1, count = 0;
  for (const { key } of wanted.toReversed()) {
    const here = at.get(key);
    if (here === undefined) continue;
    // Walking up the wanted order: whatever stands below something that should follow it is late.
    if (furthest >= 0 && here > furthest) count++;
    else furthest = here;
  }
  return count;
}
