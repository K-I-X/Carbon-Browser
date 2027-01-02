// Two small answers to the hand, for a few large things only: a card that leans towards the pointer, and a ring of light
// from where it was pressed.
import { life } from "./life.ts";
import { Spring } from "./spring.ts";

/** Leans up to `most` degrees towards the pointer. Returns how to end it. */
export function tilt(element: HTMLElement, most = 3) {
  const spring = new Spring([0, 0], { quick: 16, damp: 0.62 }, ([x, y]) => (element.style.transform = x || y ? `perspective(800px) rotateX(${x!.toFixed(2)}deg) rotateY(${y!.toFixed(2)}deg)` : ""), 0.01);
  const leave = new AbortController(), { signal } = leave;
  element.addEventListener("pointermove", (e) => {
    if (life.peek() !== "full" || e.pointerType === "touch") return;
    const { left, top, width, height } = element.getBoundingClientRect();
    spring.to([(0.5 - (e.clientY - top) / height) * 2 * most, ((e.clientX - left) / width - 0.5) * 2 * most]);
  }, { signal, passive: true });
  element.addEventListener("pointerleave", () => spring.to([0, 0]), { signal });
  return () => (leave.abort(), spring.jump([0, 0]));
}

/** A ring of light that runs out from the press and is gone. The element must be positioned. */
export function ripple(element: HTMLElement, e: { clientX: number; clientY: number }) {
  if (life.peek() !== "full") return;
  const { left, top, width, height } = element.getBoundingClientRect(), x = e.clientX - left, y = e.clientY - top;
  const far = Math.hypot(Math.max(x, width - x), Math.max(y, height - y));
  const hold = document.createElement("span"), ring = document.createElement("span");
  hold.className = "m-ripple";
  hold.ariaHidden = "true";
  Object.assign(ring.style, { left: `${x - far}px`, top: `${y - far}px`, width: `${2 * far}px`, height: `${2 * far}px` });
  hold.append(ring);
  element.append(hold);
  ring.animate([{ scale: 0.06, opacity: 1 }, { scale: 1, opacity: 0 }], { duration: 480, easing: "cubic-bezier(.15,.6,.3,1)" }).finished.then(() => hold.remove(), () => hold.remove());
}
