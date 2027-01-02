// A plain working window, until the designed one takes its place.
import { useState } from "preact/hooks";
import { call } from "./bridge";
import { drag, maximizeButton, noDrag, over, pane } from "./layout";
import { activeTab, isOwnPage, tabs } from "./state/store";
import "./plain.css";

const run = (work: Promise<unknown>, say: (error: string) => void) => void work.catch((error: Error) => say(error.message));

export function App() {
  const [error, say] = useState("");
  const [typed, type] = useState<string | null>(null);
  const tab = activeTab.value;
  const ask = (args: Parameters<typeof call<void, "tabs">>[1]) => run(call("tabs", args), say);
  return (
    <div class="window">
      <header ref={drag}>
        {tabs.value.tabs.map((t) => (
          <span key={t.id} class="tab" ref={noDrag} aria-current={t.id === tab?.id}>
            <button onClick={() => ask({ cmd: "activate", tab: t.id })}>{t.name ?? t.title}</button>
            <button aria-label={`Close ${t.title}`} onClick={() => ask({ cmd: "close", tabs: [t.id] })}>×</button>
          </span>
        ))}
        <button ref={noDrag} aria-label="New tab" onClick={() => ask({ cmd: "open", url: null, background: false, place: null })}>+</button>
        <span class="caption" ref={noDrag}>
          <button aria-label="Minimize" onClick={() => run(call("window", { cmd: "minimize" }), say)}>–</button>
          <button aria-label="Maximize" ref={maximizeButton} onClick={() => run(call("window", { cmd: "toggleMaximize" }), say)}>□</button>
          <button aria-label="Close" onClick={() => run(call("window", { cmd: "close" }), say)}>×</button>
        </span>
      </header>
      {tab && (
        <form onSubmit={(e) => (e.preventDefault(), typed && ask({ cmd: "navigate", tab: tab.id, url: typed }), type(null))}>
          <button type="button" disabled={!tab.canBack} onClick={() => ask({ cmd: "back", tab: tab.id })}>Back</button>
          <button type="button" disabled={!tab.canForward} onClick={() => ask({ cmd: "forward", tab: tab.id })}>Forward</button>
          <button type="button" onClick={() => ask(tab.loading ? { cmd: "stop", tab: tab.id } : { cmd: "reload", tab: tab.id, hard: false })}>{tab.loading ? "Stop" : "Reload"}</button>
          <input aria-label="Address" value={typed ?? (isOwnPage(tab.url) ? "" : tab.url)} onInput={(e) => type(e.currentTarget.value)} />
        </form>
      )}
      <main>{tab && (isOwnPage(tab.url) ? <p>New tab. Type an address above.</p> : <div class="pane" key={tab.id} ref={pane(tab.id)} />)}</main>
      {error && <p class="toast" role="alert" ref={over}>{error} <button onClick={() => say("")}>Close</button></p>}
    </div>
  );
}
