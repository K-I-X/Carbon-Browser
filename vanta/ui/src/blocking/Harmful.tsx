// Drawn in place of a website that is on a list of harmful ones.
import { useEffect, useRef } from "preact/hooks";
import type { Tab } from "../api/gen/Tab";
import { call } from "../bridge";
import { Icon, Key, tell } from "../controls";
import * as act from "../tabs/act";

const OWN = "Your own rules";
export function Harmful({ tab }: { tab: Tab }) {
  const box = useRef<HTMLDivElement>(null), host = URL.parse(tab.url)?.host ?? tab.url;
  // No page is here to have the keyboard.
  useEffect(() => void (document.activeElement === document.body && act.isShown(tab.id) && box.current!.querySelector("button")!.focus()), [tab.url]);
  return (
    <div class="b-harmful" role="alertdialog" aria-labelledby="b-h" aria-describedby="b-p" ref={box}>
      <div>
        <Icon name="warning" size={24} />
        <h2 id="b-h">VANTA didn't open this site</h2>
        <p class="b-host" dir="ltr">{host}</p>
        <div id="b-p">
          <p>{tab.blocked === OWN ? "One of the rules you wrote yourself stops it." : `The list “${tab.blocked}” stops it. Sites are on such lists for cheating people, for programs nobody wants, or because they only lead to ads.`}</p>
          <p>Opening it anyway counts for this site only, until VANTA closes.</p>
        </div>
        <div class="b-ways">
          {tab.canBack ? <Key look="main" onClick={() => act.send({ cmd: "back", tab: tab.id })}>Go back</Key> : <Key look="main" onClick={() => act.close([tab.id])}>Close this tab</Key>}
          <Key look="quiet" onClick={() => tell(call("blocking", { cmd: "open", tab: tab.id }))}>Open it anyway</Key>
        </div>
      </div>
    </div>
  );
}
