import { render } from "preact";
import "../motion";
import "../look/look";
import "./search.css";
import { Page } from "./Page";
import { results, returnTo, say, start } from "./state";
import { startKeys } from "./keys";

await start();
// A letter in another font is wider, so a page drawn before its fonts are there moves when they come. They lie on this computer.
await Promise.race([document.fonts.load(`16px "National Park", "Readex Pro"`, `a${say.value.search}${JSON.stringify(results.value)}`), new Promise((r) => setTimeout(r, 80))]).catch(() => {});
render(<Page />, document.getElementById("app")!);
returnTo();
startKeys();
