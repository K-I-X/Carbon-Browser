// The time in large figures and the day under it. While the dial is turned they say what time it is turned to.
import { signal } from "@preact/signals";
import { useLayoutEffect, useRef } from "preact/hooks";
import { life, useAttached } from "../motion";
import { onWallpaper } from "../wallpaper";
import { away } from "./day";
import { useNow } from "./now";
import "./dial.css";

/** The time under the pointer, to the minute, while the dial is turned away. Null when that is now. */
export const dialTime = signal<number | null>(null);

const clock = new Intl.DateTimeFormat(undefined, { hour: "numeric", minute: "2-digit" });
const date = new Intl.DateTimeFormat(undefined, { weekday: "long", day: "numeric", month: "long" });
/** Without "AM" and "PM", as on any clock. */
const figures = (time: number) => clock.formatToParts(time).filter((p) => p.type !== "dayPeriod").map((p) => p.value).join("").trim();

export function DialTime({ class: name = "" }: { class?: string }) {
  const now = useNow(), turned = dialTime.value, time = turned ?? now;
  const box = useRef<HTMLElement>(null), was = useRef({ text: "", turned: false });
  const text = figures(time);
  // One minute goes over into the next; under the hand there is no time for that.
  useLayoutEffect(() => {
    const { text: before, turned: then } = was.current;
    was.current = { text, turned: turned !== null };
    if (life.peek() !== "full" || then || turned !== null || before.length !== text.length) return;
    [...box.current!.children].forEach((figure, i) => before[i] !== text[i] && figure.animate({ translate: ["0 .22em", "0 0"], opacity: [0, 1] }, { duration: 340, easing: "cubic-bezier(.2,.8,.2,1)" }));
  }, [text]);
  return (
    <div class={`dial-time ${name}`}>
      <time ref={useBothRefs(box)} data-ground dateTime={new Date(time).toISOString().slice(0, 16)} aria-label={clock.format(time)}>{[...text].map((c, i) => <span key={i} data-thin={/\D/.test(c) || undefined} aria-hidden="true">{c}</span>)}</time>
      <p ref={useAttached(onWallpaper)} data-ground>{date.format(time)}{turned !== null && <>, <b>{away(turned, now)}</b></>}</p>
    </div>
  );
}
function useBothRefs(box: { current: HTMLElement | null }) {
  return useAttached<HTMLElement>((element) => {
    box.current = element;
    return onWallpaper(element);
  });
}
