import { render } from "preact";
import { App } from "./App";
import { connect, webview } from "./bridge";
import { watchLayout } from "./layout";
import { start } from "./state/store";

const host = webview() ?? (import.meta.env.DEV ? (await import("./mock/host")).mock : undefined);
if (host) connect(host);
watchLayout();
await start();
render(<App />, document.getElementById("app")!);
