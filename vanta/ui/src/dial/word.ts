// The lettering, built from the mark's two parts: a blade and a needle, every stroke running to a point. V is the mark, A is
// the mark turned over, N leans the blade on a needle, T hangs it from one. Each letter: where it starts, then its strokes.
export const WORD = {
  width: 454,
  letters: [
    [0, "M0 0H29L47.7 100H46.1ZM82 0H92L47.7 100H46.1Z"],
    [80, "M92 100H63L44.3 0H45.9ZM10 100H0L44.3 0H45.9ZM17 70H65.7L67.2 75H15Z"],
    [188, "M0 0H1.6L10 100H0ZM0 0H29L84 100H82.4ZM74 0H84V100H82.4Z"],
    [291, "M0 0H80V5H0ZM25.5 0H54.5L40.8 100H39.2Z"],
    [362, "M92 100H63L44.3 0H45.9ZM10 100H0L44.3 0H45.9ZM17 70H65.7L67.2 75H15Z"],
  ],
} as const;

/** A sturdier cut, for under 24 pixels high. */
export const WORD_SMALL = {
  width: 463,
  letters: [
    [0, "M0 0H24L49.9 100H43.9ZM79 0H92L49.9 100H43.9Z"],
    [83, "M92 100H68L42.1 0H48.1ZM13 100H0L42.1 0H48.1ZM18.1 70H67.8L70.4 78H15Z"],
    [194, "M0 0H6L13 100H0ZM0 0H24L84 100H78ZM71 0H84V100H78Z"],
    [298, "M0 0H80V8H0ZM28 0H52L43 100H37Z"],
    [371, "M92 100H68L42.1 0H48.1ZM13 100H0L42.1 0H48.1ZM18.1 70H67.8L70.4 78H15Z"],
  ],
} as const;
