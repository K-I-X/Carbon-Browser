// The first launch: the film, its last picture as ordinary elements, and the way from there to whatever comes next. The last
// picture is also all that is shown when movement is turned off or the graphics card can't play the film.
import type { ComponentChildren } from "preact";
import { useEffect, useLayoutEffect, useRef, useState } from "preact/hooks";
import { Key } from "../controls";
import { Mark } from "../dial/Mark";
import { arrive, TIP } from "../dial/turn";
import { WORD } from "../dial/word";
import { drag, noDrag, over, remeasure } from "../layout";
import { calm, dress } from "../look/look";
import { colours } from "../look/theme";
import { THEMES } from "../look/themes";
import { halt, run } from "../motion";
import { CUE, type Film, makeFilm } from "./film";
import { play } from "./sound";
import "./intro.css";

interface Props {
  /** Whether the person has sounds on. It can be switched during the film. */
  sound?: boolean;
  /** What comes next. It is drawn underneath before the film leaves; an element with `autofocus` gets the keyboard. With a
   * `<DayDial>` on the screen behind the film, the film's V becomes its pointer and the film's scale its scale. */
  children?: ComponentChildren;
  onDone?(): void;
  /** Stops the film at one moment, for looking at it. */
  hold?: number;
}
type Phase = "film" | "leaving" | "done";

const smooth = (from: number, to: number, x: number) => {
  const k = Math.max(0, Math.min(1, (x - from) / (to - from)));
  return k * k * (3 - 2 * k);
};
const settle = (from: number, to: number, x: number) => 1 - (1 - Math.max(0, Math.min(1, (x - from) / (to - from)))) ** 3;

/** Everything is placed from the mark: its size, where its top is, and how large one design pixel is. */
function room(width: number, height: number) {
  const scale = Math.min(height / 900, width / 760, 2.4);
  return { width, height, scale, mark: 300 * scale, top: (height - 476 * scale) * 0.443 };
}
type Room = ReturnType<typeof room>;

export function Intro({ sound = false, children, onDone, hold }: Props) {
  const [phase, go] = useState<Phase>("film");
  const [loud, setLoud] = useState(sound);
  const [still, setStill] = useState(() => calm.peek());
  const [size, resize] = useState(() => room(innerWidth, innerHeight));
  const root = useRef<HTMLDivElement>(null), canvas = useRef<HTMLCanvasElement>(null), next = useRef<HTMLDivElement>(null);
  const clock = useRef(0), playing = useRef<Film | null>(null);
  const now = useRef(size);
  now.current = size;

  useLayoutEffect(() => {
    // The film has its own light, whatever theme the window wears.
    dress(root.current!, colours(THEMES[0]!), true);
    root.current!.focus({ preventScroll: true });
    const follow = () => resize(room(innerWidth, innerHeight));
    addEventListener("resize", follow);
    return () => removeEventListener("resize", follow);
  }, []);

  // The film. One clock runs the picture and the lettering. It only counts time in which pictures were shown, so a slow start
  // or a hidden window doesn't cut anything out.
  useEffect(() => {
    if (phase !== "film") return;
    if (still) {
      root.current!.style.setProperty("--card", "1");
      letter(root.current!, CUE.end);
      if (hold !== undefined) return;
      const timer = setTimeout(() => go("leaving"), 3200);
      return () => clearTimeout(timer);
    }
    const film = (playing.current = makeFilm(canvas.current!));
    if (!film) return setStill(true);
    const lost = () => setStill(true);
    canvas.current!.addEventListener("webglcontextlost", lost);
    let frame = 0, before = 0, slow = 0, seen = 0, share = 1;
    const show = (moment: number) => {
      const passed = before ? Math.min(0.1, (moment - before) / 1000) : 0;
      before = moment;
      clock.current = hold ?? clock.current + passed;
      // On a slow computer the picture gets coarser rather than jerky.
      if (++seen > 8 && passed > 0.021 && share > 0.5 && ++slow > 6) [share, slow] = [share * 0.75, 0];
      draw(film, clock.current, now.current, share);
      letter(root.current!, clock.current);
      if (clock.current >= CUE.end) return go("leaving");
      if (hold === undefined) frame = requestAnimationFrame(show);
    };
    frame = requestAnimationFrame(show);
    return () => {
      cancelAnimationFrame(frame);
      canvas.current?.removeEventListener("webglcontextlost", lost);
    };
  }, [phase, still, hold]);

  useEffect(() => (loud && !still && phase === "film" ? play(clock.current) : undefined), [loud, still, phase]);

  // Leaving. What comes next is already drawn underneath, so there is no cut: the V and the scale go to where the clock has
  // them, moved by the clock's own springs, and the dark lifts.
  const skipped = useRef(false);
  useLayoutEffect(() => {
    if (phase !== "leaving") return;
    const whole = root.current!, part = (name: string) => whole.querySelector<HTMLElement>(name)!, { width, mark, top, scale } = now.current;
    const tip = top + mark * 0.97, dial = calm.peek() || skipped.current ? null : arrive({ x: width / 2, top: tip + TIP, radius: R * scale, pointer: mark });
    const fades: [HTMLElement, KeyframeAnimationOptions][] = dial
      ? [[part(".intro-dark"), { duration: 420, delay: 180, easing: "ease-in-out" }], [part(".intro-words"), { duration: 200 }], [part(".intro-keys"), { duration: 200 }], [part(".intro-marks"), { duration: 260, delay: 260 }]]
      : [[whole, { duration: calm.peek() ? 120 : skipped.current ? 220 : 420, easing: "ease-in-out" }]];
    const ends: Promise<unknown>[] = fades.map(([element, how]) => element.animate({ opacity: [1, 0] }, { ...how, fill: "both" }).finished);
    let follow = () => false;
    if (dial) {
      // The logo is in one place at a time: not in the film any more, and not yet on the clock.
      canvas.current?.remove();
      dial.hand.style.visibility = "hidden";
      ends.push(new Promise<void>((there) => {
        follow = () => {
          const { tip: [x, y], middle: [mx, my], pointer, lean, radius, turned, there: done } = dial.pose();
          part(".intro-mark").style.transform = `translate(${x - width / 2}px, ${y - tip}px) rotate(${lean}rad) scale(${pointer / mark})`;
          part(".intro-marks").style.transform = `translate(${mx - width / 2}px, ${my - tip - TIP - R * scale}px) rotate(${turned}rad) scale(${radius / (R * scale)})`;
          if (done) there();
          return !done;
        };
        run(follow, "draw");
      }));
    }
    let gone = false;
    void Promise.allSettled(ends).then(() => gone || go("done"));
    return () => {
      gone = true;
      halt(follow);
      if (dial) dial.hand.style.visibility = "";
    };
  }, [phase]);

  useEffect(() => {
    remeasure();
    if (phase !== "done") return;
    playing.current?.end();
    next.current?.querySelector<HTMLElement>("[autofocus]")?.focus();
    onDone?.();
  }, [phase]);

  const skip = () => {
    if (phase !== "film") return;
    skipped.current = true;
    go("leaving");
  };
  return (
    <>
      {phase !== "film" && <div class="intro-next" ref={next} inert={phase !== "done"}>{children}</div>}
      {phase !== "done" && (
        <div
          class="intro" ref={root} tabIndex={-1} role="dialog" aria-modal="true" aria-label="VANTA, Beyond Browsing."
          data-still={still || undefined}
          onClick={skip}
          onKeyDown={(event) => {
            // Keys that move between the two buttons or press them are left to do that.
            const button = event.target !== event.currentTarget && (event.key === "Enter" || event.key === " ");
            if (!button && !["Tab", "Shift", "Control", "Alt", "Meta"].includes(event.key)) skip();
          }}
        >
          <div class="intro-dark" ref={over} />
          {!still && <canvas ref={canvas} aria-hidden="true" />}
          <div class="intro-drag" ref={drag} />
          <Card {...size} />
          <div class="intro-keys" ref={noDrag} onClick={(event) => event.stopPropagation()}>
            {!still && <Key look="quiet" icon={loud ? "sound" : "mute"} aria-pressed={loud} aria-label="Sound" onClick={() => setLoud(!loud)}>{loud ? "Sound on" : "Sound off"}</Key>}
            <Key look="quiet" onClick={skip}>Skip</Key>
          </div>
        </div>
      )}
    </>
  );
}

