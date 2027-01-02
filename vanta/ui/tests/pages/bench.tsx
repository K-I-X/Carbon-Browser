// The address bar, Ctrl+K and VANTA's own pages without the window around them, for tests/e2e/pages.mjs. Served by
// `npm run dev` at /tests/pages/bench.html; `?at=vanta://settings/appearance` opens a page, `?set=` and `?first` as in mock/host.
import { render } from "preact";
import { AddressBar } from "../../src/address";
import { call, connect } from "../../src/bridge";
import "../../src/command";
import "../../src/look/look";
import { mock } from "../../src/mock/host";
import { OwnPage } from "../../src/pages";
import { First } from "../../src/pages/first";
import { activeTab, isOwnPage, start, tabs } from "../../src/state/store";

connect(mock);
await Promise.all([start(), document.fonts.load("500 13px \"National Park\"")]);
const at = new URLSearchParams(location.search).get("at");
if (at) await call("tabs", { cmd: "navigate", tab: tabs.value.active!, url: at });

const Window = () => {
  const tab = activeTab.value;
  return tab && (
    <div style={{ display: "flex", flexDirection: "column", height: "100%", background: "var(--frame)" }}>
      <header style={{ display: "flex", alignItems: "center", height: "42px", padding: "0 7px" }}><AddressBar tab={tab} /></header>
      <main style={{ flex: 1, minHeight: 0, margin: "0 7px 7px", borderRadius: "10px", overflow: "hidden", background: "var(--page)" }}>{isOwnPage(tab.url) ? <OwnPage key={tab.id} tab={tab} /> : <p style={{ padding: "24px" }}>A web page.</p>}</main>
      <First />
    </div>
  );
};
render(<Window />, document.getElementById("app")!);
