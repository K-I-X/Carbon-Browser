// Saying something to the person: a toast in the corner, or a question in the middle.
import { signal } from "@preact/signals";
import type { ComponentChildren } from "preact";
import { useEffect, useLayoutEffect, useRef, useState } from "preact/hooks";
import { Icon } from "../icons/Icon";
import type { IconName } from "../icons/icons";
import { over, remeasure } from "../layout";
import { ms } from "../look/look";
import { Tick } from "./choose";
import { IconKey, Key } from "./key";
import { openLayer, reside, type Layer } from "./layer";
import { px } from "./words";

export interface Toast {
  text: string;
  /** A few quieter words after it. */
  note?: string;
  icon?: IconName;
  /** Something went wrong. Said at once to screen readers, and it stays longer. */
  bad?: boolean;
  /** For example Undo. Pressing it also closes the toast. */
  action?: { label: string; run: () => void };
  /** A newer toast with the same name takes the place of the older one. */
  name?: string;
}
type Shown = Toast & { id: number; gone?: boolean };

const MOST = 3;
const toasts = signal<Shown[]>([]);
/** The mouse or the keyboard is on them, so none may leave. */
const held = signal(false);
let made = 0;

/** Shows a toast. At most three at once; more wait their turn. Returns how to take it away. */
export function toast(what: Toast | string): () => void {
  const next: Shown = { ...(typeof what === "string" ? { text: what } : what), id: ++made };
  const old = toasts.value.findIndex((t) => !t.gone && (t.name ?? t.text) === (next.name ?? next.text));
  toasts.value = old < 0 ? [...toasts.value, next] : toasts.value.with(old, next);
  return () => drop(next.id);
}
/** Shows what went wrong, if it does: `tell(call("tabs", …))`. */
export const tell = (work: Promise<unknown>) => void work.catch((error: Error) => toast({ text: error.message, bad: true, icon: "warning" }));

function drop(id: number) {
  toasts.value = toasts.value.map((t) => (t.id === id ? { ...t, gone: true } : t));
  setTimeout(() => {
    toasts.value = toasts.value.filter((t) => t.id !== id);
    if (!toasts.value.length) held.value = false;
  }, Math.max(ms(140), 60));
}

function OneToast({ id, text, note, icon, bad, action, gone }: Shown) {
  const box = useRef<HTMLDivElement>(null);
  const stop = held.value || gone;
  useEffect(() => {
    if (stop) return;
    const timer = setTimeout(() => drop(id), action || bad ? 9000 : 5000);
    return () => clearTimeout(timer);
  }, [id, stop]);
  // The others close up when one leaves.
  const top = useRef(0);
  useLayoutEffect(() => {
    const now = box.current!.offsetTop - box.current!.parentElement!.offsetHeight;
    if (top.current && now !== top.current && ms(1)) box.current!.animate([{ translate: `0 ${top.current - now}px` }, { translate: "0 0" }], { duration: ms(180), easing: "cubic-bezier(.2,.8,.2,1)" });
    top.current = now;
    remeasure();
  });
  return (
    <div class="v-toast" data-lamp="rim" ref={box} data-bad={bad || undefined} data-gone={gone || undefined} inert={gone}>
      {icon && <Icon name={icon} />}
      <span role={bad ? "alert" : undefined} dir="auto">{text}{note && <small> {note}</small>}</span>
      {action && <Key look="quiet" onClick={() => (drop(id), action.run())}>{action.label}</Key>}
      <IconKey icon="close" label="Dismiss" size="small" onClick={() => drop(id)} />
    </div>
  );
}
reside(() => {
  const shown = toasts.value.slice(0, MOST);
  return (
    <div
      class="v-toasts" {...(shown.length && { role: "region", "aria-label": "Notices" })} aria-live="polite" ref={over}
      onPointerEnter={() => (held.value = true)} onPointerLeave={() => (held.value = false)}
      onFocusIn={() => (held.value = true)} onFocusOut={() => (held.value = false)}
      onKeyDown={(e) => e.key === "Escape" && shown.forEach((t) => drop(t.id))}
    >
      {/* The newest on top, so the older ones stay where they are. */}
      {shown.toReversed().map((t) => <OneToast key={t.id} {...t} />)}
    </div>
  );
});

/** A dialog with its own contents. `body` gets a function that closes it. */
export function openDialog(title: string, body: (close: () => void) => ComponentChildren, { width = 420, closed, icon }: { width?: number; closed?: () => void; icon?: IconName } = {}): Layer {
  const Body = ({ layer }: { layer: Layer }) => (
    <div class="v-sheet" role="dialog" aria-modal="true" aria-labelledby={`v-d${layer.id}`} style={{ width: px(width) }}>
      <h2 id={`v-d${layer.id}`}>{icon && <Icon name={icon} />}{title}</h2>
      {body(layer.close)}
    </div>
  );
  return openLayer({ kind: "dialog", closed, body: Body })!;
}
/** The row of keys at the foot of a dialog: the main one first. */
export const Answers = ({ children }: { children: ComponentChildren }) => <div class="v-answers">{children}</div>;

export interface Question {
  title: string;
  text?: string;
  /** What happens: `Close 5 tabs`, not `OK`. */
  yes: string;
  no?: string;
  danger?: boolean;
  /** `Don't ask again`: the answer comes with the promise. */
  remember?: string;
}
/** Asks before something that can't be undone. Prefer doing it, with Undo in a toast. */
export function ask({ title, text, yes, no = "Cancel", danger, remember }: Question): Promise<{ yes: boolean; remember: boolean }> {
  return new Promise((resolve) => {
    let answer = { yes: false, remember: false };
    openDialog(title, (close) => <Asked {...{ text, yes, no, danger, remember, close }} say={(a) => (answer = a)} />, { closed: () => resolve(answer) });
  });
}
function Asked({ text, yes, no, danger, remember, close, say }: Omit<Question, "title"> & { close: () => void; say: (answer: { yes: boolean; remember: boolean }) => void }) {
  const [keep, setKeep] = useState(false);
  return (
    <>
      {text && <p dir="auto">{text}</p>}
      {remember && <Tick on={keep} onChange={setKeep}>{remember}</Tick>}
      <Answers>
        <Key look="main" autofocus={!danger} danger={danger} onClick={() => (say({ yes: true, remember: keep }), close())}>{yes}</Key>
        <Key look="quiet" autofocus={danger} onClick={close}>{no}</Key>
      </Answers>
    </>
  );
}
