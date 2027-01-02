// Sums and units. VANTA's own program works them out, as in the address bar: nothing is sent anywhere.
import { useEffect, useRef, useState } from "preact/hooks";
import type { Suggestions } from "../api/gen/Suggestions";
import { call } from "../bridge";
import { Field, IconKey } from "../controls";
import { copy } from "./Library";
import { openSmall } from "./Menu";

interface Sum { text: string; is: string; copy: string }
const EXAMPLES = ["15% of 240", "(3.5 + 2) * 4", "26.2 miles in km", "72 °F in °C", "3.5 GB in MB"];
/** What was worked out, the newest first, until the window closes. */
let past: Sum[] = [];
async function work(text: string): Promise<Sum | null> {
  // The equals sign says that it is a sum: then no search engine is asked what could be meant.
  const { items } = await call<Suggestions, "address">("address", { cmd: "suggest", text: `=${text}`, complete: false });
  const sum = items.find((i) => i.kind === "answer");
  return sum ? { text, is: sum.title, copy: sum.url } : null;
}
export const openCalculator = () => openSmall("Calculator and units", Calculator);
function Calculator() {
  const [text, type] = useState(""), [now, set] = useState<Sum | null>(null), [done, keep] = useState(past), asked = useRef(0);
  useEffect(() => {
    const mine = ++asked.current;
    if (!text.trim()) return set(null);
    work(text).then((sum) => void (mine === asked.current && set(sum)), () => {});
  }, [text]);
  const enter = () => {
    if (!now) return;
    keep((past = [now, ...past.filter((p) => p.text !== now.text)].slice(0, 20)));
    type(now.copy);
  };
  return (
    <>
      <Field width="100%" value={text} onInput={type} label="Sum or units" placeholder="12 * 8, or 5 ft in cm" autofocus maxLength={200} onKeyDown={(e) => e.key === "Enter" && (e.preventDefault(), e.stopPropagation(), enter())} />
      <div class="g-sum">
        <output aria-live="polite" dir="ltr">{now ? now.is : text.trim() ? <small>That isn't a whole sum yet.</small> : <small>Enter keeps the answer and goes on with it.</small>}</output>
        {now && <IconKey icon="copy" label="Copy the answer" size="small" onClick={() => void copy(now.copy)} />}
      </div>
      <ul class="g-past scroll" aria-label={done.length ? "Worked out before" : "For example"}>
        {done.length
          ? done.map((p) => <li key={p.text}><button type="button" onClick={() => type(p.copy)} dir="ltr"><span class="cut">{p.text}</span><b class="cut">{p.is}</b></button></li>)
          : EXAMPLES.map((e) => <li key={e}><button type="button" onClick={() => type(e)} dir="ltr"><span>{e}</span></button></li>)}
      </ul>
    </>
  );
}
