import { useMemo } from "preact/hooks";

type Attach<E> = (element: E) => unknown;
/** One element, several refs: each may return how to end it. Made once, or every draw would take them off and put them on. */
export const useRefs = <E extends HTMLElement>(...refs: Attach<E>[]) => useMemo(() => (element: E | null) => {
  if (!element) return;
  const ends = refs.map((ref) => ref(element));
  return () => ends.forEach((end) => typeof end === "function" && (end as () => void)());
}, []);
