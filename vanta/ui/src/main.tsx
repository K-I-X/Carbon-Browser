import { render } from "preact";
import { App } from "./App";
import { connect, webview } from "./bridge";
import { watchLayout } from "./layout";
import "./look/look";
import { start } from "./state/store";

const host = webview() ?? (import.meta.env.DEV ? (await import("./mock/host")).mock : undefined);
if (host) connect(host);
watchLayout();
// Without the second, the first words would be drawn in another typeface for a moment.
await Promise.all([start(), document.fonts.load("500 13px \"National Park\"")]);
render(<App />, document.getElementById("app")!);