function draw(film: Film, time: number, { width, height, scale, mark, top }: Room, share: number) {
  // The camera comes to rest: a slow push out that ends where the last picture is.
  const zoom = 1 + 0.07 * (1 - settle(0, 4.7, time)), middle = top + mark * 0.6;
  // More than this many pixels look no better and cost a small computer its rhythm.
  const ratio = Math.min(devicePixelRatio, Math.sqrt(4.2e6 / (width * height))) * share;
  film.draw(time, { width, height, ratio, tip: [width / 2, middle + (top + mark * 0.97 - middle) * zoom], mark: mark * zoom, scale: scale * zoom });
}

/** Puts the lettering where the clock is: a light goes across the name while its letters come to rest. */
function letter(root: HTMLElement, time: number) {
  const { style } = root;
  style.setProperty("--name", String(smooth(CUE.name, CUE.name + 0.85, time)));
  style.setProperty("--slogan", String(smooth(CUE.slogan, CUE.slogan + 0.6, time)));
  style.setProperty("--card", String(smooth(CUE.end - 0.35, CUE.end - 0.1, time)));
  const apart = 1 - settle(CUE.name, CUE.name + 1.5, time);
  root.querySelectorAll(".intro-name path").forEach((path, i) => path.setAttribute("transform", `translate(${WORD.letters[i]![0] + (i - 2) * 16 * apart})`));
}

/** The film's dial is the clock's, as large as the window asks for. */
const R = 1180;
const MARKS = Array.from({ length: 91 }, (_, i) => i - 45);
function Card({ width, scale, mark, top }: Room) {
  const px = (n: number) => `${n * scale}px`;
  return (
    <>
      <div class="intro-card">
        <svg class="intro-marks" style={{ left: `${width / 2}px`, top: `${top + mark * 0.97}px`, transformOrigin: `0 ${(R + 3) * scale}px` }} width="1" height="1" aria-hidden="true">
          <g transform={`scale(${scale})`}>
            {MARKS.map((k) => (
              <path key={k} d={`M0-${R - 3}v${k % 12 === 0 ? 16 : k % 3 === 0 ? 10 : 6}`} transform={`translate(0 ${R + 3}) rotate(${(k * 5) / 12})`} opacity={0.62 * Math.exp(-((k / 21) ** 2))} stroke-width={1 / scale} />
            ))}
          </g>
        </svg>
        <div class="intro-mark" style={{ left: `${width / 2 - mark / 2}px`, top: `${top}px`, width: `${mark}px`, height: `${mark}px` }}><Mark size={mark} flat={false} /></div>
      </div>
      <div class="intro-words" style={{ top: `${top + 386 * scale}px` }}>
        <svg class="intro-name" viewBox={`-32 0 ${WORD.width + 64} 100`} style={{ height: px(44) }} role="img" aria-label="VANTA">
          {WORD.letters.map(([x, d]) => <path key={x} d={d} transform={`translate(${x})`} />)}
        </svg>
        <p style={{ fontSize: `max(13px, ${px(17)})`, marginTop: px(22) }}>Beyond Browsing.</p>
      </div>
    </>
  );
}
