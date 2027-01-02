// The round dials: what the assistant is doing, a focus timer, and a theme's metal as a swatch. The face is worked out once;
// the marks are drawn when a mark changes; the pointer turns by itself, so nothing runs in between.
import type { ComponentChildren } from "preact";
import { useRef } from "preact/hooks";
import { theme } from "../look/look";
import { colours, isDark, metalOf, type Theme } from "../look/theme";
import { useCanvas, usePixels } from "./canvas";
import { Mark as Logo } from "./Mark";
import { disc } from "./metal";
import { countdown, minute, type Mark, type Second } from "./ring";
import "./dial.css";

const box = (size: number) => ({ width: `${size}px`, height: `${size}px` });

interface RingProps {
  size: number;
  marks: readonly Mark[];
  /** Where the marks begin and end, as shares of the radius. */
  inner: number;
  outer: number;
  /** Turns since the top. It may pass 1, so the pointer never has to run back. Without it there is no pointer and no metal. */
  turn?: number;
  pointer?: number;
  children?: ComponentChildren;
}
export function Ring({ size, marks, inner, outer, turn, pointer = 0, children }: RingProps) {
  const ref = useCanvas(
    (g, width, _h, token) => {
      const c = width / 2, lit = token("--mark"), unlit = token("--mark-off");
      g.lineWidth = width > 90 ? 1.6 : 1.3;
      marks.forEach(([length, bright], i) => {
        const a = (i / marks.length) * 2 * Math.PI, x = Math.sin(a), y = -Math.cos(a), from = c * inner, to = c * (inner + (outer - inner) * length);
        g.strokeStyle = bright > 0.2 ? lit : unlit;
        g.globalAlpha = bright > 0.2 ? 0.35 + 0.65 * bright : 0.8;
        g.beginPath();
        g.moveTo(c + x * from, c + y * from);
        g.lineTo(c + x * to, c + y * to);
        g.stroke();
      });
    },
    [size, inner, outer, marks],
  );
  const face = size * (inner - 0.05);
  return (
    <div class="ring" style={box(size)}>
      {turn !== undefined && <Disc size={face} theme={theme.value} shade />}
      <canvas ref={ref} aria-hidden="true" />
      {turn !== undefined && <div class="ring-hand" style={{ height: `${size}px`, rotate: `${turn}turn` }} aria-hidden="true">
        <span style={{ marginTop: `${(size * (1 - inner + 0.02)) / 2}px` }}><Hand size={pointer} /></span>
      </div>}
      {children && <div class="ring-words">{children}</div>}
    </div>
  );
}

/** The logo upside down: its point is out on the scale. */
const Hand = ({ size }: { size: number }) => <Logo class="ring-point" size={size} flat />;

/** A turned disc of a theme's metal. `shade` darkens it so that words can lie on it. */
function Disc({ size, theme, shade }: { size: number; theme: Theme; shade?: boolean }) {
  const metal = metalOf(theme);
  const ref = usePixels(JSON.stringify(metal), (ratio) => {
    const { data, width, height } = disc(Math.round(size * ratio), metal);
    return new ImageData(data, width, height);
  });
  return <canvas class="dial-metal disc" data-shade={shade} ref={ref} style={box(size)} aria-hidden="true" />;
}

const DOING = { listening: "Listening", reading: "Reading", thinking: "Thinking", writing: "Writing" };
/** The assistant's last minute. `seconds` grows by one each second something happens and keeps its last entry up to date;
 * while nothing happens, don't add any, and nothing moves. An empty one is the assistant at rest. */
export function AssistantDial({ seconds, busy, size = 120 }: { seconds: readonly Second[]; busy: boolean; size?: number }) {
  const last = seconds.at(-1);
  return (
    <div role="img" aria-label={busy && last ? DOING[last.doing] : "Ready"}>
      <Ring size={size} inner={0.66} outer={0.99} marks={minute(seconds)} turn={Math.max(0, seconds.length - 1) / 60} pointer={size * 0.15} />
    </div>
  );
}

/** A focus timer. Draw the time left as its child; `left` and `total` are milliseconds. */
export function FocusDial({ total, left, size = 196, children }: { total: number; left: number; size?: number; children?: ComponentChildren }) {
  const marks = countdown(total, left), shown = marks.filter(([, lit]) => lit === 1).length;
  // The same marks as long as no mark goes out, so the canvas is left alone for the seconds in between.
  const kept = useRef({ key: "", marks });
  if (kept.current.key !== `${total} ${shown}`) kept.current = { key: `${total} ${shown}`, marks };
  return <Ring size={size} inner={0.8} outer={0.98} marks={kept.current.marks} turn={left / total} pointer={size * 0.088}>{children}</Ring>;
}

/** What a theme is made of, for choosing one: its metal, its marks and its pointer. */
export function Swatch({ of, size = 68 }: { of: Theme; size?: number }) {
  const worn = colours(of), line = isDark(of) ? worn.mark : worn.point;
  return (
    <span class="swatch" style={{ ...box(size), "--ground": worn.bg, color: worn.point }}>
      <Disc size={size} theme={of} />
      <svg viewBox="-50 -50 100 100" aria-hidden="true" stroke={line} stroke-width="2">
        {Array.from({ length: 11 }, (_, i) => <path key={i} d="M0-43v7" transform={`rotate(${(i + 1) * 30})`} />)}
      </svg>
      <Hand size={size * 0.24} />
    </span>
  );
}
