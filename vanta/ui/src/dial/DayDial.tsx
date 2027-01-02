// The day as one large dial. Left of the pointer, minutes browsed in each five; right of it, what is planned. It can turn
// back to earlier days. Without history it is only a clock, and then it takes no focus and does not turn.
import { useEffect, useLayoutEffect, useRef, useState } from "preact/hooks";
import { calm, ms, theme } from "../look/look";
import { isDark, metalOf } from "../look/theme";
import { useCanvas, usePixels } from "./canvas";
import { angle, browsed, daysAway, HOUR, type Planned, SLICE, type Slice, sliceAt, spell, step, ticks, timeAt } from "./day";
import { Mark } from "./Mark";
import { FAN, fan } from "./metal";
import { useNow } from "./now";
import "./dial.css";

interface Props<S extends Slice, P extends Planned> {
  slices?: readonly S[];
  planned?: readonly P[];
  /** How far back there is anything to turn to. Without it, as far as `slices` goes. */
  since?: number;
  /** Called with the time under the pointer when the dial has turned, so the page can fetch that day. */
  onTurn?(middle: number): void;
  onSlice?(slice: S): void;
  onPlanned?(planned: P): void;
  /** Where the rim is highest, its radius, the width of the scale, how deep the metal reaches, and the pointer's size. */
  top?: number;
  radius?: number;
  band?: number;
  depth?: number;
  pointer?: number;
}

const clock = new Intl.DateTimeFormat(undefined, { hour: "numeric", minute: "2-digit" });
const date = new Intl.DateTimeFormat(undefined, { weekday: "long", day: "numeric", month: "long" });
const shortDay = new Intl.DateTimeFormat(undefined, { weekday: "short" });
const pen = new OffscreenCanvas(1, 1).getContext("2d")!;
/** About how wide a label is. */
const wide = (text: string) => {
  pen.font = '500 13px "National Park", sans-serif';
  return pen.measureText(text).width;
};
const px = (n: number) => `${n}px`;
const twelve = clock.resolvedOptions().hour12;

