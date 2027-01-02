// "Clear browsing data": what goes, from when, and the sentence that says so before it does.
import { useState } from "preact/hooks";
import type { Kept } from "../api/gen/Kept";
import { call } from "../bridge";
import { Answers, Key, openDialog, Select, tell, Tick, toast } from "../controls";
import { win } from "../state/store";
import { can } from "./can";
import { canDownload, downloads } from "./downloads";
import { startOfDay } from "./words";

const HOUR = 3_600_000;
const SPANS = {
  hour: ["The last hour", () => Date.now() - HOUR], day: ["Today", () => startOfDay(Date.now())], week: ["The last 7 days", () => Date.now() - 7 * 24 * HOUR], month: ["The last 4 weeks", () => Date.now() - 28 * 24 * HOUR], all: ["Everything, from the beginning", () => 0],
} as const satisfies Record<string, readonly [string, () => number]>;
type Span = keyof typeof SPANS;
const ENGINE: Record<Kept, [string, string]> = {
  cookies: ["Cookies and site data", "You will be signed out of websites."], cache: ["Saved copies of pages and pictures", "Websites load a little slower the first time."],
  forms: ["What you typed into forms", "Names, addresses and searches that websites' fields offered again."], passwords: ["Saved passwords", "They are gone for good. Make sure you know them."], permissions: ["What websites may do", "All of them, however old: no dates are kept. Websites have to ask again for the camera, your place and the like."],
};

function Clear({ close }: { close: () => void }) {
  const [span, setSpan] = useState<Span>("hour"), [what, choose] = useState<ReadonlySet<string>>(new Set(["history", ...(can("clear") ? ["cookies", "cache"] : [])])), [busy, work] = useState(false);
  const rows: [string, string, string][] = [
    ["history", "History", "The list of visits. The address bar stops offering these pages."],
    ...(canDownload.value ? [["downloads", "The list of downloads", "The files stay where they are."] as [string, string, string]] : []),
    ...(can("clear") ? Object.entries(ENGINE).map(([id, [title, text]]) => [id, title, text] as [string, string, string]) : []),
  ];
  const clear = async () => {
    const from = SPANS[span][1](), engine = Object.keys(ENGINE).filter((k) => what.has(k)) as Kept[];
    work(true);
    try {
      if (what.has("history")) await call("history", { cmd: "clear", from, to: null });
      if (what.has("downloads")) await call("downloads", { cmd: "remove", ids: downloads.value.filter((d) => d.started >= from && d.state !== "going" && d.state !== "paused").map((d) => d.id) });
      if (engine.length) await call("tools", { cmd: "clear", what: engine, from });
      // The history page looks again.
      dispatchEvent(new Event("focus"));
      toast({ text: "Cleared", note: rows.filter(([id]) => what.has(id)).map(([, title]) => title).join(", "), icon: "check", name: "cleared" });
      close();
    } finally {
      work(false);
    }
  };
  return (
    <div class="l-clear">
      <Select label="From when" options={(Object.keys(SPANS) as Span[]).map((value) => ({ value, label: SPANS[value][0] }))} value={span} onChange={setSpan} width="100%" />
      <div>
        {rows.map(([id, title, text]) => (
          <Tick key={id} on={what.has(id)} onChange={(on) => choose(new Set(on ? [...what, id] : [...what].filter((w) => w !== id)))}><span><b>{title}</b><small>{text}</small></span></Tick>
        ))}
      </div>
      {win.value?.ghost && can("clear") && <p class="second">What websites keep is cleared in this Ghost window only. Your other windows keep theirs.</p>}
      <p class="second">{!win.value?.ghost && "Every Space is covered. "}Bookmarks, tabs and settings stay. This can't be undone.</p>
      <Answers>
        <Key look="main" danger disabled={!what.size || busy} onClick={() => tell(clear())}>{busy ? "Clearing" : "Clear"}</Key>
        <Key look="quiet" autofocus onClick={close}>Cancel</Key>
      </Answers>
    </div>
  );
}
export const openClear = () => void openDialog("Clear browsing data", (close) => <Clear close={close} />, { icon: "trash", width: 460 });
