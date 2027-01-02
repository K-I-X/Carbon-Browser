// The window: the tabs, the bar, the page area, and what hides at the edges.
import { effect } from "@preact/signals";
import { useEffect } from "preact/hooks";
import "./command";
import "./blocking";
import { focusAddress } from "./address";
import { over } from "./layout";
import { First } from "./pages/first";
import { activeTab, win } from "./state/store";
import { Overview } from "./tabs/Overview";
import { Side } from "./tabs/Side";
import { Strip } from "./tabs/Strip";
import { BookmarksBar, FindBar, PartOfPage, Reader } from "./tools";
import { Bar } from "./window/Bar";
import { PanelBox } from "./window/Panel";
import "./window/keyboard";
import "./window/commands";
import { atTop, bare, barPeek, gone, overview } from "./window/frame";
import { Stage } from "./window/Stage";
import { useRefs } from "./window/refs";
import "./window/window.css";
import "./tabs/tabs.css";

// Another window is in front: this one steps back.
effect(() => void document.documentElement.toggleAttribute("data-blurred", win.value?.focused === false));

export function App() {
  const top = atTop.value, away = bare.value, open = barPeek.open.value, tab = activeTab.value;
  // A new, empty tab is for typing an address.
  useEffect(() => void (tab?.url.startsWith("vanta://newtab") && focusAddress()), [tab?.id, overview.value]);
  const ref = useRefs<HTMLDivElement>((e) => (barPeek.ref(e), () => barPeek.ref(null)), over);
  return (
    <>
      {!gone.value && (
        <>
          <div class="w-top" ref={ref} data-away={away || undefined} data-open={(away && open) || undefined} onFocusIn={() => away && barPeek.show()}>
            {top && <Strip />}
            <Bar />
            <BookmarksBar />
          </div>
          {away && !open && <div class="w-edge" data-side="top" ref={over} onPointerEnter={() => barPeek.near(80)} onPointerLeave={barPeek.far} />}
          {!top && <Side />}
        </>
      )}
      {/* After the bars, so the keyboard goes from them to the page. */}
      <Stage />
      {overview.value && <Overview />}
      {!gone.value && <PanelBox />}
      <FindBar />
      <Reader />
      <PartOfPage />
      <First />
    </>
  );
}
