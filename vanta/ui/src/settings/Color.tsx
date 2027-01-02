// A colour: a few to start from, then hue, strength and lightness on VANTA's own scales, or its number.
import { Field, openPopover, Slider } from "../controls";
import { useRef, useState } from "preact/hooks";
import { THEMES } from "../look/themes";
import { hexOf, hslOf } from "./hsl.ts";

const START = [...new Set(THEMES.map((t) => t.accent))];

function Body({ first, onInput, onDone }: { first: string; onInput(hex: string): void; onDone(hex: string): void }) {
  // Kept as three numbers, because grey has no hue to give back.
  const [[h, s, l], take] = useState(() => hslOf(first)), hex = hexOf(h, s, l), [wrong, tell] = useState("");
  const part = (i: 0 | 1 | 2, label: string, max: number, unit: string) => {
    const at = (v: number) => [h, s, l].with(i, v) as [number, number, number];
    return <label class="s-part"><span>{label}</span><Slider label={label} width={190} min={0} max={max} step={1} value={[h, s, l][i]!} say={(v) => `${v}${unit}`} onInput={(v) => (take(at(v)), onInput(hexOf(...at(v))))} onDone={(v) => onDone(hexOf(...at(v)))} /></label>;
  };
  const whole = (text: string) => {
    const [, found] = /^#?([0-9a-f]{6})$/i.exec(text.trim()) ?? [];
    tell(found ? "" : "Six digits, like #6fa8dc.");
    if (found) take(hslOf(`#${found}`)), onDone(`#${found.toLowerCase()}`);
  };
  return (
    <div class="s-color">
      <div class="s-swatches" role="group" aria-label="Accents of the themes">{START.map((c) => <button key={c} type="button" aria-label={c} aria-pressed={c === hex} style={{ "--c": c }} onClick={() => (take(hslOf(c)), tell(""), onDone(c))} />)}</div>
      {part(0, "Hue", 360, "°")}{part(1, "Strength", 100, "%")}{part(2, "Lightness", 100, "%")}
      <Field label="The colour's number" value={hex} wrong={wrong} onDone={whole} />
    </div>
  );
}
export function Color({ value, named, onInput, onDone }: { value: string; named: object; onInput(hex: string): void; onDone(hex: string): void }) {
  const key = useRef<HTMLButtonElement>(null);
  return <button type="button" class="s-color-key" {...named} aria-haspopup="dialog" ref={key} onClick={() => openPopover(key.current!, "Colour", () => <Body first={value} onInput={onInput} onDone={onDone} />, { align: "end", gap: 6 })}><i style={{ background: value }} />{value}</button>;
}
