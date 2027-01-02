// The line one types in, for the address bar and the new tab page alike: completion that never fights the person, the keys,
// and the menu a text field needs.
import type { ComponentChildren } from "preact";
import { useLayoutEffect, useRef } from "preact/hooks";
import { call } from "../bridge";
import { contextMenu, tell, toast, type Items } from "../controls";
import { lineId } from "./List";
import { type Finder, go, type Offer, type Where } from "./find";

interface Props {
  of: Finder;
  /** The id of its list. */
  list: string;
  /** What stands in it while nobody types: the page's address, or nothing. */
  rest?: string;
  /** The same as the program has it, for copying. */
  real?: string;
  placeholder: string;
  /** It went somewhere, or the person gave up: away with the list. */
  done(): void;
  children?: ComponentChildren;
  field: { current: HTMLInputElement | null };
}

const whereFor = (e: { altKey: boolean; shiftKey: boolean; ctrlKey: boolean; button?: number }): Where =>
  e.altKey ? (e.shiftKey ? "background" : "tab") : e.shiftKey ? "window" : e.button === 1 || e.ctrlKey ? "background" : "here";

/** The mouse's version of the same keys: Ctrl or the wheel opens in the background, as on any link. */
export const pick = (of: Finder, done: () => void) => (item: Offer, e: MouseEvent) => {
  if (of.fill(item)) return;
  const where = whereFor(e);
  void go(item, where).then((went) => went && where !== "background" && done());
};

