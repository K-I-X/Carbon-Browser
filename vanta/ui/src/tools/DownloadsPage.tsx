// `vanta://downloads`, and the key in the bar that shows the last ones.
import { useEffect, useRef, useState } from "preact/hooks";
import type { Download } from "../api/gen/Download";
import type { Tab } from "../api/gen/Tab";
import { command } from "../command/commands";
import { go } from "../address";
import { ask, contextMenu, Empty, Icon, IconKey, isOpen, Key, openMenu, openPopover, Progress, tell, type IconName, type Items, type Layer } from "../controls";
import { noDrag } from "../layout";
import { bars } from "../window/Toolbar";
import { activeTab, win } from "../state/store";
import { cancel, canDownload, downloads, fresh, going, progress, send } from "./downloads";
import { copy, Library, openPage } from "./Library";
import { dayOf, left, siteOf, size } from "./words";

const KINDS: [RegExp, IconName][] = [[/\.(png|jpe?g|gif|webp|avif|svg|tiff?|bmp)$/i, "image"], [/\.(mp4|mkv|webm|mov|avi)$/i, "film"], [/\.(mp3|flac|wav|ogg|m4a|opus)$/i, "music"], [/\.(zip|7z|rar|gz|xz|iso)$/i, "archive"], [/\.(exe|msi|msix|bat|cmd|ps1)$/i, "window"]];
const iconOf = (d: Download): IconName => (d.state === "failed" ? "warning" : (KINDS.find(([name]) => name.test(d.name))?.[1] ?? "page"));
const isLive = (d: Download) => d.state === "going" || d.state === "paused";
function about(d: Download): string {
  const far = d.total ? `${size(d.received)} of ${size(d.total)}` : size(d.received);
  if (d.state === "going") return [far, d.speed > 0 && `${size(d.speed)} a second`, d.total && left(d.total - d.received, d.speed)].filter(Boolean).join(", ");
  if (d.state === "paused") return `Paused, ${far}`;
  if (d.state === "failed") return d.problem ?? "It broke off.";
  if (d.state === "cancelled") return "Stopped";
  return d.missing ? "Moved or deleted since" : size(d.total ?? d.received);
}
/** From the start: for one that can't go on. The website is asked again, in a tab behind this one. */
const again = (d: Download) => void go(d.url, "background");
const items = (d: Download): Items => [
  d.state === "done" && { label: "Open", icon: "external", off: d.missing, run: () => send({ cmd: "open", id: d.id }) },
  d.state === "done" && { label: "Show in its folder", icon: "folderOpen", off: d.missing, run: () => send({ cmd: "show", id: d.id }) },
  d.state === "going" && { label: "Pause", icon: "pause", run: () => send({ cmd: "pause", id: d.id }) },
  d.state !== "going" && d.canResume && { label: "Go on", icon: "play", run: () => send({ cmd: "resume", id: d.id }) },
  isLive(d) && { label: "Stop and delete", icon: "close", run: () => void cancel(d) },
  !isLive(d) && /^https?:/.test(d.url) && { label: "Download again", icon: "reload", run: () => again(d) },
  "-", { label: "Copy the address", icon: "link", run: () => void copy(d.url) }, /^https?:/.test(d.page) && { label: "Go to the page it came from", icon: "globe", run: () => void go(d.page, "tab") },
  "-", !isLive(d) && { label: "Take off the list", icon: "close", run: () => send({ cmd: "remove", ids: [d.id] }) },
];

function Row({ of: d, small, done }: { of: Download; small?: boolean; done?: () => void }) {
  const act = (run: () => void) => () => (run(), d.state === "done" && done?.());
  return (
    <li class="l-file" data-state={d.state} data-missing={d.missing || undefined} onContextMenu={(e) => (small ? (e.preventDefault(), openMenu(e.currentTarget, items(d), d.name)) : contextMenu(e, items(d), d.name))}>
      <Icon name={iconOf(d)} size={small ? 16 : 20} />
      <div>
        {d.state === "done" && !d.missing ? <button type="button" class="cut l-open" dir="auto" onClick={act(() => send({ cmd: "open", id: d.id }))}>{d.name}</button> : <span class="cut" dir="auto">{d.name}</span>}
        <p class="cut">{about(d)}{!small && <span dir="ltr"> · {siteOf(d.page || d.url)}</span>}</p>
        {isLive(d) && <Progress label={d.name} value={d.total ? d.received / d.total : null} say={about(d)} />}
      </div>
      <div class="l-do">
        {d.state === "going" && <IconKey icon="pause" label="Pause" size="small" onClick={() => send({ cmd: "pause", id: d.id })} />}
        {d.state !== "going" && d.state !== "done" && d.canResume && <IconKey icon={d.state === "failed" ? "reload" : "play"} label={d.state === "failed" ? "Try again" : "Go on"} size="small" onClick={() => send({ cmd: "resume", id: d.id })} />}
        {isLive(d) && <IconKey icon="close" label="Stop and delete" size="small" onClick={() => void cancel(d)} />}
        {(d.state === "cancelled" || (d.state === "failed" && !d.canResume) || d.missing) && /^https?:/.test(d.url) && <IconKey icon="reload" label="Download again" size="small" onClick={() => again(d)} />}
        {d.state === "done" && !d.missing && <IconKey icon="folderOpen" label="Show in its folder" size="small" onClick={act(() => send({ cmd: "show", id: d.id }))} />}
        {!small && !isLive(d) && <IconKey icon="close" label="Take off the list" size="small" onClick={() => send({ cmd: "remove", ids: [d.id] })} />}
      </div>
    </li>
  );
}

