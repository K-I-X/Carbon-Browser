// The day as one large dial. Left of the pointer, minutes browsed in each five; right of it, what is planned. It runs in real
// time, and the hand, the wheel and the keyboard turn it to other times. Without history it is only a clock: it can still be
// turned for the pleasure of it, but there is nothing to read, so it takes no focus. Lies on a <Wallpaper>.
import { useEffect, useLayoutEffect, useRef, useState } from "preact/hooks";
import { openLayer, type Layer } from "../controls";
import { theme } from "../look/look";
import { isDark } from "../look/theme";
import { lamp, onLamp, run, useAttached } from "../motion";
import { settings } from "../state/store";
import { onWallpaper, wordsMoved } from "../wallpaper";
import { forced, useCanvas } from "./canvas";
import { angle, browsed, dayStart, daysAway, HOUR, type Planned, SLICE, type Slice, sliceAt, spell, step, ticks, timeAt } from "./day";
import { dialAway, dialTime } from "./DialTime";
import { Mark, SHAPE } from "./Mark";
import { inWords, type Moment, MomentCard } from "./Moments";
import { needs, type Place, Turn } from "./turn";
import "./dial.css";

interface Props<S extends Slice, P extends Planned, M extends Moment> extends Partial<Place> {
  slices?: readonly S[];
  planned?: readonly P[];
  /** What was open at earlier times. Only when the person has switched that on, and only real ones. */
  moments?: readonly M[];
  /** Into a new Space; what is open now stays. Without one of these its key isn't drawn. */
  onRestore?(moment: M): void;
  onForget?(moment: M): void;
  /** How far back there is anything to turn to. Without it, as far as `slices` goes. */
  since?: number;
  /** Called with the time under the pointer when another day comes up and when the dial has come to rest, to fetch that day. */
  onTurn?(middle: number): void;
  onSlice?(slice: S): void;
  onPlanned?(planned: P): void;
  /** Stays where it is turned to, as long as this is true. */
  stay?: boolean;
}

const clock = new Intl.DateTimeFormat(undefined, { hour: "numeric", minute: "2-digit" });
const date = new Intl.DateTimeFormat(undefined, { weekday: "long", day: "numeric", month: "long" });
const otherDay = new Intl.DateTimeFormat(undefined, { weekday: "short", day: "numeric", month: "short" });
const shortDay = new Intl.DateTimeFormat(undefined, { weekday: "short" });
const twelve = clock.resolvedOptions().hour12;
/** How far from the lamp the engraving still catches it. */
const REACH = 150;
const radiusFor = (width: number) => (width > 2900 ? 3000 : width > 2000 ? 1900 : 1180);
const bell = (x: number, wide: number) => Math.exp(-((x / wide) ** 2));

/** The wallpaper keeps its light off the hours, but the metal's own plate for them is dark as it is. Told in pieces along the curve, or it would dim half the metal for them. */
const PIECE = 48;
const legible = (element: HTMLElement | null) => (element ? onWallpaper(element) : undefined);
const Piece = ({ style }: { style: Record<string, string> }) => <i style={{ width: `${PIECE}px`, ...style }} ref={legible} />;
/** A picture can't dim itself, so there the scale gets one ground under all of it, as dark as its darkest piece asks for. */
function shaded(band: HTMLElement) {
  const seen = new MutationObserver(() => {
    const most = String(Math.max(0, ...[...band.children].map((e) => Number((e as HTMLElement).style.getPropertyValue("--shade")))));
    // Writing it is a change too, and would call this again.
    if (band.style.getPropertyValue("--ground") !== most) band.style.setProperty("--ground", most);
  });
  seen.observe(band, { subtree: true, attributes: true, attributeFilter: ["style"], childList: true });
  return () => seen.disconnect();
}

