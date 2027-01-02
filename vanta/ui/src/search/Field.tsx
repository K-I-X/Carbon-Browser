// The search field: the same suggestions, in the same list, as in the address bar. Enter always searches what was typed, unless
// another line was picked.
import { useLayoutEffect, useRef } from "preact/hooks";
import type { Suggestion } from "../api/gen/Suggestion";
import { Finder } from "../address/find";
import { lineId, Suggestions } from "../address/List";
import "../address/address.css";
import { call } from "../bridge";
import { IconKey, tell } from "../controls";
import { Icon } from "../icons/Icon";
import { copy, openBehind } from "./do";
import { go, say, search, to, words } from "./state";

const LIST = "s-suggestions";
let finder: Finder | undefined;

function open(item: Suggestion | string, behind: boolean) {
  const typed = typeof item === "string" ? item : item.title;
  if (!typed.trim()) return;
  if (typeof item !== "string" && item.kind === "answer") return void copy(item.url);
  if (typeof item !== "string" && item.kind === "tab" && item.tab && !behind) return tell(call("search", { cmd: "show", tab: item.tab }));
  // A line that only searches stays on this page; `!w otters` is another site's search, and says so.
  const elsewhere = typeof item !== "string" && (item.kind !== "search" || /(^|\s)!\S/.test(finder!.text.value));
  const url = elsewhere ? item.url : to(words(typed.trim()), undefined);
  if (behind) openBehind(new URL(url, location.href).href);
  else if (elsewhere) location.assign(url);
  else go(words(typed.trim()));
}

export function Field() {
  const of = (finder ??= new Finder()), input = useRef<HTMLInputElement>(null), box = useRef<HTMLDivElement>(null), composing = useRef(false);
  const at = of.at.value, items = of.items.value, item = items[at], up = of.open.value && items.length > 0;
  const typed = useRef(search.value.text);
  const shown = of.open.value ? (at > 0 && item ? (item.kind === "search" ? item.title : item.shown || item.url) : of.text.value) : typed.current;
  useLayoutEffect(() => {
    if (!composing.current && input.current!.value !== shown) input.current!.value = shown;
  }, [shown]);
  const type = (text: string) => ((typed.current = text), void of.type(text, false));

  const keyDown = (e: KeyboardEvent) => {
    if (e.isComposing || e.keyCode === 229) return;
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      if (up) of.move(e.key === "ArrowDown" ? 1 : -1);
      else type(typed.current);
    } else if (e.key === "Enter") {
      const wanted = of.open.value ? of.chosen : input.current!.value;
      open(wanted, e.ctrlKey);
      if (!e.ctrlKey) of.close();
    } else if (e.key === "Escape") {
      if (!of.open.value) return input.current!.blur();
      of.close();
      typed.current = input.current!.value = search.value.text;
    } else return;
    e.preventDefault();
  };
  return (
    <div class="s-field" ref={box} data-open={up || undefined} role="search" onFocusOut={(e) => box.current!.contains(e.relatedTarget as Node) || of.close()}>
      <div class="s-line">
        <Icon name="search" />
        <input
          ref={input} id="s-words" type="text" dir="auto" class="s-input" defaultValue={search.value.text} placeholder={say.value.placeholder} aria-label={say.value.search} autocomplete="off" autocapitalize="off" spellcheck={false} enterkeyhint="search"
          role="combobox" aria-autocomplete="list" aria-expanded={up} aria-controls={LIST} aria-activedescendant={up && at >= 0 ? lineId(LIST, at) : undefined} autofocus={!search.value.text}
          onInput={(e) => (composing.current ? undefined : type(e.currentTarget.value))} onKeyDown={keyDown} onCompositionStart={() => void (composing.current = true)} onCompositionEnd={(e) => ((composing.current = false), type(e.currentTarget.value))}
        />
        {(of.open.value ? of.text.value : typed.current) && <IconKey icon="close" label={say.value.clear} size="small" onClick={() => (type(""), input.current!.focus())} />}
      </div>
      {up && <div class="s-offers"><Suggestions of={of} id={LIST} pick={(picked, e) => open(picked, e.ctrlKey || e.button === 1)} /></div>}
    </div>
  );
}