const PART = 100;
export function DownloadsPage({ tab }: { tab: Tab }) {
  const [text, type] = useState(""), [most, show] = useState(PART), words = text.trim().toLowerCase().split(/\s+/).filter(Boolean);
  const found = downloads.value.filter((d) => words.every((w) => `${d.name} ${siteOf(d.page || d.url)}`.toLowerCase().includes(w))), ended = downloads.value.filter((d) => !isLive(d));
  const front = activeTab.value?.id === tab.id;
  useEffect(() => void (front && (fresh.value = false)), [front, fresh.value]);
  const clear = async () => {
    const { yes } = await ask({ title: "Empty the list?", text: `${ended.length === 1 ? "One download leaves" : `${ended.length} downloads leave`} the list. The files stay where they are.`, yes: "Empty the list", danger: true });
    if (yes) send({ cmd: "remove", ids: ended.map((d) => d.id) });
  };
  return (
    <Library tab={tab} now="downloads" find="Search the downloads" text={text} type={type} head={
      <header class="l-head"><div><h2>{words.length ? `Downloads with “${text.trim()}”` : "Downloads"}</h2></div><Key look="quiet" icon="trash" disabled={!ended.length} onClick={() => tell(clear())}>Empty the list…</Key></header>}>
      {found.length ? (
        <div class="l-files scroll">
          {[...Map.groupBy(found.slice(0, most), (d) => dayOf(d.started))].map(([day, list]) => <section key={day}><h3>{day}</h3><ul>{list.map((d) => <Row key={d.id} of={d} />)}</ul></section>)}
          {found.length > most && <Key onClick={() => show(most + PART)}>Show more</Key>}
        </div>
      ) : words.length ? <Empty icon="search" title="No download like that" action={<Key onClick={() => type("")}>Show all downloads</Key>} /> : <Empty icon="download" title="Nothing downloaded yet">{win.value?.ghost ? "What you download in Ghost windows leaves this list when the last one closes. The files stay." : "Files you download from websites stand here, with how far they are."}</Empty>}
    </Library>
  );
}

/** How far the downloads are, as a line along the key's lower edge, and a mark when one has ended that nobody has looked at. */
export function DownloadsKey() {
  const own = useRef<HTMLButtonElement>(null), layer = useRef<Layer>(undefined), now = progress.value, many = going.value.length;
  const show = () => {
    fresh.value = false;
    const close = () => layer.current?.close();
    layer.current = openPopover(own.current!, "Downloads", () => (
      <div class="l-last">
        {downloads.value.length ? <ul>{downloads.value.slice(0, 5).map((d) => <Row key={d.id} of={d} small done={close} />)}</ul> : <p class="second">Nothing downloaded yet.</p>}
        <Key look="quiet" icon="list" onClick={() => (close(), tell(openPage("downloads")))}>All downloads</Key>
      </div>
    ), { align: "end", gap: 7 });
  };
  const label = many ? `Downloads, ${many === 1 ? "one is" : `${many} are`} coming${now === null ? "" : `, ${Math.round(now * 100)}%`}` : fresh.value ? "Downloads, one is done" : "Downloads";
  return (
    <IconKey ref={own} icon="download" label={label} keys={command("downloads.open")?.keys[0]} class="l-key" aria-haspopup="dialog" aria-expanded={isOpen(own.current)} data-busy={many > 0 || undefined} data-fresh={(!many && fresh.value) || undefined} onClick={show}>
      {many > 0 && <i style={{ "--v": now ?? 0 }} data-unknown={now === null || undefined} />}
    </IconKey>
  );
}
/** In the bar by itself while there is something to see, unless the person has put it somewhere already. */
export const LiveDownloads = () =>
  canDownload.value && (going.value.length > 0 || fresh.value) && !bars.bar.value.includes("downloads.open") ? <span ref={noDrag}><DownloadsKey /></span> : null;
