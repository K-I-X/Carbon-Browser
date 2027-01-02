// An address as it may be seen. The program decides which part is the host (`address show`); this keeps its answers.
import { signal } from "@preact/signals";
import type { Shown } from "../api/gen/Shown";
import { call } from "../bridge";

const shown = signal(new Map<string, Shown>()), asked = new Set<string>();
/** Nothing until the program has answered, which takes a moment the first time: better than a guess at what the host is. */
export function parts(url: string): Shown | undefined {
  const known = shown.value.get(url);
  if (!known && !asked.has(url)) {
    asked.add(url);
    void call<Shown, "address">("address", { cmd: "show", url })
      .then((found) => void (shown.value = new Map([...shown.peek()].slice(-200)).set(url, found)), (error: unknown) => console.error(error))
      .finally(() => asked.delete(url));
  }
  return known;
}

/** For editing: the whole address, with the letters and digits of other alphabets readable. What could hide something stays coded. */
export const readable = (url: string) =>
  url.replace(/(?:%[89a-f][0-9a-f])+/gi, (part) => {
    try {
      const letters = decodeURIComponent(part);
      return /^[\p{L}\p{N}\p{M}]+$/u.test(letters) ? letters : part;
    } catch {
      return part;
    }
  });
