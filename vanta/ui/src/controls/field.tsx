// Text fields, the search field, and the field that takes a shortcut.
import type { ComponentChildren, TargetedKeyboardEvent } from "preact";
import { useId, useRef, useState } from "preact/hooks";
import { Icon } from "../icons/Icon";
import type { IconName } from "../icons/icons";
import { IconKey } from "./key";
import { keyWords, pressed, px } from "./words";

interface FieldProps {
  value: string;
  type?: "text" | "search" | "password" | "url";
  placeholder?: string;
  disabled?: boolean;
  autofocus?: boolean;
  maxLength?: number;
  spellcheck?: boolean;
  id?: string;
  class?: string;
  /** Other names and descriptions, when the words stand beside it. */
  "aria-labelledby"?: string;
  "aria-controls"?: string;
  "aria-activedescendant"?: string;
  "data-escape"?: string;
  onKeyDown?: (e: TargetedKeyboardEvent<HTMLInputElement>) => void;
  /** While typing. */
  onInput?: (value: string) => void;
  /** When done: Enter, or leaving the field. */
  onDone?: (value: string) => void;
  label?: string;
  icon?: IconName;
  /** What is wrong with what stands in it, as a sentence. */
  wrong?: string;
  /** At its right end. */
  children?: ComponentChildren;
  width?: number | string;
}
export function Field({ type = "text", value, onInput, onDone, label, icon, wrong, children, width, class: more = "", onKeyDown, ...rest }: FieldProps) {
  const id = useId();
  const [typing, setTyping] = useState<string | null>(null);
  const done = (text: string) => {
    setTyping(null);
    if (text !== value || onInput) onDone?.(text);
  };
  return (
    <div class={`v-field-box ${more}`} style={{ width: px(width) }}>
      <label class="v-field" data-lamp="rim" data-wrong={wrong ? "" : undefined}>
        {icon && <Icon name={icon} />}
        <input
          type={type as "text"} dir="auto" spellcheck={false} autocomplete="off" aria-label={label} aria-invalid={!!wrong} aria-describedby={wrong && id} {...rest}
          // Without `onInput` nobody else knows what is being typed until it is done.
          value={onInput ? value : (typing ?? value)}
          onInput={(e) => (onInput ? onInput(e.currentTarget.value) : setTyping(e.currentTarget.value))}
          onKeyDown={(e) => {
            onKeyDown?.(e);
            if (e.key === "Enter" && !e.isComposing) done(e.currentTarget.value);
          }}
          onBlur={(e) => done(e.currentTarget.value)}
        />
        {children}
      </label>
      {wrong && <p id={id} role="alert">{wrong}</p>}
    </div>
  );
}

/** Escape empties it first; only an empty one lets Escape close what it is in. */
export function Search({ value, onInput, ...rest }: Omit<FieldProps, "icon" | "children" | "onInput"> & { onInput: (value: string) => void }) {
  const box = useRef<HTMLDivElement>(null);
  const empty = () => {
    onInput("");
    box.current?.querySelector("input")?.focus();
  };
  return (
    <div ref={box} class="v-search">
      <Field
        type="search" icon="search" value={value} onInput={onInput} data-escape={value ? "" : undefined} {...rest}
        onKeyDown={(e) => (e.key === "Escape" && value ? (e.stopPropagation(), e.preventDefault(), empty()) : rest.onKeyDown?.(e))}
      >
        {value && <IconKey icon="close" label="Clear" size="small" onClick={empty} />}
      </Field>
    </div>
  );
}

/** Press it, then press the shortcut. `onRecord` tells the program to let every shortcut through meanwhile. */
export function ShortcutField({ value, onChange, label, onRecord, disabled }: { value: string | null; onChange: (shortcut: string | null) => void; label: string; onRecord?: (on: boolean) => void; disabled?: boolean }) {
  const [held, hold] = useState<string | null>(null);
  const on = held !== null;
  const stop = () => {
    if (!on) return;
    hold(null);
    onRecord?.(false);
  };
  const keyDown = (e: KeyboardEvent) => {
    if (!on) return;
    if (e.key === "Tab" && !e.ctrlKey && !e.altKey) return stop();
    e.preventDefault();
    e.stopPropagation();
    const shortcut = pressed(e);
    if (!shortcut) return hold(`${e.ctrlKey ? "Ctrl " : ""}${e.altKey ? "Alt " : ""}${e.shiftKey ? "Shift " : ""}`);
    if (shortcut !== "Escape") onChange(shortcut === "Backspace" || shortcut === "Delete" ? null : shortcut);
    stop();
  };
  return (
    <button
      type="button" class="v-shortcut" data-lamp="rim" aria-label={`${label}: ${on ? "press a shortcut" : value ? keyWords(value) : "no shortcut"}`} data-on={on || undefined} data-escape={on ? "" : undefined} disabled={disabled}
      onClick={() => !on && (hold(""), onRecord?.(true))} onKeyDown={keyDown} onKeyUp={() => on && hold("")} onBlur={stop}
    >
      <span aria-live="polite">{on ? held || "Press a shortcut" : value ? keyWords(value) : <span class="dim">None</span>}</span>
    </button>
  );
}