export function Line({ of, list, rest = "", real = rest, placeholder, done, field }: Props) {
  const typing = of.open.value || of.text.value !== "", at = of.at.value, item = of.items.value[at];
  // Moving through the list shows what each line would open; the lit first one is what was typed, so that stays.
  const shown = !typing ? rest : at > 0 && item ? (item.kind === "search" ? item.title : item.kind === "answer" ? of.text.value : item.shown || item.url) : of.text.value + of.rest.value;
  const composing = useRef(false), first = useRef(false), away = useRef(false);

  useLayoutEffect(() => {
    const input = field.current!;
    // While an input method is at work the field is its own; any change would throw away what is being composed.
    if (composing.current) return;
    if (input.value !== shown) {
      input.value = shown;
      if (document.activeElement === input) input.setSelectionRange(shown.length, shown.length);
    }
    if (of.rest.value && at <= 0 && document.activeElement === input) input.setSelectionRange(of.text.value.length, shown.length, "backward");
    // Also for a letter that only took over one of the completion: `shown` is the same then, the field isn't.
  }, [shown, at, of.text.value]);

  const read = (e: InputEvent & { currentTarget: HTMLInputElement }) => {
    const input = e.currentTarget, end = input.selectionEnd === input.value.length;
    void of.type(input.value, end && !composing.current && e.inputType !== undefined && !e.inputType.startsWith("delete") && !e.inputType.startsWith("history"));
  };
  const leave = () => {
    of.close();
    of.text.value = "";
  };
  const keyDown = (e: KeyboardEvent) => {
    if (e.isComposing || e.keyCode === 229) return;
    const input = field.current!;
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      if (of.open.value) of.move(e.key === "ArrowDown" ? 1 : -1);
      else void of.type(typing ? of.text.value : "", false);
    } else if (e.key === "Enter") {
      // Nothing was typed: the same address again.
      const chosen = typing ? of.chosen : real;
      if (of.fill(chosen)) return void e.preventDefault();
      const www = e.ctrlKey && /^[\w-]+$/.test(of.text.value.trim()) ? `www.${of.text.value.trim()}.com` : null;
      const where = e.ctrlKey && !www ? "here" : whereFor({ ...pressedKeys(e), ctrlKey: false });
      void go(www ?? chosen, where).then((went) => went && where !== "background" && (leave(), done()));
    } else if (e.key === "Escape") {
      // First it takes back what was typed, then it gives the keyboard to the page.
      if (typing) {
        leave();
        requestAnimationFrame(() => input.select());
      } else {
        leave();
        input.blur();
        tell(call("window", { cmd: "focusPage" }));
      }
    } else if (e.key === "Delete" && !e.shiftKey && of.open.value && input.value === of.text.value + of.rest.value && input.selectionStart === of.text.value.length) {
      // Only the completion goes, and Enter means what is left. One that is still on its way mustn't come back either.
      void of.type(of.text.value, false);
    } else return;
    e.preventDefault();
    e.stopPropagation();
  };

  /** The whole address and nothing typed: then what is copied is the real one, not the one made readable. */
  const whole = () => !typing && field.current!.selectionStart === 0 && field.current!.selectionEnd === field.current!.value.length && real !== "";
  const copy = (e: ClipboardEvent) => {
    if (!whole()) return;
    e.preventDefault();
    e.clipboardData!.setData("text/plain", real);
    if (e.type === "cut") void of.type("", false);
  };
  const insert = (text: string) => {
    field.current!.focus();
    // The only way that keeps Ctrl+Z working; it comes back as an ordinary `input` event.
    document.execCommand("insertText", false, text.replace(/\s*[\r\n]+\s*/g, " "));
  };
  const menu = (): Items => {
    const input = field.current!, some = input.selectionStart !== input.selectionEnd;
    const paste = (then: (text: string) => void) => void navigator.clipboard.readText().then((text) => text && then(text), () => toast({ text: "Press Ctrl+V to paste here.", icon: "paste" }));
    return [
      { label: "Cut", icon: "cut", keys: "Ctrl+X", off: !some, run: () => (input.focus(), document.execCommand("cut")) },
      { label: "Copy", icon: "copy", keys: "Ctrl+C", off: !some, run: () => (input.focus(), document.execCommand("copy")) },
      { label: "Paste", icon: "paste", keys: "Ctrl+V", run: () => paste(insert) },
      { label: "Paste and go", run: () => paste((text) => void go(text.replace(/\s*[\r\n]+\s*/g, " ")).then((went) => went && (leave(), done()))) },
      "-",
      { label: "Select all", keys: "Ctrl+A", off: !input.value, run: () => (input.focus(), input.select()) },
    ];
  };

  return (
    <input
      ref={field} class="a-input" type="text" aria-label="Address" role="combobox" aria-autocomplete="both" aria-expanded={of.open.value && of.items.value.length > 0} aria-controls={list}
      aria-activedescendant={at >= 0 && of.open.value ? lineId(list, at) : undefined} placeholder={placeholder} defaultValue={rest}
      autocomplete="off" autocapitalize="off" spellcheck={false} enterkeyhint="go"
      // An address reads from the left whatever it holds; words read the way they are written.
      dir={/^\s*[\w-]+:|^$/.test(shown) ? "ltr" : "auto"}
      onInput={read} onKeyDown={keyDown} onCopy={copy} onCut={copy}
      onPaste={(e) => {
        // A line break in an address is an accident of copying.
        const text = e.clipboardData?.getData("text/plain") ?? "";
        if (!/[\r\n]/.test(text)) return;
        e.preventDefault();
        insert(text.trim());
      }}
      onCompositionStart={() => void (composing.current = true)}
      onCompositionEnd={(e) => ((composing.current = false), void of.type(e.currentTarget.value, false))}
      // The first click takes the whole address, unless the person was marking a part of it. The next one sets the cursor.
      onPointerDown={(e) => void (first.current = document.activeElement !== e.currentTarget)}
      onClick={({ currentTarget: input }) => {
        const some = input.selectionEnd! - input.selectionStart!;
        // A moment later, because a press on what was still marked from last time only lets go of it after the click.
        if (first.current && (!some || some === input.value.length)) setTimeout(() => input.select());
        first.current = false;
      }}
      // By shortcut or Tab it is all taken at once; coming back from its own menu or from another window it is as it was left.
      onFocus={(e) => !first.current && !away.current && !(e.relatedTarget as Element | null)?.closest("#layers") && e.currentTarget.select()}
      onBlur={(e) => {
        away.current = document.activeElement === e.currentTarget;
        // What was typed stays there, as long as nothing was opened.
        if (!(e.relatedTarget as Element | null)?.closest("#layers")) of.close();
      }}
      onContextMenu={(e) => contextMenu(e, menu(), "Address")}
    />
  );
}
const pressedKeys = ({ altKey, shiftKey, ctrlKey }: KeyboardEvent) => ({ altKey, shiftKey, ctrlKey });
