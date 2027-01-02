// The task manager, `vanta://tasks`: every process of this VANTA with what it takes, measured by the program.
import { useEffect, useState } from "preact/hooks";
import type { Process } from "../api/gen/Process";
import type { ProcessKind } from "../api/gen/ProcessKind";
import type { Tab } from "../api/gen/Tab";
import { call } from "../bridge";
import { ask, Icon, Key, SiteIcon, tell, type IconName } from "../controls";
import { activeTab, tabs } from "../state/store";
import { nameOf } from "../tabs/act";
import { size } from "./words";

const KINDS: Record<ProcessKind, [string, IconName]> = { vanta: ["VANTA", "dial"], interface: ["VANTA's window", "window"], engine: ["The engine", "chip"], page: ["A page in the background", "page"], graphics: ["Graphics", "image"], service: ["Network, sound and other services", "network"], extension: ["An extension", "extension"] };
const EVERY = 2000;
type By = "name" | "memory" | "cpu";

export function TasksPage({ tab }: { tab: Tab }) {
  const [list, set] = useState<Process[]>([]), [by, sort] = useState<By>("memory"), front = activeTab.value?.id === tab.id;
  const load = () => call<Process[], "tools">("tools", { cmd: "processes" }).then(set);
  useEffect(() => {
    if (!front) return;
    tell(load());
    // Nobody looks while the window is away, and measuring isn't free.
    const clock = setInterval(() => document.visibilityState === "visible" && void load().catch(() => {}), EVERY);
    return () => clearInterval(clock);
  }, [front]);
  const held = (p: Process) => p.tabs.flatMap((id) => tabs.value.tabs.find((t) => t.id === id) ?? []);
  const name = (p: Process) => held(p).map(nameOf).join(", ") || KINDS[p.kind][0];
  const rows = [...list].sort((a, b) => (by === "name" ? name(a).localeCompare(name(b)) : by === "cpu" ? (b.cpu ?? 0) - (a.cpu ?? 0) || b.memory - a.memory : b.memory - a.memory));
  const end = async (p: Process) => {
    const pages = held(p), many = pages.length > 1;
    const { yes } = await ask({ title: "End this process?", text: `${pages.length ? `“${name(p)}” ${many ? "stop" : "stops"}. ${many ? "They load" : "It loads"} again when you open ${many ? "them" : "it"}, and text you typed there may be lost.` : "It starts again when a page needs it."}`, yes: "End it", danger: true });
    if (yes) await call("tools", { cmd: "endProcess", pid: p.pid }).then(load);
  };
  const percent = (n: number | null) => (n === null ? "" : `${n.toLocaleString("en", { maximumFractionDigits: 1, minimumFractionDigits: 1 })}%`);
  const Head = ({ is, children }: { is: By; children: string }) => <th scope="col" aria-sort={by === is ? (is === "name" ? "ascending" : "descending") : undefined}><button type="button" onClick={() => sort(is)}>{children}{by === is && <Icon name="down" size={12} />}</button></th>;
  return (
    <div class="k-page scroll">
      <div>
        <header class="l-head"><div><h2>Task manager</h2><p>{list.length ? `${size(list.reduce((n, p) => n + p.memory, 0))} of memory in ${list.length} processes, ${percent(list.reduce((n, p) => n + (p.cpu ?? 0), 0))} of the processor` : "Measuring"}</p></div></header>
        <table class="k-table">
          <thead><tr><Head is="name">What it does</Head><Head is="memory">Memory</Head><Head is="cpu">Processor</Head><th scope="col"><span class="k-hidden">End</span></th></tr></thead>
          <tbody>
            {rows.map((p) => {
              const pages = held(p);
              return (
                <tr key={p.pid}>
                  <td><div>{pages.length ? <SiteIcon src={pages[0]!.icon} /> : <Icon name={KINDS[p.kind][1]} />}<span class="cut" dir="auto">{name(p)}</span>{pages.length > 1 && <small>{pages.length} tabs share it</small>}</div></td>
                  <td>{size(p.memory)}</td><td>{percent(p.cpu)}</td>
                  <td>{p.canEnd && <Key look="quiet" aria-label={`End ${name(p)}`} onClick={() => tell(end(p))}>End…</Key>}</td>
                </tr>
              );
            })}
          </tbody>
        </table>
        <p class="second">Memory is what each process has for itself alone. Measured every two seconds while this page is in front.</p>
      </div>
    </div>
  );
}
