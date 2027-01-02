// The shield at the end of the address bar: how much was stopped on this page, and its switch.
import { useEffect, useRef } from "preact/hooks";
import type { BlockingState } from "../api/gen/BlockingState";
import type { Tab } from "../api/gen/Tab";
import { openSettings } from "../command";
import { Choice, Icon, Key, openPopover, Switch, type Layer } from "../controls";
import { win } from "../state/store";
import { all, isLasting, now, number, turn } from "./state";

const stopped = (n: number) => (n === 1 ? "request stopped on this page" : "requests stopped on this page");
function words({ ready, failed, on, count }: BlockingState) {
  if (!ready) return failed ? "Nothing is blocked: the rules couldn't be loaded" : "Nothing is blocked yet: the rules are being loaded";
  if (!on) return "Nothing is blocked on this site";
  const n = all(count);
  return n ? `${number(n)} ${stopped(n)}` : "Nothing stopped on this page";
}

export function Shield({ tab }: { tab: Tab }) {
  const own = useRef<HTMLButtonElement>(null), layer = useRef<Layer>(undefined), s = now.value, there = s?.tab === tab.id && !!s.site && s.level !== "off";
  useEffect(() => () => layer.current?.close(), [tab.id, there]);
  if (!there) return null;
  const works = s.ready && s.on, n = works ? all(s.count) : 0, say = words(s);
  return (
    <button
      ref={own} type="button" class="b-shield" data-failed={s.failed ? "" : undefined} aria-label={`${say}. Ads and trackers`} aria-haspopup="dialog" data-tip={say}
      onClick={() => (layer.current = openPopover(own.current!, "Ads and trackers", () => <Panel />, { gap: 7 }))}
    >
      <Icon name={works ? "shield" : "shieldOff"} size={14} />
      {n > 0 && <span>{number(n)}</span>}
    </button>
  );
}

function Panel() {
  const s = now.value;
  if (!s?.site) return null;
  const { site, on, count, total } = s, ghost = win.value?.ghost, lasting = isLasting(site), n = all(count), sum = number(all(total));
  return (
    <div class="b-panel">
      {!s.ready ? <div class="b-say"><h3>{s.failed ? "Nothing is blocked" : "Nothing is blocked yet"}</h3><p>{s.failed ?? "The rules are being loaded. This takes a moment."}</p></div>
        : !on ? <div class="b-say"><h3>Nothing is blocked here</h3><p>Ads and trackers of this site are let through.</p></div>
        : <>
            <p class="b-many"><b>{number(n)}</b> <span>{stopped(n)}</span></p>
            <dl><div><dt>Ads</dt><dd>{number(count.ads)}</dd></div><div><dt>Trackers</dt><dd>{number(count.trackers)}</dd></div><div data-tip="Harmful sites, notices, your own rules, and what no list calls an ad or a tracker"><dt>Other</dt><dd>{number(count.other)}</dd></div></dl>
          </>}
      <div class="b-switch">
        <div><h3 id="b-site">Block on this site</h3><p class="cut" dir="ltr">{site}</p></div>
        <Switch aria-labelledby="b-site" on={on} onChange={(to) => turn(site, to, lasting)} />
      </div>
      {!on && !ghost && (
        <div class="b-long">
          <Choice label="For how long it is off" options={[{ value: "now", label: "Only for now" }, { value: "always", label: "Always" }]} value={lasting ? "always" : "now"} onChange={(to) => turn(site, false, to === "always")} />
          <p>{lasting ? "Off until you switch it on again." : "Blocking is back when VANTA starts again."}</p>
        </div>
      )}
      <footer>
        <p>{ghost ? `${sum} stopped in Ghost. Nothing of this is kept.` : `${sum} stopped in all`}</p>
        <Key look="quiet" onClick={() => void openSettings("blocking")}>Settings</Key>
      </footer>
    </div>
  );
}
