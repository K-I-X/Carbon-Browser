// Switch, tick box, a choice of a few, and a select.
import type { ButtonHTMLAttributes } from "preact";
import { useLayoutEffect, useRef } from "preact/hooks";
import { Icon } from "../icons/Icon";
import type { IconName } from "../icons/icons";
import { isOpen } from "./layer";
import { openMenu, type Items } from "./menu";
import { letters, px, typed } from "./words";

/** Either its own `label`, or `aria-labelledby` when the words stand beside it. */
type Named = Pick<ButtonHTMLAttributes<HTMLButtonElement>, "aria-labelledby" | "aria-describedby" | "id" | "disabled"> & { label?: string };

export const Switch = ({ on, onChange, label, ...rest }: Named & { on: boolean; onChange: (on: boolean) => void }) => (
  <button type="button" role="switch" class="v-switch" aria-checked={on} aria-label={label} {...rest} onClick={() => onChange(!on)} />
);

/** `on` is "mixed" when it stands for several things that differ. */
export const Tick = ({ on, onChange, label, children, ...rest }: Named & { on: boolean | "mixed"; onChange: (on: boolean) => void; children?: preact.ComponentChildren }) => (
  <button type="button" role="checkbox" class="v-tick" aria-checked={on} aria-label={label} {...rest} onClick={() => onChange(on !== true)}>
    <span>{on && <Icon name={on === "mixed" ? "minimize" : "check"} size={12} />}</span>
    {children}
  </button>
);

export interface Option<V extends string = string> {
  value: V;
  label: string;
  icon?: IconName;
  off?: boolean;
  /** A few quiet words at the right, in a select. */
  note?: string;
}
type Picks<V extends string> = Named & { options: readonly (Option<V> | V)[]; value: V; onChange: (value: V) => void };
const full = <V extends string>(o: Option<V> | V): Option<V> => (typeof o === "string" ? { value: o, label: o } : o);

/** Two to five choices side by side. One plate slides to the chosen one. */
export function Choice<V extends string>({ options, value, onChange, label, disabled, ...rest }: Picks<V>) {
  const box = useRef<HTMLDivElement>(null);
  const all = options.map(full);
  const words = all.map((o) => o.label).join();
  useLayoutEffect(() => {
    const element = box.current!;
    const measure = () => {
      const on = element.querySelector<HTMLElement>("[aria-checked=true]");
      element.style.setProperty("--x", `${on?.offsetLeft ?? 0}px`);
      element.style.setProperty("--w", `${on?.offsetWidth ?? 0}px`);
    };
    measure();
    const seen = new ResizeObserver(measure);
    seen.observe(element);
    return () => seen.disconnect();
  }, [value, words]);
  const keyDown = (e: KeyboardEvent) => {
    const by = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
    const can = all.filter((o) => !o.off);
    const to = by ? can[(can.findIndex((o) => o.value === value) + by + can.length) % can.length] : e.key === "Home" ? can[0] : e.key === "End" ? can.at(-1) : undefined;
    if (!to) return;
    e.preventDefault();
    onChange(to.value);
    box.current!.querySelectorAll<HTMLElement>("button")[all.indexOf(to)]!.focus();
  };
  return (
    <div class="v-choice" role="radiogroup" aria-label={label} aria-disabled={disabled} {...rest} ref={box} onKeyDown={keyDown}>
      {all.map((o, i) => (
        <button key={o.value} type="button" role="radio" aria-checked={o.value === value} disabled={disabled || o.off} tabIndex={o.value === value || (i === 0 && !all.some((a) => a.value === value)) ? 0 : -1} onClick={() => onChange(o.value)}>
          {o.icon && <Icon name={o.icon} />}
          {/* As wide as it is when bold, so choosing one doesn't move the others. */}
          <span data-words={o.label}>{o.label}</span>
        </button>
      ))}
    </div>
  );
}

/** One of many. Letters pick without opening it, as everywhere in Windows. */
export function Select<V extends string>({ options, value, onChange, label, placeholder = "Choose", width, ...rest }: Picks<V> & { placeholder?: string; width?: number | string }) {
  const box = useRef<HTMLButtonElement>(null);
  const word = useRef(letters()).current;
  const all = options.map(full);
  const now = all.find((o) => o.value === value);
  const open = isOpen(box.current);
  const show = (keyboard: boolean) => {
    const items: Items = all.map((o) => ({ label: o.label, icon: o.icon, note: o.note, off: o.off, on: o.value === value, run: () => o.value !== value && onChange(o.value) }));
    openMenu(box.current!, items, label ?? "Choose", { keyboard, list: true, wide: true });
  };
  const keyDown = (e: KeyboardEvent) => {
    if (["ArrowDown", "ArrowUp", "Enter", " "].includes(e.key)) show(true);
    else if (e.key.length === 1 && !e.ctrlKey && !e.altKey && !e.metaKey) {
      const can = all.filter((o) => !o.off);
      const to = can[typed(can.map((o) => o.label), word(e.key), can.findIndex((o) => o.value === value))];
      if (to && to.value !== value) onChange(to.value);
    } else return;
    e.preventDefault();
  };
  return (
    <button
      type="button" role="combobox" class="v-select" aria-haspopup="listbox" aria-expanded={open} aria-label={label} {...rest} ref={box} style={{ width: px(width) }} onKeyDown={keyDown}
      onPointerDown={(e) => e.button === 0 && e.pointerType === "mouse" && show(false)}
      // Without a mouse and without a key press it is a screen reader that asks.
      onClick={(e) => (e as unknown as PointerEvent).pointerType !== "mouse" && show(e.detail === 0)}
    >
      {now?.icon && <Icon name={now.icon} />}
      <span class={now ? "cut" : "cut dim"} dir="auto">{now?.label ?? placeholder}</span>
      <Icon name="down" size={14} />
    </button>
  );
}
