// The assistant's circle: one thing in four sizes. A small dial in the bar, a floating ring with its actions, a panel, the whole
// window; it can also wait at an edge. One set of springs moves all of it, so a change can be turned round halfway. The marks on
// the dial are what was measured, second by second; without an assistant there is nothing to show, so nobody draws it yet.
import { signal } from "@preact/signals";
import type { ComponentChildren } from "preact";
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "preact/hooks";
import { Icon, IconKey, type IconName } from "../controls";
import { focusable } from "../controls/layer";
import { follow, modal, over } from "../layout";
import { type Feel, lamp, life, onLamp, Spring, useAttached } from "../motion";
import { direction, isWide, KEY, nearest, PARTS, type Put, REACH, type Room, type Shape, shapeOf, type Size, thrown } from "./circle";
import type { Second } from "./ring";
import { AssistantDial, Ring } from "./Ring";
import "./dial.css";

/** What it is now. Anybody may set it: `circleSize.value = "panel"`. */
export const circleSize = signal<Size>("bar");

export interface CircleAction {
  id: string;
  title: string;
  icon: IconName;
  /** Smaller comes first, clockwise from the upper left. */
  order?: number;
  /** It can't be done now. */
  off?: () => boolean;
  run(): void;
}
const actions = signal<CircleAction[]>([]);
/** Puts an action on the ring, in place of one with the same id. Nine have room. Returns how to take it away. */
export function addCircleAction(action: CircleAction) {
  actions.value = [...actions.value.filter((a) => a.id !== action.id), action].sort((a, b) => (a.order ?? 50) - (b.order ?? 50));
  return () => void (actions.value = actions.value.filter((a) => a !== action));
}

const SMALLER: Record<Size, Size> = { window: "panel", panel: "ring", ring: "bar", parked: "bar", bar: "bar" }, LARGER: Record<Size, Size> = { bar: "ring", parked: "ring", ring: "panel", panel: "window", window: "panel" };
const GROW: Feel = { quick: 17, damp: 0.86 }, HAND: Feel = { quick: 70, damp: 1 }, KEYS: Feel = { quick: 23, damp: 0.74 }, FADE: Feel = { quick: 34, damp: 1 };
const feels = (place: Feel): Feel[] => [place, place, GROW, GROW, GROW, GROW, GROW, GROW, KEYS, FADE];

/** Its key in the bar. */
let home: HTMLButtonElement | null = null;
const TWELVE = Array.from({ length: 12 }, (_, i) => [1, i % 3 ? 0.35 : 0.9] as const);
/** For the bar: where the circle comes from and goes back to. */
export function CircleKey({ seconds, busy }: { seconds: readonly Second[]; busy: boolean }) {
  // While it is at work: the five seconds its pointer is in are bright.
  const at = Math.floor(((seconds.length - 1) % 60) / 5), out = circleSize.value !== "bar";
  // A list of its own for each look, or it wouldn't be drawn again.
  const marks = useMemo(() => TWELVE.map(([long, lit], i) => [long, busy ? (i === at ? 1 : 0.3) : lit] as const), [busy, busy && at, out]);
  return (
    <button
      type="button" class="v-icon-key" aria-label="Intelligence" data-tip="Intelligence" aria-expanded={out}
      ref={(key) => void (home = key)} onClick={() => (circleSize.value = circleSize.peek() === "bar" ? "ring" : "bar")}
    >
      <Ring size={20} inner={0.56} outer={0.94} marks={marks} />
    </button>
  );
}

interface Props {
  /** Grows by one entry for each second in which something was heard, read or written. Only what was measured. */
  seconds: readonly Second[];
  busy: boolean;
  /** What it is doing, or what it has done, in a few words. */
  status: string;
  /** The conversation: shown in the panel and in the whole window. An element with `autofocus` gets the keyboard. */
  children?: ComponentChildren;
}
/** Once, last in the window. In the bar it is nothing but the key. */
export function Circle(props: Props) {
  const [there, appear] = useState(false), size = circleSize.value;
  if (!there && size !== "bar") appear(true);
  return there ? <Floating {...props} gone={() => appear(false)} /> : null;
}