export function DayDial<S extends Slice, P extends Planned>(props: Props<S, P>) {
  const { slices = [], planned = [], onTurn, onSlice, onPlanned, top = 276, band = 54, depth = 640, pointer = 60 } = props;
  const now = useNow();
  const root = useRef<HTMLDivElement>(null);
  const [[width, height], resize] = useState([0, 0]);
  /** The time under the pointer, while that isn't now. */
  const [turned, turn] = useState<number | null>(null);
  const [chosen, choose] = useState<S | P | null>(null);
  const [byKey, setByKey] = useState(false);
  const goal = useRef<number | null>(null);
  const frame = useRef(0);

  const radius = props.radius ?? (width > 2900 ? 3000 : width > 2000 ? 1900 : 1180);
  const middle = turned ?? now;
  const since = Math.min(now, props.since ?? slices[0]?.at ?? now);
  const until = planned.reduce((last, p) => Math.max(last, p.at), now);
  const alive = since < now - HOUR || slices.length > 0 || planned.length > 0;

  useLayoutEffect(() => {
    const element = root.current!, read = () => resize([element.clientWidth, element.clientHeight]);
    read();
    const size = new ResizeObserver(read);
    size.observe(element);
    return () => (size.disconnect(), cancelAnimationFrame(frame.current));
  }, []);

  /** Turns like a damped needle: fast at first, settled in a third of a second. */
  const turnTo = (time: number) => {
    const to = Math.max(since, Math.min(until, time)), home = Math.abs(to - now) < 60_000;
    goal.current = to;
    cancelAnimationFrame(frame.current);
    let at = middle, before = performance.now();
    const go = (moment: number) => {
      at += (to - at) * (calm.peek() ? 1 : 1 - Math.exp(-(moment - before) / ms(65)));
      before = moment;
      if (Math.abs(to - at) > SLICE / 20) {
        turn(at);
        frame.current = requestAnimationFrame(go);
        return;
      }
      goal.current = null;
      turn(home ? null : to);
      onTurn?.(to);
    };
    frame.current = requestAnimationFrame(go);
  };
  const latest = useRef(turnTo);
  latest.current = turnTo;
  const from = useRef(middle);
  from.current = middle;
  useEffect(() => {
    if (!alive) return;
    const element = root.current!;
    // Not through Preact: a wheel handler that may stop the page from scrolling has to say so.
    const wheel = (event: WheelEvent) => {
      if (event.ctrlKey) return;
      event.preventDefault();
      const lines = event.deltaMode === WheelEvent.DOM_DELTA_LINE ? 33 : 1;
      choose(null);
      latest.current((goal.current ?? from.current) - (event.deltaY || event.deltaX) * lines * HOUR * 0.03);
    };
    element.addEventListener("wheel", wheel, { passive: false });
    return () => element.removeEventListener("wheel", wheel);
  }, [alive]);

  const cx = width / 2, cy = top + radius;
  const place = (time: number, r: number) => {
    const a = angle(time, middle);
    return [cx + Math.sin(a) * r, cy - Math.cos(a) * r] as const;
  };
  const half = Math.asin(Math.min(1, cx / radius)) + 0.02;
  /** The scale's drawing ends where the scale leaves the window. */
  const tall = Math.min(height, top + radius - Math.sqrt(Math.max(0, radius * radius - cx * cx)) + band + 4);

  const scale = useCanvas(
    (g, w, _h, token) => {
      if (!w) return;
      const ink = token("--ink"), ink2 = token("--ink2"), mark = token("--mark"), off = token("--mark-off"), plan = token("--warn"), face = token("--f");
      const line = (time: number, a: number, b: number, alpha: number, thick: number, colour: string) => {
        g.strokeStyle = colour;
        g.globalAlpha = alpha;
        g.lineWidth = thick;
        g.beginPath();
        g.moveTo(...place(time, a));
        g.lineTo(...place(time, b));
        g.stroke();
      };
      const arc = (r: number, a: number, b: number) => {
        g.beginPath();
        g.arc(cx, cy, r, a - Math.PI / 2, b - Math.PI / 2);
        g.stroke();
      };
      // The two polished edges that hold the scale: brightest where the lamp is.
      for (const [r, bright] of [[radius, 1], [radius - band, 0.6]] as const) {
        const shine = g.createLinearGradient(0, 0, w, 0);
        for (let i = 0; i <= 20; i++) {
          const d = (Math.asin(Math.max(-1, Math.min(1, ((i / 20) * w - cx) / r))) * 180) / Math.PI;
          const lit = Math.exp(-(((d + 5) / 9) ** 2)) + 0.5 * Math.exp(-(((d - 18) / 6) ** 2)) + 0.35 * Math.exp(-(((d + 31) / 5) ** 2));
          shine.addColorStop(i / 20, `rgb(from ${ink} r g b / ${Math.min(1, 0.16 + 0.84 * bright * lit).toFixed(3)})`);
        }
        g.strokeStyle = shine;
        g.lineWidth = bright === 1 ? 1.2 : 1;
        const end = Math.asin(Math.min(1, cx / r)) + 0.02;
        arc(r, -end, end);
      }
      g.textAlign = "center";
      g.textBaseline = "middle";
      for (const { at, size, hour } of ticks(middle, half)) {
        const past = at <= now;
        line(at, radius - 6, radius - [11, 15, 22][size]!, [0.55, 0.82, 1][size]!, size === 2 ? 1.6 : 1, past ? mark : off);
        if (size < 2) continue;
        const [x, y] = place(at, radius - 36);
        g.save();
        g.translate(x, y);
        g.rotate(angle(at, middle));
        g.globalAlpha = 1;
        g.fillStyle = past ? ink : ink2;
        // Midnight carries the name of the day that begins.
        g.font = `${hour ? 500 : 600} ${hour ? 14 : 13}px ${face}`;
        g.fillText(hour ? String(twelve ? hour % 12 || 12 : hour) : shortDay.format(at), 0, 1);
        g.restore();
      }
      for (const slice of slices) {
        if (slice.minutes <= 0 || Math.abs(angle(slice.at, middle)) > half) continue;
        const on = slice === chosen;
        line(slice.at + SLICE / 2, radius + 5, radius + 6 + Math.min(5, slice.minutes) * 3.6, on ? 1 : 0.72, on ? 3 : 1.6, mark);
      }
      for (const p of planned) {
        const a = angle(p.at, middle), b = angle(p.at + p.minutes * 60_000, middle);
        if (b < -half || a > half) continue;
        g.globalAlpha = 1;
        g.strokeStyle = plan;
        g.lineWidth = p === chosen ? 4 : 2;
        arc(radius + 7, a, Math.max(b, a + 0.002));
        const [x, y] = place(p.at, radius + 7);
        g.lineWidth = 1;
        g.beginPath();
        g.moveTo(Math.round(x) + 0.5, y);
        g.lineTo(Math.round(x) + 0.5, y - 34);
        g.stroke();
      }
      if (turned !== null) line(now, radius + 9, radius - 24, 1, 2, token("--point"));
    },
    [width, tall, middle, now, slices, planned, chosen, radius, band, top],
  );

  const find = (event: MouseEvent): S | P | null => {
    const box = root.current!.getBoundingClientRect();
    const x = event.clientX - box.left - cx, y = cy - (event.clientY - box.top), r = Math.hypot(x, y);
    if (r < radius - band || r > radius + 32 || y < 0) return null;
    const time = timeAt(Math.atan2(x, y), middle);
    return planned.find((p) => time >= p.at - SLICE && time <= p.at + Math.max(5, p.minutes) * 60_000) ?? sliceAt(slices, time);
  };
  const isPlanned = (entry: S | P): entry is P => (planned as readonly (S | P)[]).includes(entry);
  const open = (entry: S | P | null) => entry && (isPlanned(entry) ? onPlanned?.(entry) : onSlice?.(entry as S));
  const can = (entry: S | P | null) => !!entry && !!(isPlanned(entry) ? onPlanned : onSlice);

  const keys = (event: KeyboardEvent) => {
    const way = event.key === "ArrowRight" ? 1 : event.key === "ArrowLeft" ? -1 : 0, at = goal.current ?? middle;
    if (way) {
      const next = step<S | P>([...slices.filter((s) => s.minutes > 0), ...planned], chosen, middle, way);
      if (!next) return;
      choose(next);
      setByKey(true);
      if (Math.abs(angle(next.at, middle)) > half - 0.06) turnTo(next.at);
    } else if (event.key === "ArrowUp" || event.key === "ArrowDown") turnTo(at + (event.key === "ArrowUp" ? HOUR : -HOUR));
    else if (event.key === "PageUp" || event.key === "PageDown") turnTo(daysAway(at, event.key === "PageUp" ? -1 : 1));
    else if (event.key === "Home") turnTo(now);
    else if (event.key === "Escape" && chosen) choose(null);
    else if ((event.key === "Enter" || event.key === " ") && chosen) open(chosen);
    else return;
    event.preventDefault();
    if (!way && event.key !== "Enter" && event.key !== " ") choose(null);
  };

  const time = (at: number) => clock.format(at);
  const about = (entry: S | P) => (isPlanned(entry) ? (entry.note ?? `${time(entry.at)}, ${spell(entry.minutes)}`) : `${time(entry.at)}, ${spell(entry.minutes)}`);
  const reading = `${date.format(middle)}, ${time(middle)}`;
  const total = browsed(slices, middle);
  const words = chosen ? `${chosen.title}. ${about(chosen)}` : slices.length ? `${reading}. ${spell(total)} of browsing that day.` : `${reading}.`;

  // Names beside planned items, where there is room for one: not over the pointer, not over the one before.
  let free = 0;
  const named = new Set<unknown>();
  const names = [...planned].sort((a, b) => a.at - b.at).flatMap((p) => {
    const [x, y] = place(p.at, radius + 7), room = Math.min(190, width - x - 16);
    if (Math.abs(angle(p.at, middle)) > half || x < free || room < 70 || (x > cx - 200 && x < cx + pointer / 2 + 8)) return [];
    free = x + 24 + Math.min(room, Math.max(wide(p.title), wide(about(p))));
    named.add(p);
    return [<p class="day-plan" key={p.at} style={{ left: px(x + 8), top: px(y - 36), maxWidth: px(room) }}><b dir="auto">{p.title}</b><span dir="auto">{about(p)}</span></p>];
  });

  let tip = null;
  if (chosen && !named.has(chosen) && Math.abs(angle(chosen.at, middle)) < half) {
    const [x, y] = place(chosen.at + SLICE / 2, radius + 32), across = Math.min(260, cx - pointer / 2 - 16), side = x < cx ? -1 : 1;
    // Beside the pointer, never over it, and never outside the window.
    const edge = cx + side * (pointer / 2 + 8), centre = Math.max(across / 2 + 8, Math.min(width - across / 2 - 8, x));
    const close = (centre - edge) * side < across / 2;
    const left = close ? (side < 0 ? edge - across : edge) : centre - across / 2;
    tip = (
      <p class="day-tip" style={{ left: px(left), top: px(y), width: px(across), textAlign: close ? (side < 0 ? "right" : "left") : "center" }}>
        <b dir="auto">{chosen.title}</b>
        <span dir="auto">{about(chosen)}</span>
      </p>
    );
  }

  const inner = radius - band;
  return (
    <div
      class="day"
      ref={root}
      data-can={can(chosen) || undefined}
      data-keys={byKey || undefined}
      {...(alive
        ? {
            role: "slider", tabIndex: 0, "aria-label": "Your day", "aria-valuetext": words,
            "aria-valuemin": Math.round(since / 60_000), "aria-valuemax": Math.round(until / 60_000), "aria-valuenow": Math.round((chosen?.at ?? middle) / 60_000),
            "aria-description": "Left and right go through what you did and planned, Enter opens it. Page up and page down change the day, Home comes back to now.",
            onKeyDown: keys,
            onPointerMove: (event: PointerEvent) => (setByKey(false), choose(find(event))),
            onPointerLeave: () => choose(null),
            onBlur: () => choose(null),
            onClick: (event: MouseEvent) => open(find(event)),
          }
        : { role: "img", "aria-label": `Clock, ${reading}` })}
    >
      <Face radius={inner} top={top + band} depth={depth} />
      <canvas class="day-scale" ref={scale} style={{ height: px(tall) }} aria-hidden="true" />
      <div class="day-hand" style={{ top: px(top - 2 - pointer * 0.97) }}><Mark size={pointer} onLight={!isDark(theme.value)} /></div>
      <div aria-hidden="true">{names}{tip}</div>
      {turned !== null && (
        // Its own button, so the mouse has a way back too. The keyboard has Home.
        <button class="day-back" tabIndex={-1} style={{ top: px(top + band + 10) }} onClick={(event) => (event.stopPropagation(), turnTo(now))}>
          {reading}<b>Back to now</b>
        </button>
      )}
    </div>
  );
}

function Face({ radius, top, depth }: { radius: number; top: number; depth: number }) {
  const metal = metalOf(theme.value);
  const ref = usePixels(JSON.stringify([metal, radius]), (ratio) => {
    const { data, width, height } = fan(radius * ratio, depth * ratio, metal);
    return new ImageData(data, width, height);
  });
  const width = 2 * Math.sin((FAN * Math.PI) / 180) * radius;
  return <canvas class="dial-metal day-face" ref={ref} style={{ width: px(width), height: px(depth), top: px(top), marginLeft: px(-width / 2) }} aria-hidden="true" />;
}
