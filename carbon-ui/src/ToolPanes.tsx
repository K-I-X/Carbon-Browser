import { useEffect, useState } from "react"
import { Copy, FolderOpen, Highlighter, MoonStar, Trash2 } from "lucide-react"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { ScrollArea } from "@/components/ui/scroll-area"
import { destroy, isGone } from "./Undo"

// Three panels of Carbon 1.1 (their data comes from MainWindow.Tools.cs): workspaces, highlights and the task manager.
type Send = (op: string, payload?: Record<string, unknown>) => void
export type ToolPaneData = {
 workspaces?: { id: string; name: string; saved: string; tabs: { title: string; url: string; favicon?: string | null }[] }[]
 highlights?: { url: string; title: string; at: string; marks: string[] }[]
 total?: number; rows?: { id: string; title: string; note: string; memory: number; cpu: number }[]
}
const host = (url: string) => { try { return new URL(url).hostname.replace(/^www\./, "") } catch { return url } }
const day = (iso: string) => new Date(iso).toLocaleDateString([], { month: "short", day: "numeric" })

export function WorkspacesPane({ data, send }: { data: ToolPaneData; send: Send }) {
 const [name, setName] = useState("")
 const save = (close: boolean) => { send("workspaceSave", { name, close }); setName("") }
 const list = data.workspaces?.filter(w => !isGone("workspace:" + w.id))
 return <>
  <form className="tool-toolbar" onSubmit={e => { e.preventDefault(); save(false) }}><Input aria-label="Name for this workspace" placeholder="Name these tabs, like Biology" maxLength={40} value={name} onChange={e => setName(e.target.value)} />
   <Button type="submit">Save tabs</Button><Button type="button" variant="outline" onClick={() => save(true)}>Save and close</Button></form>
  <ScrollArea className="tools-list">{list?.map(w => <div className="tool-row" key={w.id}>
   <span className="workspace-icons" aria-hidden>{w.tabs.slice(0, 4).map((t, i) => t.favicon ? <img key={i} src={t.favicon} alt="" /> : <i key={i}>{(host(t.url)[0] ?? "•").toUpperCase()}</i>)}</span>
   <div className="tool-copy"><strong>{w.name}</strong><small title={w.tabs.map(t => t.title || t.url).join("\n")}>{w.tabs.length} {w.tabs.length === 1 ? "tab" : "tabs"} · saved {day(w.saved)}</small></div>
   <Button variant="outline" size="sm" onClick={() => send("workspaceOpen", { id: w.id })}><FolderOpen />Open</Button>
   <Button variant="ghost" size="icon-sm" aria-label={"Delete " + w.name} onClick={() => destroy({ key: "workspace:" + w.id, title: `Delete ${w.name}?`, body: "Its saved tabs go. Tabs you have open stay.", action: "Delete", done: w.name + " deleted", run: () => send("workspaceDelete", { id: w.id }) })}><Trash2 /></Button>
  </div>)}{list?.length === 0 && <p className="tool-caption">Nothing saved yet. Save the tabs you have open under a name, close them, and bring them all back later as a group.</p>}</ScrollArea>
 </>
}

export function HighlightsPane({ data, send }: { data: ToolPaneData; send: Send }) {
 const [find, setFind] = useState("")
 const list = data.highlights?.map(p => ({ ...p, marks: p.marks.filter(m => (m + p.title + p.url).toLowerCase().includes(find.toLowerCase())) })).filter(p => p.marks.length)
 return <>
  <div className="tool-toolbar"><Input aria-label="Search highlights" placeholder="Search your highlights" value={find} onChange={e => setFind(e.target.value)} />
   <Button variant="outline" disabled={!data.highlights?.length} onClick={() => send("highlightsCopy", { url: "" })}><Copy />Copy all</Button>
   <Button disabled={!data.highlights?.length} onClick={() => send("askPage", { what: "highlights", url: "" })}>Quiz me on these</Button></div>
  <ScrollArea className="tools-list">{list?.map(p => <section className="highlight-page" key={p.url}>
   <header><button type="button" onClick={() => send("new", { url: p.url })} title={p.url}><strong>{p.title || host(p.url)}</strong><small>{host(p.url)} · {day(p.at)}</small></button>
    <Button variant="ghost" size="sm" onClick={() => send("askPage", { what: "highlights", url: p.url })}>Quiz me</Button><Button variant="ghost" size="icon-sm" aria-label="Copy this page's highlights" onClick={() => send("highlightsCopy", { url: p.url })}><Copy /></Button></header>
   {p.marks.map((m, i) => <p key={i}><mark>{m}</mark><Button variant="ghost" size="icon-sm" aria-label={"Remove highlight: " + m.slice(0, 60)} onClick={() => send("highlightRemove", { url: p.url, text: m })}><Trash2 /></Button></p>)}
  </section>)}{list?.length === 0 && <p className="tool-caption">{find ? "No highlight says that." : <><Highlighter />Select text on any page, right-click it and choose Highlight. It's still marked when you come back.</>}</p>}</ScrollArea>
 </>
}

const size = (bytes: number) => bytes >= 1e9 ? (bytes / 1e9).toFixed(1) + " GB" : Math.round(bytes / 1e6) + " MB"
export function PerformancePane({ data, send }: { data: ToolPaneData; send: Send }) {
 useEffect(() => { const t = setInterval(() => send("refreshTools", { name: "performance" }), 2000); return () => clearInterval(t) }, [send])
 return <>
  <p className="tool-caption">{data.total ? `Carbon is using ${size(data.total)} of memory. Putting a tab to sleep frees what it uses; it reloads when you open it.` : "Measuring…"}</p>
  <ScrollArea className="tools-list">{data.rows?.map((r, i) => <div className="tool-row performance-row" key={(r.id || r.title) + i} style={{ "--share": r.memory / data.rows![0].memory } as React.CSSProperties}>
   <div className="tool-copy"><strong>{r.title || "Untitled"}</strong><small>{r.note}</small></div><span>{r.cpu >= .1 ? r.cpu.toFixed(1) + "% CPU" : ""}</span><b>{size(r.memory)}</b>
   {r.id ? <Button variant="outline" size="sm" onClick={() => { send("sleep", { id: r.id }); send("refreshTools", { name: "performance" }) }}><MoonStar />Sleep</Button> : <i />}
  </div>)}</ScrollArea>
 </>
}
