/** How much of a completion is still right after more was typed: `git|hub.com`, then h. Null when it isn't any more. */
export function carry(before: { text: string; rest: string }, text: string): string | null {
  const more = text.slice(before.text.length);
  return more && text.startsWith(before.text) && before.rest.toLowerCase().startsWith(more.toLowerCase()) ? before.rest.slice(more.length) : null;
}