const roomNow = (): Room => ({ width: innerWidth, height: innerHeight, top: parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--bar")) });
const homeNow = () => {
  const box = home?.getBoundingClientRect();
  return box?.width && box.bottom > 0 ? ([box.x + box.width / 2, box.y + box.height / 2] as const) : null;
};
let put: Put = { edge: "right" };

function Floating({ seconds, busy, status, children, gone }: Props & { gone(): void }) {
  const size = circleSize.value, [room, fit] = useState(roomNow), box = useRef<HTMLDivElement>(null), dial = useRef<HTMLButtonElement>(null);
  const goal = shapeOf(size, room, put, homeNow()), talks = size === "panel" || size === "window";
  // The words are laid out once, at the size they will have, and stay so while the circle shrinks.
  const laid = useRef(goal);
  if (talks) laid.current = goal;
  /** The dial is drawn sharp where it rests; on the way the larger of the two drawings is scaled. */
  const [drawn, draw] = useState(goal.os), sharp = useRef(drawn);
  sharp.current = drawn;

  const grown = useRef<Size>("bar");
  const spring = useRef<Spring>(null!);
  const light = useRef<Spring>(null!);
  spring.current ??= new Spring(PARTS.map((part) => shapeOf("bar", room, put, homeNow())[part]), feels(GROW), () => place(), [0.05, 0.05, 0.05, 0.05, 0.05, 0.05, 0.05, 0.05, 0.004, 0.004]);
  light.current ??= new Spring([-0.6], { quick: 10, damp: 1 }, ([turn]) => dial.current?.style.setProperty("--turn", `${turn!.toFixed(3)}rad`), 0.01);
  const shape = (values: readonly number[]) => Object.fromEntries(PARTS.map((part, i) => [part, values[i]])) as Shape;
  const now = () => shape(spring.current.at);
  const place = () => {
    const element = box.current;
    if (!element) return;
    const { x, y, w, h, r, ox, oy, os, keys, words } = now(), { style } = element;
    style.translate = `${x.toFixed(2)}px ${y.toFixed(2)}px`;
    style.width = `${w.toFixed(2)}px`;
    style.height = `${h.toFixed(2)}px`;
    style.borderRadius = `${Math.max(0, Math.min(r, w / 2, h / 2)).toFixed(2)}px`;
    for (const [name, value] of [["--ox", `${ox.toFixed(2)}px`], ["--oy", `${oy.toFixed(2)}px`], ["--reach", `${(REACH * keys).toFixed(2)}px`], ["--keys", keys.toFixed(3)], ["--words", words.toFixed(3)], ["--glass-on", Math.max(0, Math.min(1, (w - 30) / 16)).toFixed(3)], ["--dial", (os / sharp.current).toFixed(4)]] as const) style.setProperty(name, value);
    element.toggleAttribute("data-silent", words < 0.02 && !spring.current.goal[PARTS.indexOf("words")]);
    element.toggleAttribute("data-bare", keys < 0.02);
  };
  const send = (to: Partial<Shape>, where: Feel = GROW) => {
    spring.current.to(PARTS.map((part) => to[part]), feels(where));
    // The program has to know where the mouse belongs to it, frame by frame.
    follow(moving);
  };
  const moving = useRef(() => spring.current.moving).current;

  useLayoutEffect(() => {
    place();
    const look = () => fit(roomNow());
    addEventListener("resize", look);
    const turn = onLamp(() => {
      const { x, y, ox, oy } = now();
      light.current.to([nearest(lamp.on > 0.05 ? Math.atan2(lamp.x - x - ox, y + oy - lamp.y) : -0.6, light.current.goal[0]!)]);
    });
    return () => (removeEventListener("resize", look), turn());
  }, []);
  useLayoutEffect(place, [drawn]);
  useLayoutEffect(() => {
    if (goal.os > sharp.current) draw(goal.os);
    if (talks) spring.current.jump(PARTS.map((part) => (part === "words" ? 0 : undefined)));
    send({ ...goal, words: 0 });
    // The glass first, then the words on it.
    const later = setTimeout(() => {
      if (!talks) return void (grown.current = size);
      send({ words: 1 });
      place();
      if (grown.current !== size && mine()) (box.current!.querySelector<HTMLElement>("[autofocus]") ?? dial.current!).focus({ preventScroll: true });
      grown.current = size;
    }, life.peek() === "off" ? 0 : 130);
    let here = true;
    void spring.current.rest().then(() => here && (size === "bar" ? gone() : draw(goal.os)));
    return () => ((here = false), clearTimeout(later));
  }, [size, room]);

  // The keyboard goes with it, if it was here, on its key or nowhere.
  const mine = () => box.current!.contains(document.activeElement) || (size !== "bar" && [home, document.body].includes(document.activeElement as HTMLButtonElement));
  useEffect(() => void (mine() && (size === "bar" ? home : dial.current)?.focus({ preventScroll: true })), [size]);
  useEffect(() => (size === "window" ? modal() : undefined), [size]);

  const dragged = useRef(false);
  const down = (event: PointerEvent) => {
    dragged.current = false;
    const on = event.target as Element;
    if (event.button || size === "window" || size === "bar" || (on.closest("button, a, input, textarea, .circle-words > main") && !on.closest(".circle-dial"))) return;
    const path: [time: number, x: number, y: number][] = [];
    const from = now(), ends = new AbortController(), { signal } = ends, element = box.current!;
    const move = (e: PointerEvent) => {
      const x = e.clientX - event.clientX, y = e.clientY - event.clientY;
      if (!dragged.current && Math.hypot(x, y) < 5) return;
      if (!dragged.current) element.setPointerCapture(event.pointerId);
      dragged.current = true;
      element.dataset.held = "";
      path.push([performance.now(), x, y]);
      send({ x: from.x + x, y: from.y + y }, HAND);
    };
    const up = () => {
      ends.abort();
      delete element.dataset.held;
      if (!dragged.current) return;
      // How fast the hand was in its last moment. The spring is behind it and doesn't know.
      const late = performance.now(), [t, x, y] = path.find(([time]) => late - time < 90) ?? [late, 0, 0], [, toX, toY] = path.at(-1)!, time = Math.max(0.016, (late - t) / 1000);
      const speed = late - t ? ([(toX - x) / time, (toY - y) / time] as const) : ([0, 0] as const);
      [spring.current.speed[0], spring.current.speed[1]] = speed;
      settle(thrown(size, now(), speed, room.width, put));
    };
    addEventListener("pointermove", move, { signal });
    for (const end of ["pointerup", "pointercancel"] as const) addEventListener(end, up, { signal });
  };
  const settle = (to: ReturnType<typeof thrown>) => {
    put = to.put;
    circleSize.value = to.size;
    send(shapeOf(to.size, room, put, null));
  };
  const keys = (event: KeyboardEvent) => {
    const way = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[event.key], on = event.target as HTMLElement;
    if (event.key === "Escape") circleSize.value = SMALLER[size];
    else if (way && !talks && event.shiftKey) {
      // What the hand does: a step of 60 pixels, and at the edge it is held.
      const at = shape(spring.current.goal);
      settle(thrown(size, size === "parked" ? { ...at, x: at.x + (put.edge === "left" ? 60 : -60) } : at, [way[0]! * 300, way[1]! * 300], room.width, put));
    } else if (way && size === "ring") {
      const all = [dial.current!, ...box.current!.querySelectorAll<HTMLElement>(".circle-key:not([disabled])")];
      all[(all.indexOf(on) + way[0]! + way[1]! + all.length) % all.length]!.focus();
    } else if (event.key === "Tab" && size === "window") {
      // Nothing behind it can be seen, so the keyboard stays.
      const all = focusable(box.current!), end = all.at(event.shiftKey ? 0 : -1);
      if (on !== end) return;
      all.at(event.shiftKey ? -1 : 0)?.focus();
    } else return;
    event.preventDefault();
    event.stopPropagation();
  };

  const on = size === "ring" ? actions.value.slice(0, 9) : [], shown = useRef(on);
  // They go back behind the dial before they are gone.
  if (on.length) shown.current = on;
  const larger = LARGER[size], { current: words } = laid;
  return (
    <div
      class="circle" ref={useAttached((element) => { box.current = element; const end = over(element) as () => void; return () => ((box.current = null), end()); })}
      data-size={size} data-wide={isWide(room.width) || undefined} data-busy={busy || undefined} data-lamp="rim" role={talks ? "dialog" : "group"} aria-label="Intelligence" aria-modal={size === "window" || undefined}
      onPointerDown={down} onKeyDown={keys}
    >
      <div class="circle-glass" />
      <div class="circle-keys">
        {shown.current.map((a, i, { length }) => (
          <button
            key={a.id} type="button" class="circle-key" data-lamp aria-label={a.title} data-tip={a.title} disabled={a.off?.() || undefined} inert={size !== "ring"}
            style={{ width: `${KEY}px`, height: `${KEY}px`, "--x": Math.sin(direction(i, length)).toFixed(4), "--y": (-Math.cos(direction(i, length))).toFixed(4) }} onClick={() => a.run()}
          >
            <Icon name={a.icon} size={20} />
          </button>
        ))}
      </div>
      <button
        type="button" class="circle-dial" ref={dial} style={{ width: `${drawn}px`, height: `${drawn}px` }}
        aria-label={`Intelligence, ${busy ? status : "ready"}. ${{ ring: "Open the panel", parked: "Back to the ring", panel: "Fill the window", window: "Make it a panel", bar: "" }[size]}`}
        aria-description={talks ? undefined : "Arrow keys go to its actions, Shift and the arrow keys move it, Escape puts it away."}
        onClick={() => !dragged.current && (circleSize.value = larger)}
      >
        <AssistantDial seconds={seconds} busy={busy} size={drawn} />
      </button>
      {size === "ring" && busy && <p class="circle-say" aria-hidden="true">{status}</p>}
      <div class="circle-clip"><div class="circle-words" inert={!talks} style={{ width: `${words.w}px`, height: `${words.h}px`, "--at": `${words.ox}px`, "--low": `${words.oy + words.os / 2}px` }}>
        <header>
          <div><h2>Intelligence</h2><p role="status">{status}</p></div>
          <IconKey icon={size === "window" ? "restore" : "fullscreen"} label={size === "window" ? "Make it a panel" : "Fill the window"} onClick={() => (circleSize.value = larger)} />
          <IconKey icon="dial" label="Back to the ring" onClick={() => (circleSize.value = "ring")} />
          <IconKey icon="close" label="Close" onClick={() => (circleSize.value = "bar")} />
        </header>
        <main>{children}</main>
      </div></div>
    </div>
  );
}
