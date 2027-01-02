// What was chosen for comparing, at the foot of the window until it is opened side by side.
import { IconKey, Key } from "../controls";
import { compare, MOST } from "./do";
import { chosen, say } from "./state";
import { plain } from "./words";

export function Tray() {
  const list = chosen.value, words = say.value;
  if (!list.length) return null;
  return (
    <aside class="s-tray" aria-label={words.chosen(list.length)} data-lamp="rim">
      <ol>
        {list.map((f) => (
          <li key={f.url}>
            <b dir="ltr">{f.shown.host}</b><span class="cut" dir="auto">{plain(f.title)}</span>
            <IconKey icon="close" label={words.dropCompare} size="small" onClick={() => void (chosen.value = list.filter((c) => c !== f))} />
          </li>
        ))}
        {Array.from({ length: MOST - list.length }, (_, i) => <li key={i} class="s-room" aria-hidden="true" />)}
      </ol>
      <div>
        <Key look="main" icon="split" disabled={list.length < 2} onClick={compare}>{words.compare}</Key>
        <Key look="quiet" onClick={() => void (chosen.value = [])}>{words.clear}</Key>
      </div>
    </aside>
  );
}
