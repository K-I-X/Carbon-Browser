// Pictures of a page: what is in view, all of it, or a part that is drawn over it. And the page as a PDF.
import { signal } from "@preact/signals";
import { useEffect, useLayoutEffect, useRef, useState } from "preact/hooks";
import type { Download } from "../api/gen/Download";
import type { PictureOf } from "../api/gen/PictureOf";
import { call } from "../bridge";
import { Choice, Key, tell, toast } from "../controls";
import { modal, over } from "../layout";
import { keep } from "../state/keep";
import { activeTab } from "../state/store";
import { useRefs } from "../window/refs";
import { placeOf } from "../window/Stage";
import { send } from "./downloads";
import { openSmall } from "./Menu";

const copies = keep("tools.copyPicture", false);
const saved = (file: Download, text: string) => toast({ text, note: file.name, icon: "check", name: "picture", action: { label: "Show in its folder", run: () => send({ cmd: "show", id: file.id }) } });
async function take(tab: string, of: PictureOf) {
  const copy = copies.value, file = await call<Download | null, "tools">("tools", { cmd: "picture", tab, of, copy });
  if (file) saved(file, "Screenshot saved");
  else toast({ text: "Screenshot copied", icon: "check", name: "picture" });
}
export async function savePdf() {
  const tab = activeTab.value!.id, file = await call<Download, "tools">("tools", { cmd: "pdf", tab });
  saved(file, "Saved as PDF");
}

/** The tab of which a part is being chosen. */
const choosing = signal<string | null>(null);
export const openPicture = () => {
  const tab = activeTab.value!.id;
  openSmall("Take a screenshot", ({ close }) => {
    const pick = (of: PictureOf) => () => (close(), tell(take(tab, of)));
    return (
      <>
        <div class="g-list">
          <Key look="quiet" icon="monitor" autofocus onClick={pick("view")}>What is in view</Key>
          <Key look="quiet" icon="page" onClick={pick("whole")}>The whole page, to its end</Key>
          <Key look="quiet" icon="fullscreen" onClick={() => (close(), (choosing.value = tab))}>A part of it…</Key>
        </div>
        <Choice label="What happens to it" options={[{ value: "save", label: "Save as a file" }, { value: "copy", label: "Copy" }]} value={copies.value ? "copy" : "save"} onChange={(to) => copies.set(to === "copy")} />
        <p class="second">Only the page is in the picture, never VANTA's own window. Protected films stay black.</p>
      </>
    );
  });
};

interface Box { x: number; y: number; w: number; h: number }
const LEAST = 8;
/** Lies over the page while a part is chosen: drag one with the mouse, or move and size it with the arrow keys. */
export function PartOfPage() {
  const tab = choosing.value;
  return tab && activeTab.value?.id === tab ? <Part tab={tab} /> : null;
}
function Part({ tab }: { tab: string }) {
  const own = useRef<HTMLDivElement>(null), ref = useRefs<HTMLDivElement>((e) => void (own.current = e), over), [x, y, w, h] = placeOf(tab) as [number, number, number, number];
  const [box, put] = useState<Box>(() => ({ x: Math.round(w / 4), y: Math.round(h / 4), w: Math.round(w / 2), h: Math.round(h / 2) })), [drawn, draw] = useState(false), from = useRef<{ x: number; y: number } | null>(null);
  const end = () => void (choosing.value = null), fits = box.w >= LEAST && box.h >= LEAST;
  const done = () => fits && (end(), tell(take(tab, { part: { x: x + box.x, y: y + box.y, w: box.w, h: box.h } })));
  // The page underneath must not scroll away from what was drawn.
  useEffect(() => modal(), []);
  useLayoutEffect(() => own.current!.focus(), []);
  const clamp = (n: number, most: number) => Math.min(Math.max(0, Math.round(n)), Math.round(most));
  const at = (e: PointerEvent) => ({ x: clamp(e.clientX - x, w), y: clamp(e.clientY - y, h) });
  const key = (e: KeyboardEvent) => {
    const by = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key], far = e.ctrlKey ? 1 : 10;
    if (by) put(e.shiftKey ? { ...box, w: clamp(Math.max(LEAST, box.w + by[0]! * far), w - box.x), h: clamp(Math.max(LEAST, box.h + by[1]! * far), h - box.y) } : { ...box, x: clamp(box.x + by[0]! * far, w - box.w), y: clamp(box.y + by[1]! * far, h - box.h) });
    else if (e.key === "Enter" && e.target === own.current) done();
    else if (e.key === "Escape") end();
    else return;
    e.preventDefault();
    e.stopPropagation();
  };
  return (
    <div ref={ref} class="g-part" tabIndex={0} role="application" aria-label={`A part of the page, ${box.w} by ${box.h}. Arrow keys move it, with Shift they size it, Enter takes the picture, Escape leaves`} style={{ left: `${x}px`, top: `${y}px`, width: `${w}px`, height: `${h}px` }} onKeyDown={key}
      onPointerDown={(e) => {
        if (e.button !== 0 || (e.target as Element).closest("button")) return;
        e.currentTarget.setPointerCapture(e.pointerId);
        from.current = at(e);
        draw(true);
        put({ ...from.current, w: 0, h: 0 });
      }}
      onPointerMove={(e) => {
        const a = from.current, b = at(e);
        if (a) put({ x: Math.min(a.x, b.x), y: Math.min(a.y, b.y), w: Math.abs(a.x - b.x), h: Math.abs(a.y - b.y) });
      }}
      onPointerUp={() => void (from.current = null)} onLostPointerCapture={() => void (from.current = null)}>
      <i style={{ left: `${box.x}px`, top: `${box.y}px`, width: `${box.w}px`, height: `${box.h}px` }} />
      <div class="g-bar">
        <span>{drawn || fits ? `${box.w} × ${box.h}` : ""}</span>
        <Key look="main" disabled={!fits} onClick={done}>{copies.value ? "Copy this part" : "Save this part"}</Key>
        <Key look="quiet" onClick={end}>Cancel</Key>
      </div>
    </div>
  );
}