export function DayDial<S extends Slice, P extends Planned, M extends Moment>(props: Props<S, P, M>) {
  const { slices = [], planned = [], moments = [], onTurn, onSlice, onPlanned, onRestore, onForget, top = 276, band = 54, depth = 640, pointer = 60, stay = false } = props;
  const root = useRef<HTMLDivElement>(null), names = useRef<HTMLDivElement>(null), dial = useRef<Turn>(null);
  const [[width, height], resize] = useState([0, 0]);
  const [chosen, choose] = useState<S | P | M | null>(null);
  const [holding, hold] = useState(false);
  /** To the minute, for the words: what the pointer shows, and where the dial is going. */
  const [time, tell] = useState(() => Math.floor(Date.now() / 60_000) * 60_000);

  const radius = props.radius ?? radiusFor(width || innerWidth);
  /** From the film it comes from further down, and its drawing has to reach there. */
  const now = Date.now();
  const since = Math.min(now, props.since ?? slices[0]?.at ?? now, moments[0]?.at ?? now), last = planned.reduce((end, p) => Math.max(end, p.at), now);
  const alive = since < now - HOUR || slices.length > 0 || planned.length > 0 || moments.length > 0;
  const entries = [...slices.filter((s) => s.minutes > 0), ...planned, ...moments] as (S | P | M)[];
  const isPlanned = (entry: S | P | M): entry is P => (planned as readonly (S | P | M)[]).includes(entry);
  const isMoment = (entry: S | P | M): entry is M => "tabs" in entry;

  const at = (moment: number, r: number, middle = dial.current!.middle) => {
    const { cx, cy } = dial.current!.where, a = angle(moment, middle);
    return [cx + Math.sin(a) * r, cy - Math.cos(a) * r] as const;
  };
  const halfOf = ({ cx, radius }: { cx: number; radius: number }) => Math.asin(Math.min(1, Math.max(cx, width - cx) / radius)) + 0.03;

  const scale = useCanvas((g, w, _h, token) => {
    const turn = dial.current;
    if (!turn?.width) return;
    const { cx, cy, radius, band } = turn.where, { middle } = turn, now = Date.now(), half = halfOf({ cx, radius });
    const ink = token("--ink"), ink2 = token("--ink2"), mark = token("--mark"), off = token("--mark-off"), plan = token("--warn"), face = token("--f");
    const line = (a: number, from: number, to: number) => {
      const x = Math.sin(a), y = -Math.cos(a);
      g.moveTo(cx + x * from, cy + y * from);
      g.lineTo(cx + x * to, cy + y * to);
    };
    const stroke = (colour: string, alpha: number, thick: number, path: () => void) => {
      g.strokeStyle = colour;
      g.globalAlpha = alpha;
      g.lineWidth = thick;
      g.beginPath();
      path();
      g.stroke();
    };
    // The two polished edges that hold the scale: brightest where the room's light is.
    for (const [r, bright] of [[radius, 1], [radius - band, 0.6]] as const) {
      const shine = g.createLinearGradient(0, 0, w, 0);
      for (let i = 0; i <= 20; i++) {
        const d = (Math.asin(Math.max(-1, Math.min(1, ((i / 20) * w - cx) / r))) * 180) / Math.PI;
        const lit = bell(d + 5, 9) + 0.5 * bell(d - 18, 6) + 0.35 * bell(d + 31, 5);
        shine.addColorStop(i / 20, `rgb(from ${ink} r g b / ${Math.min(1, 0.16 + 0.84 * bright * lit).toFixed(3)})`);
      }
      const end = Math.asin(Math.min(1, cx / r)) + 0.02;
      stroke(shine as unknown as string, 1, bright === 1 ? 1.2 : 1, () => g.arc(cx, cy, r, -end - Math.PI / 2, end - Math.PI / 2));
    }
    // The seconds stand still; the bead goes over them once a minute.
    const seconds = turn.seconds.at[0]!, span = turn.span();
    if (seconds > 0.01) stroke(ink2, 0.75 * seconds, 1, () => {
      for (let i = 0; i <= 60; i++) line(((i - 30) / 30) * span, radius - band + 2, radius - band + (i % 5 ? 5 : 9));
    });
    const all = ticks(middle, half);
    for (const past of [true, false])
      for (const size of [0, 1, 2] as const)
        stroke(past ? mark : off, [0.55, 0.82, 1][size]!, size === 2 ? 1.6 : 1, () => {
          for (const t of all) if (t.size === size && t.at <= now === past) line(angle(t.at, middle), radius - 6, radius - [11, 15, 22][size]!);
        });
    g.textAlign = "center";
    g.textBaseline = "middle";
    g.globalAlpha = 1;
    for (const t of all) {
      if (t.size < 2) continue;
      const a = angle(t.at, middle);
      g.save();
      g.translate(cx + Math.sin(a) * (radius - 35), cy - Math.cos(a) * (radius - 35));
      g.rotate(a);
      g.fillStyle = t.at <= now ? ink : ink2;
      // Midnight carries the name of the day that begins.
      g.font = `${t.hour ? 500 : 600} ${t.hour ? 14 : 13}px ${face}`;
      g.fillText(t.hour ? String(twelve ? t.hour % 12 || 12 : t.hour) : shortDay.format(t.at), 0, 1);
      g.restore();
    }
    const bar = (s: S) => line(angle(s.at + SLICE / 2, middle), radius + 5, radius + 6 + Math.min(5, s.minutes) * 3.6);
    stroke(mark, 0.72, 1.6, () => {
      for (const s of slices) if (s.minutes > 0 && s !== chosen && Math.abs(angle(s.at, middle)) < half) bar(s);
    });
    if (chosen && !isPlanned(chosen) && !isMoment(chosen)) stroke(mark, 1, 3, () => bar(chosen as S));
    for (const p of planned) {
      const a = angle(p.at, middle), b = angle(p.at + p.minutes * 60_000, middle);
      if (b < -half || a > half) continue;
      stroke(plan, 1, p === chosen ? 4 : 2, () => g.arc(cx, cy, radius + 7, a - Math.PI / 2, Math.max(b, a + 0.002) - Math.PI / 2));
      const [x, y] = at(p.at, radius + 7, middle);
      stroke(plan, 1, 1, () => (g.moveTo(Math.round(x) + 0.5, y), g.lineTo(Math.round(x) + 0.5, y - 34)));
    }
    // A moment is a stone set into the rim.
    for (const m of moments) {
      if (Math.abs(angle(m.at, middle)) > half) continue;
      const [x, y] = at(m.at, radius, middle), size = m === chosen ? 5 : 3.5;
      g.globalAlpha = 1;
      for (const [r, colour] of [[size + 2.5, token("--bg")], [size, token("--point")]] as const) {
        g.fillStyle = colour;
        g.beginPath();
        g.arc(x, y, r, 0, 2 * Math.PI);
        g.fill();
      }
    }
    // Turned away, now has a mark of its own.
    if (Math.abs(turn.shown - now) > 60_000) stroke(token("--point"), 1, 2, () => line(angle(now, middle), radius + 9, radius - 24));
  }, [width, height, slices, planned, moments, chosen]);

  // The same engraving once more, only where the lamp is: brighter the nearer it is.
  const shine = useCanvas((g, _w, _h, token) => {
    const turn = dial.current, box = root.current;
    if (!turn?.width || !box || lamp.on < 0.01 || forced.peek()) return;
    const { cx, cy, radius, band } = turn.where, { middle } = turn, { left, top } = box.getBoundingClientRect(), x = lamp.x - left, y = lamp.y - top;
    const far = Math.hypot(x - cx, y - cy);
    if (far < radius - band - REACH || far > radius + REACH || y > cy) return;
    const a = Math.atan2(x - cx, cy - y), wide = REACH / radius, ink = token("--ink"), light = g.createRadialGradient(x, y, 0, x, y, REACH);
    for (const [stop, alpha] of [[0, 1], [0.35, 0.62], [0.7, 0.16], [1, 0]] as const) light.addColorStop(stop, `rgb(from ${ink} r g b / ${alpha * lamp.on})`);
    g.strokeStyle = light;
    for (const [r, thick] of [[radius, 1.8], [radius - band, 1.5]] as const) {
      g.lineWidth = thick;
      g.beginPath();
      g.arc(cx, cy, r, a - wide - Math.PI / 2, a + wide - Math.PI / 2);
      g.stroke();
    }
    for (const size of [0, 1, 2]) {
      g.lineWidth = size === 2 ? 2 : 1.3;
      g.beginPath();
      for (const t of ticks(middle + timeAt(a, 0), wide)) {
        const b = angle(t.at, middle);
        if (t.size !== size) continue;
        g.moveTo(cx + Math.sin(b) * (radius - 6), cy - Math.cos(b) * (radius - 6));
        g.lineTo(cx + Math.sin(b) * (radius - [11, 15, 22][size]!), cy - Math.cos(b) * (radius - [11, 15, 22][size]!));
      }
      g.stroke();
    }
  }, [width, height]);

  /** Puts the names beside what they belong to: not outside the window, not over the pointer, not over the one before. */
  const name = () => {
    const turn = dial.current!, { cx, radius, pointer } = turn.where, half = halfOf(turn.where);
    let free = 0;
    for (const element of names.current!.children as HTMLCollectionOf<HTMLElement>) {
      const moment = Number(element.dataset.at), [x, y] = at(moment, radius), wide = element.offsetWidth;
      if (element.dataset.tip === undefined) {
        const hide = x < free || x < 0 || x + 8 + wide > width - 8 || (x + wide > cx - pointer / 2 - 8 && x < cx + pointer / 2 + 8) || Math.abs(angle(moment, turn.middle)) > half;
        element.toggleAttribute("data-hide", hide);
        if (!hide) free = x + wide + 24;
        element.style.translate = `${x + 8}px ${y - 43}px`;
        continue;
      }
      // Beside the pointer, never over it. Right under the pointer there is no side, so it is always the same one.
      const side = x < cx + 20 ? -1 : 1, edge = cx + side * (pointer / 2 + 10), middle = Math.max(wide / 2 + 8, Math.min(width - wide / 2 - 8, x));
      const near = (middle - edge) * side < wide / 2;
      element.style.textAlign = near ? (side < 0 ? "right" : "left") : "center";
      element.style.translate = `${near ? (side < 0 ? edge - wide : edge) : middle - wide / 2}px calc(${y - 32}px - 100%)`;
    }
  };

  const day = useRef(0);
  const picture = () => {
    // The page may have gone since this was asked for.
    if (!names.current) return false;
    const turn = dial.current!, { shown } = turn, far = Math.abs(shown - Date.now()) > 60_000;
    scale.draw();
    shine.draw();
    name();
    tell(Math.floor(shown / 60_000) * 60_000);
    dialTime.value = far ? Math.floor(shown / 60_000) * 60_000 : null;
    dialAway.value = turn.away;
    // Turned by the wheel or the hand, it names what the pointer passes.
    if (!pointed.current) choose(turn.away ? under(turn.middle) : null);
    if (dayStart(turn.middle) !== day.current) onTurn?.(((day.current = dayStart(turn.middle)), turn.middle));
    return false;
  };
  const under = (moment: number) => moments.find((m) => Math.abs(m.at - moment) < 1.5 * 60_000) ?? planned.find((p) => moment >= p.at - SLICE && moment <= p.at + Math.max(5, p.minutes) * 60_000) ?? sliceAt(slices, moment);
  /** The mouse or the keyboard has chosen something; until it leaves, the dial doesn't choose. */
  const pointed = useRef(false);

  // What the long-lived parts call is always what was drawn last.
  const latest = useRef({ picture, rested: () => {} });
  latest.current = { picture, rested: () => (wordsMoved(), onTurn?.(dial.current!.middle)) };
  useLayoutEffect(() => {
    const element = root.current!, [arm, bead] = element.querySelectorAll<HTMLElement>(".day-arm");
    const draw = () => latest.current.picture();
    const turn = (dial.current = new Turn(arm!, bead!, { top, radius, band, depth, pointer }, () => run(draw, "draw"), () => latest.current.rested()));
    const size = new ResizeObserver(() => resize([element.clientWidth, element.clientHeight]));
    resize([element.clientWidth, element.clientHeight]);
    size.observe(element);
    const light = () => shine.draw(), dark = onLamp(() => run(() => (light(), false), "draw"));
    return () => (size.disconnect(), dark(), turn.stop(), (dialTime.value = null));
  }, []);
  useLayoutEffect(() => {
    const turn = dial.current!;
    turn.go({ top, radius, band, depth, pointer });
    turn.fit(width);
  }, [width, top, radius, band, depth, pointer]);
  useLayoutEffect(() => void Object.assign(dial.current!, alive ? { since, until: last } : { since: now - 24 * HOUR, until: now + 12 * HOUR }));
  useLayoutEffect(() => void (dial.current!.width && run(() => latest.current.picture(), "draw")), [slices, planned, moments, chosen]);
  const card = useRef<Layer>(undefined);
  useEffect(() => () => card.current?.close(), []);
  useEffect(() => {
    dial.current!.stay = stay;
    if (!stay) dial.current!.later(600);
  }, [stay]);
  useEffect(() => {
    const element = root.current!;
    // Not through Preact: a wheel handler that may stop the page from scrolling has to say so.
    const wheel = (event: WheelEvent) => {
      if (event.ctrlKey) return;
      event.preventDefault();
      pointed.current = false;
      const turn = dial.current!;
      turn.wheel(-(event.deltaY || event.deltaX) * (event.deltaMode === WheelEvent.DOM_DELTA_LINE ? 33 : 1) * HOUR * 0.006);
      turn.later(1800);
    };
    element.addEventListener("wheel", wheel, { passive: false });
    return () => element.removeEventListener("wheel", wheel);
  }, []);

  const inside = (event: MouseEvent) => {
    const { left, top } = root.current!.getBoundingClientRect();
    return [event.clientX - left, event.clientY - top] as const;
  };
  /** The time under the mouse, if it is on the dial, and whether it is on the scale. */
  const point = (event: MouseEvent) => {
    const turn = dial.current!, [x, y] = inside(event), { cx, cy, radius, band } = turn.where, r = Math.hypot(x - cx, y - cy);
    return y < cy && r < radius + 32 ? { time: timeAt(turn.angleAt(x, y), turn.middle), scale: r > radius - band } : null;
  };
  const find = (event: MouseEvent) => {
    const spot = point(event);
    return spot?.scale ? under(spot.time) : null;
  };
  /** Turned to, and what was open then under the pointer. The dial waits there until the card has gone. */
  const look = (moment: M) => {
    const turn = dial.current!, { left, top: y } = root.current!.getBoundingClientRect(), when = `${date.format(moment.at)}, ${clock.format(moment.at)}`;
    const ends = (act?: (moment: M) => void) => act && (() => (card.current?.close(), act(moment)));
    turn.to(moment.at);
    turn.stay = true;
    card.current = openLayer({
      kind: "popover", at: { x: left + width / 2, y: y + top + band }, align: "center", gap: 10,
      closed: () => ((turn.stay = stay), choose(null), (pointed.current = false), turn.later(200)),
      body: () => <div class="v-pop scroll" role="dialog" aria-label={`${when}. ${inWords(moment)}`}><MomentCard moment={moment} when={when} restore={ends(onRestore)} forget={ends(onForget)} /></div>,
    });
  };
  const open = (entry: S | P | M | null) => entry && (isMoment(entry) ? look(entry) : isPlanned(entry) ? onPlanned?.(entry) : onSlice?.(entry as S));
  const can = (entry: S | P | M | null) => !!entry && (isMoment(entry) || !!(isPlanned(entry) ? onPlanned : onSlice));

  const down = (event: PointerEvent) => {
    const spot = point(event), turn = dial.current!;
    if (event.button || !spot) return;
    const x = event.clientX, y = event.clientY, element = root.current!;
    let moved = false;
    const move = (e: PointerEvent) => {
      if (!moved && Math.hypot(e.clientX - x, e.clientY - y) < 4) return;
      if (!moved) {
        moved = turn.held = true;
        pointed.current = false;
        hold(true);
      }
      turn.drag(spot.time, ...inside(e));
    };
    const up = (e: PointerEvent) => {
      ends.abort();
      turn.held = false;
      hold(false);
      if (moved) turn.home();
      else if (e.type === "pointerup") open(find(e));
    };
    const ends = new AbortController(), { signal } = ends;
    element.setPointerCapture(event.pointerId);
    element.addEventListener("pointermove", move, { signal });
    for (const end of ["pointerup", "pointercancel", "lostpointercapture"] as const) element.addEventListener(end, up, { signal });
  };
  const keys = (event: KeyboardEvent) => {
    const turn = dial.current!, way = event.key === "ArrowRight" ? 1 : event.key === "ArrowLeft" ? -1 : 0;
    const go = (to: number) => ((pointed.current = false), turn.to(Math.max(since, Math.min(last, to))));
    if (way) {
      const next = step(entries, chosen, turn.goal, way);
      if (!next) return;
      pointed.current = true;
      choose(next);
      if (Math.abs(angle(next.at, turn.goal)) > halfOf(turn.where) - 0.08) turn.to(next.at);
    } else if (event.key === "ArrowUp" || event.key === "ArrowDown") go(turn.goal + (event.key === "ArrowUp" ? HOUR : -HOUR));
    else if (event.key === "PageUp" || event.key === "PageDown") go(daysAway(turn.goal, event.key === "PageUp" ? -1 : 1));
    else if (event.key === "Home" || (event.key === "Escape" && (chosen || turn.away))) {
      pointed.current = false;
      choose(null);
      turn.home();
    } else if ((event.key === "Enter" || event.key === " ") && chosen) open(chosen);
    else return;
    event.preventDefault();
  };
  const leave = () => {
    pointed.current = false;
    if (!dial.current!.away) choose(null);
    if (!dial.current!.held) dial.current!.later(700);
  };

  const about = (entry: S | P | M) => (isPlanned(entry) && entry.note) || `${dayStart(entry.at) === dayStart(now) ? "" : `${otherDay.format(entry.at)}, `}${clock.format(entry.at)}${isMoment(entry) ? "" : `, ${spell(entry.minutes)}`}`;
  const called = (entry: S | P | M) => (isMoment(entry) ? inWords(entry) : entry.title || "A page without a name");
  const reading = `${date.format(time)}, ${clock.format(time)}`;
  const words = chosen ? `${called(chosen)}. ${about(chosen)}` : slices.length ? `${reading}. ${spell(browsed(slices, time))} of browsing that day.` : `${reading}.`;
  const tall = Math.min(height, Math.max(needs({ top, radius, band, depth, pointer }, width), dial.current?.room.value ?? 0));
  return (
    <div
      class="day"
      ref={root}
      data-can={can(chosen) || undefined}
      data-held={holding || undefined}
      onPointerDown={down}
      onPointerMove={(event: PointerEvent) => {
        if (holding || event.pointerType === "touch") return;
        const entry = find(event);
        pointed.current = !!entry;
        if (entry || !dial.current!.away) choose(entry);
        // What is being pointed at stays where it is.
        dial.current!.later(entry ? null : 1800);
      }}
      onPointerLeave={leave}
      {...(alive
        ? {
            role: "slider", tabIndex: 0, "aria-label": "Your day", "aria-valuetext": words,
            "aria-valuemin": Math.round(since / 60_000), "aria-valuemax": Math.round(last / 60_000), "aria-valuenow": Math.round((chosen?.at ?? time) / 60_000),
            "aria-description": "Left and right go through what you did and planned, Enter opens it. Page up and page down change the day, Home comes back to now.",
            onKeyDown: keys,
            onBlur: leave,
          }
        : { role: "img", "aria-label": `Clock, ${date.format(now)}, ${clock.format(now)}` })}
    >
      <div class="day-band" ref={useAttached(shaded)} style={{ height: `${tall}px`, "--x": `${width / 2}px`, "--y": `${top + radius}px`, "--r": `${radius}px`, "--b": `${band}px` }}>
        {(settings.value["appearance.wallpaper"] ?? "metal") !== "metal" && Array.from({ length: Math.ceil(width / PIECE) }, (_, i) => {
          const rim = (x: number) => top + radius - Math.sqrt(Math.max(0, (radius - 35) ** 2 - (x - width / 2) ** 2)), ends = [rim(i * PIECE), rim((i + 1) * PIECE)], y = Math.min(...ends, Math.abs((i + 0.5) * PIECE - width / 2) < PIECE / 2 ? top + 35 : Infinity) - 7;
          return y < height && <Piece key={i} style={{ left: `${i * PIECE}px`, top: `${y}px`, height: `${Math.max(...ends) + 7 - y}px` }} />;
        })}
      </div>
      <div ref={names} aria-hidden="true">
        {[...planned].sort((a, b) => a.at - b.at).map((p) => <p class="day-name" key={p.at} data-at={p.at} data-ground ref={legible}><b dir="auto">{p.title}</b><span dir="auto">{about(p)}</span></p>)}
        {chosen && !isPlanned(chosen) && <p class="day-name" key="tip" data-ground ref={legible} data-tip data-at={isMoment(chosen) ? chosen.at : chosen.at + SLICE / 2}><b dir="auto">{called(chosen)}</b><span dir="auto">{about(chosen)}</span></p>}
      </div>
      <canvas class="day-scale" ref={scale} style={{ height: `${tall}px` }} aria-hidden="true" />
      <canvas class="day-scale" ref={shine} style={{ height: `${tall}px` }} aria-hidden="true" />
      <div class="day-arm"><div class="day-hand" data-lamp style={{ "--mark-shape": SHAPE }}><Mark size={60} onLight={!isDark(theme.value)} /></div></div>
      <div class="day-arm" style="opacity:0"><i class="day-bead" /></div>
    </div>
  );
}
