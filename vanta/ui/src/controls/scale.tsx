// The two scales: one to set a value on, one to read progress from. The pointer is VANTA's mark.
import { useMemo, useRef, useState } from "preact/hooks";
import { Mark } from "../dial/Mark";
import { life, NEEDLE, Spring } from "../motion";
import { graduate, px, snap } from "./words";

interface SliderProps {
  value: number;
  min: number;
  max: number;
  step: number;
  /** While it moves. */
  onInput: (value: number) => void;
  /** When it has come to rest: save it now. */
  onDone?: (value: number) => void;
  label?: string;
  "aria-labelledby"?: string;
  /** The value in words, for screen readers: `35%`. */
  say?: (value: number) => string;
  width?: number | string;
  disabled?: boolean;
}
export function Slider({ value, min, max, step, onInput, onDone, label, say, width = 220, disabled, ...rest }: SliderProps) {
  const box = useRef<HTMLDivElement>(null);
  const last = useRef(value), hand = useRef<HTMLSpanElement>(null), x = useRef(0);
  // The pointer's upper end comes after its point, as on the day's dial.
  const lean = useMemo(() => new Spring([0], NEEDLE, ([a]) => (hand.current!.style.rotate = a ? `${a.toFixed(2)}deg` : ""), 0.05), []);
  const [held, hold] = useState(false);
  const marks = useMemo(() => graduate(min, max, step), [min, max, step]);
  const share = (value - min) / (max - min || 1);

  const set = (to: number) => {
    to = snap(to, min, max, step);
    if (to !== last.current) onInput((last.current = to));
  };
  if (!held) last.current = value;
  const at = (e: PointerEvent) => {
    const { left, width } = box.current!.getBoundingClientRect();
    if (held && life.peek() === "full") {
      lean.speed[0] = Math.max(-260, Math.min(260, lean.speed[0]! - (e.clientX - x.current) * 14));
      lean.to([0]);
    }
    x.current = e.clientX;
    set(min + ((e.clientX - left) / width) * (max - min));
  };
  const keyDown = (e: KeyboardEvent) => {
    const big = Math.max(step, snap((max - min) / 10, 0, max - min, step));
    const by = { ArrowRight: step, ArrowUp: step, ArrowLeft: -step, ArrowDown: -step, PageUp: big, PageDown: -big, Home: min - max, End: max - min }[e.key];
    if (by === undefined || disabled) return;
    e.preventDefault();
    const before = last.current;
    set(before + by);
    if (last.current !== before) onDone?.(last.current);
  };
  const drop = () => {
    if (!held) return;
    hold(false);
    onDone?.(last.current);
  };
  return (
    <div
      class="v-slider" role="slider" tabIndex={disabled ? -1 : 0} aria-label={label} {...rest} aria-valuemin={min} aria-valuemax={max} aria-valuenow={value} aria-valuetext={say?.(value)} aria-disabled={disabled}
      ref={box} style={{ width: px(width), "--v": share }} data-held={held || undefined} onKeyDown={keyDown}
      onPointerDown={(e) => {
        if (e.button !== 0 || disabled) return;
        box.current!.setPointerCapture(e.pointerId);
        hold(true);
        at(e);
      }}
      onPointerMove={(e) => held && at(e)} onPointerUp={drop} onPointerCancel={drop} onLostPointerCapture={drop}
    >
      <svg width="100%" height="28" aria-hidden="true">
        {marks.map((m) => <line key={m.at} x1={`${m.at * 100}%`} x2={`${m.at * 100}%`} y1={m.long ? 16 : 21} y2="28" data-on={m.at <= share + 1e-6 || undefined} />)}
      </svg>
      <span class="v-pointer" ref={hand}><Mark size={15} flat /></span>
    </div>
  );
}

/** How far something is, 0 to 1. `marks` are its real stages (answered, readable, complete), drawn longer. Without a value
    nothing is lit: VANTA doesn't know, so it doesn't pretend to. */
export function Progress({ value, label, marks = [], say }: { value: number | null; label: string; marks?: number[]; say?: string }) {
  const known = value !== null;
  return (
    <div class="v-progress" role="progressbar" aria-label={label} aria-valuemin={0} aria-valuemax={100} aria-valuenow={known ? Math.round(value * 100) : undefined} aria-valuetext={say} style={{ "--v": known ? value : 0 }}>
      {marks.map((at) => <i key={at} style={{ "--at": at }} data-on={(known && value >= at) || undefined} />)}
    </div>
  );
}
