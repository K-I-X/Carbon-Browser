// A saved moment: what was open at a time of the day, drawn as it stood, to bring back into a Space of its own.
import type { Split } from "../api/gen/Split";
import type { Tab } from "../api/gen/Tab";
import { Key, SiteIcon } from "../controls";
import { parts } from "../window/split";

export interface Moment {
  at: number;
  tabs: readonly Pick<Tab, "id" | "url" | "title" | "name" | "icon">[];
  splits: readonly Split[];
}
const MOST = 6;
const many = (n: number) => `${n} ${n === 1 ? "tab" : "tabs"}`;
/** "7 tabs, 2 side by side". */
export function inWords({ tabs, splits }: Moment) {
  const beside = splits.reduce((n, s) => n + s.tabs.length, 0);
  return beside ? `${many(tabs.length)}, ${beside} side by side` : many(tabs.length);
}

export function MomentCard({ moment, when, restore, forget }: { moment: Moment; when: string; restore?: () => void; forget?: () => void }) {
  const { tabs, splits } = moment, beside = new Set(splits.flatMap((s) => s.tabs)), alone = tabs.filter((t) => !beside.has(t.id));
  const name = (t: Moment["tabs"][number]) => t.name ?? (t.title || t.url);
  return (
    <div class="moment">
      <h3>{when}</h3>
      {splits.map((split) => (
        <div class="moment-split" key={split.id}>
          {parts(split, split.tabs.length).map(({ x, y, w, h }, i) => {
            const tab = tabs.find((t) => t.id === split.tabs[i]);
            return <div key={i} style={{ left: `${x * 100}%`, top: `${y * 100}%`, width: `${w * 100}%`, height: `${h * 100}%` }}><span><SiteIcon src={tab?.icon ?? null} /><span class="cut" dir="auto">{tab && name(tab)}</span></span></div>;
          })}
        </div>
      ))}
      {alone.length > 0 && <ul>{alone.slice(0, MOST).map((t) => <li key={t.id}><SiteIcon src={t.icon} /><span class="cut" dir="auto">{name(t)}</span></li>)}</ul>}
      {alone.length > MOST && <p>{`and ${alone.length - MOST} more`}</p>}
      <footer>
        {restore && <Key look="main" onClick={restore}>Open in a new Space</Key>}
        {forget && <Key look="quiet" danger onClick={forget}>Delete</Key>}
      </footer>
      {restore && <p>What is open now stays as it is.</p>}
    </div>
  );
}
